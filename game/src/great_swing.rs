/**--------------------------------------------------------------------------------
 *!  The great bell over the founder's pit (step 15, the SwingBell entity in LDtk).
 *?  One huge weight on one rope. A crank wheel under the vault drives it, never she: her
 *?  weight only makes it lean. Its top is ground to stand on, tilting as it swings, and
 *?  carries her. The hook holds under the lip, either side, and pulls her up to the crown.
 *?  The founder tolls it: what runs over its top then throws off whoever stands on it.
 *?  At the end the rope is cut. It falls, rings once, and cracks.
 *--------------------------------------------------------------------------------**/
use crate::art::canvas::{Canvas, Rgb, fbm, linear, mix, rand01, rgb, scale, value_noise};
use crate::art::font;
use crate::input::JourneyAction;
use engine::{AABB, Context, RenderLayer, Vec2};

//? The bell, from its crown: half the flat of the top, half the shoulders, how far the
//? shoulders round off, half the mouth, and the whole height.
pub const FLAT: f32 = 118.0;
const SHOULDER: f32 = 184.0;
const ROUND: f32 = 58.0;
const MOUTH: f32 = 286.0;
pub const TALL: f32 = 450.0;

//? One swing there and back, in ticks: two bars of the pit's music.
const ROUND_TRIP: f32 = 288.0;
//? How soon the machine brings it up to a new height, and lets it down, radians a second.
const GATHER: f32 = 0.06;
const SETTLE: f32 = 0.09;
//? How far it leans under her at the edge of the flat, and what a blow of hers adds.
const LEAN: f32 = 0.018;
const BLOW: f32 = 0.035;
//? Steeper than this she slides, and so fast for every radian over it.
const GRIP: f32 = 0.62;
const SLIDE: f32 = 420.0;
const STEEPEST: f32 = 1.15;
//? A toll runs out over the top from where he struck it, this fast.
pub const TOLL_SPEED: f32 = 9.0;
const FALL: f32 = 900.0;

//? Where the hook holds: the lip's two sides and the crown.
pub const CROWN: usize = 2;
//? How far off the crown can be hooked by someone thrown up from the lip.
pub const CLIMB: f32 = 390.0;
//? Blows it takes to part the rope, and where on it they land, over the crown.
pub const STRANDS: u8 = 3;
const CUT_AT: f32 = 44.0;
//? The wheel, from the bolt, and how far down the rope its rod takes hold.
const WHEEL: Vec2 = Vec2::new(330.0, 310.0);
const WHEEL_R: f32 = 150.0;
const COLLAR: f32 = 284.0;
//* And the small one that turns it, on the far side of it.
const PINION: Vec2 = Vec2::new(536.0, 238.0);
const PINION_R: f32 = 68.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    pub y: f32,
    //? Positive falls away to the right.
    pub slope: f32,
}

//? What is left hanging once it is cut: its bolt, its length and how it swings.
#[derive(Debug, Clone, Copy)]
struct Stub {
    bolt: Vec2,
    long: f32,
    angle: f32,
    speed: f32,
}

pub struct GreatSwing {
    pub bolt: Vec2,
    //* Bolt to crown.
    rod: f32,
    //? From straight down, right positive; its speed; and where it was a tick ago.
    pub angle: f32,
    pub speed: f32,
    prev_angle: f32,
    prev_bolt: Vec2,
    //? How high the machine is to swing it, how high it does, and where in the swing it is.
    pub drive: f32,
    pub amp: f32,
    phase: f32,
    lean: f32,
    lean_speed: f32,
    //? Ticks since it was last tolled, and where, from the crown.
    pub since_toll: u16,
    toll_at: f32,
    pub since_struck: u16,
    //? Blows on the rope, and what is left once it has parted.
    pub cuts: u8,
    stub: Option<Stub>,
    falling: f32,
    pub down: bool,
    //? How far the crack has run, 0 to 1.
    pub crack: f32,
    template: Canvas,
}

fn half_at(d: f32) -> f32 {
    if d < ROUND {
        let k = 1.0 - d / ROUND;
        return FLAT + (SHOULDER - FLAT) * (1.0 - k * k).max(0.0).sqrt();
    }
    let t = ((d - ROUND) / (TALL - ROUND)).clamp(0.0, 1.0);
    SHOULDER + 20.0 * t + (MOUTH - SHOULDER - 20.0) * t.powi(4)
}

fn turn(v: Vec2, angle: f32) -> Vec2 {
    let (s, c) = angle.sin_cos();
    Vec2::new(v.x * c + v.y * s, v.y * c - v.x * s)
}

impl GreatSwing {
    pub fn new(crown: Vec2, bolt_y: f32) -> Self {
        let bolt = Vec2::new(crown.x, bolt_y);
        Self {
            bolt,
            rod: crown.y - bolt_y,
            angle: 0.0,
            speed: 0.0,
            prev_angle: 0.0,
            prev_bolt: bolt,
            drive: 0.0,
            amp: 0.0,
            phase: 0.0,
            lean: 0.0,
            lean_speed: 0.0,
            since_toll: u16::MAX,
            toll_at: 0.0,
            since_struck: u16::MAX,
            cuts: 0,
            stub: None,
            falling: 0.0,
            down: false,
            crack: 0.0,
            template: paint(),
        }
    }

    //? A point on the bell, from its crown, in the world.
    pub fn at(&self, local: Vec2) -> Vec2 {
        self.bolt + turn(Vec2::new(local.x, self.rod + local.y), self.angle)
    }

    //? And a point in the world, from its crown.
    pub fn local(&self, p: Vec2) -> Vec2 {
        turn(p - self.bolt, -self.angle) - Vec2::new(0.0, self.rod)
    }

    //? How fast the bell is moving at a point in the world.
    pub fn velocity(&self, p: Vec2) -> Vec2 {
        let d = p - self.bolt;
        Vec2::new(d.y, -d.x) * self.speed
    }

    pub fn hook(&self, i: usize) -> Vec2 {
        self.at(match i {
            //* Under the rim, in from the edge of the flare.
            0 => Vec2::new(-MOUTH + 24.0, TALL - 2.0),
            1 => Vec2::new(MOUTH - 24.0, TALL - 2.0),
            _ => Vec2::new(0.0, -20.0),
        })
    }

    //? Lower than this there is nothing left to catch hold of.
    pub fn lost_below(&self) -> f32 {
        self.bolt.y + self.rod + TALL + 190.0
    }

    //? The top of it under `x`, if she can stand there.
    pub fn ground(&self, x: f32) -> Option<Ground> {
        const STEPS: i32 = 10;
        //* The outline over the top, from one shoulder to the other.
        let mut outline = Vec::with_capacity(STEPS as usize * 2 + 2);
        for k in (0..=STEPS).rev() {
            let k = k as f32 / STEPS as f32 * std::f32::consts::FRAC_PI_2;
            let out = FLAT + (SHOULDER - FLAT) * k.sin();
            outline.push(Vec2::new(-out, ROUND * (1.0 - k.cos())));
        }
        for i in (0..outline.len()).rev() {
            outline.push(Vec2::new(-outline[i].x, outline[i].y));
        }
        outline
            .windows(2)
            .filter_map(|w| {
                let (a, b) = (self.at(w[0]), self.at(w[1]));
                let wide = b.x - a.x;
                if wide < 0.01 || x < a.x || x > b.x {
                    return None;
                }
                let slope = ((b.y - a.y) / wide).atan();
                let y = a.y + (b.y - a.y) * (x - a.x) / wide;
                (slope.abs() < STEEPEST).then_some(Ground { y, slope })
            })
            .min_by(|a, b| a.y.total_cmp(&b.y))
    }

    //? How fast she slides where the ground is this steep.
    pub fn slide(slope: f32) -> f32 {
        (slope.abs() - GRIP).max(0.0) * SLIDE * slope.signum()
    }

    //? The founder strikes it, `at` from the crown.
    pub fn toll(&mut self, at: f32) {
        self.since_toll = 0;
        self.toll_at = at;
        self.since_struck = 0;
    }

    //? Whether the toll is passing under a point of the top this tick.
    pub fn tolls_at(&self, x: f32) -> bool {
        let out = (x - self.toll_at).abs() / TOLL_SPEED;
        let t = f32::from(self.since_toll);
        self.since_toll < 60 && (out..out + 2.0).contains(&t)
    }

    pub fn tolled_from(&self) -> f32 {
        self.toll_at
    }

    //? A blow of her rod on its side. True if it landed.
    pub fn struck(&mut self, blade: &AABB, from: Vec2) -> bool {
        let l = self.local(blade.center);
        let reach = blade.size.x * 0.5;
        let on = (0.0..TALL + 4.0).contains(&l.y) && l.x.abs() < half_at(l.y) + reach;
        if on {
            self.lean_speed += (blade.center.x - from.x).signum() * BLOW;
            self.since_struck = 20;
        }
        on
    }

    //? A blow on the rope over the crown. True if it landed.
    pub fn cut(&mut self, blade: &AABB) -> bool {
        let on = (0..8).any(|k| {
            let p = self.at(Vec2::new(0.0, -8.0 - 9.0 * k as f32));
            let d = p - blade.center;
            d.x.abs() < blade.size.x * 0.5 + 8.0 && d.y.abs() < blade.size.y * 0.5
        });
        if on && self.cuts < STRANDS {
            self.cuts += 1;
            if self.cuts == STRANDS {
                self.stub = Some(Stub {
                    bolt: self.bolt,
                    long: self.rod - CUT_AT,
                    angle: self.angle,
                    speed: self.speed,
                });
            }
        }
        on
    }

    pub fn parted(&self) -> bool {
        self.stub.is_some()
    }

    //? The end of what is left of the rope.
    pub fn end_of_rope(&self) -> Option<Vec2> {
        self.stub
            .map(|s| s.bolt + turn(Vec2::new(0.0, s.long), s.angle))
    }

    //? One tick. `on`: where she stands on it. `floor`: what it falls on once it is cut.
    //? True on the tick it lands.
    pub fn step(&mut self, dt: f32, on: Option<Vec2>, floor: f32) -> bool {
        self.prev_angle = self.angle;
        self.prev_bolt = self.bolt;
        self.since_struck = self.since_struck.saturating_add(1);
        self.since_toll = self.since_toll.saturating_add(1);
        if let Some(s) = &mut self.stub {
            s.speed += (-900.0 / s.long * s.angle.sin() - s.speed * 0.5) * dt;
            s.angle += s.speed * dt;
            if self.down {
                return false;
            }
            self.falling += FALL * dt;
            self.bolt.y += self.falling * dt;
            //* Mouth down: the lip is what it is heaviest at.
            self.angle *= 0.97;
            self.speed = 0.0;
            let over = self.at(Vec2::new(0.0, TALL)).y - floor;
            if over >= 0.0 {
                self.bolt.y -= over;
                self.angle = 0.0;
                self.down = true;
            }
            return self.down;
        }
        let rate = if self.drive > self.amp {
            GATHER
        } else {
            SETTLE
        };
        self.amp += (self.drive - self.amp).clamp(-rate * dt, rate * dt);
        self.phase = if self.amp > 0.001 {
            (self.phase + std::f32::consts::TAU / ROUND_TRIP) % std::f32::consts::TAU
        } else {
            0.0
        };
        let off = on.map_or(0.0, |p| (self.local(p).x / FLAT).clamp(-1.2, 1.2));
        self.lean_speed += ((off * LEAN - self.lean) * 14.0 - self.lean_speed * 3.2) * dt;
        self.lean += self.lean_speed * dt;
        self.angle = self.amp * self.phase.sin() + self.lean;
        self.speed = (self.angle - self.prev_angle) / dt;
        false
    }

    pub fn draw(&self, ctx: &mut Context<JourneyAction>) {
        let k = ctx.interpolation_alpha;
        let angle = self.prev_angle + (self.angle - self.prev_angle) * k;
        let bolt = self.prev_bolt + (self.bolt - self.prev_bolt) * k;
        let on = |x: f32, d: f32| bolt + turn(Vec2::new(x, d), angle);
        let hung = self.stub.map_or(self.bolt, |s| s.bolt);
        self.draw_machine(ctx, hung);

        //? The rope, or the two ends of it.
        match self.stub {
            Some(s) => {
                let on = |x: f32, d: f32| s.bolt + turn(Vec2::new(x, d), s.angle);
                draw_rope(ctx, &on, 0.0, s.long, STRANDS - 1, s.long);
                draw_rope(
                    ctx,
                    &on_bell(bolt, angle),
                    self.rod - 34.0,
                    self.rod,
                    0,
                    0.0,
                );
            }
            None => draw_rope(ctx, &on, 0.0, self.rod, self.cuts, self.rod - CUT_AT),
        }

        //? The bell, turned: the template is in flat tones, so a row of it is a few runs.
        let (s, c) = angle.sin_cos();
        let middle = on(0.0, self.rod + TALL / 2.0).round();
        let far = (TALL * 0.5).hypot(MOUTH).ceil() as i32 + 2;
        let view = Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y) - middle;
        let (x0, x1) = (
            (view.x as i32 - 2).max(-far),
            ((view.x + ctx.screen_width) as i32 + 2).min(far),
        );
        let (y0, y1) = (
            (view.y as i32 - 2).max(-far),
            ((view.y + ctx.screen_height) as i32 + 2).min(far),
        );
        let struck = f32::from(self.since_struck.min(50)) / 50.0;
        let shine = (1.0 - struck) * (1.0 - struck) * 0.30;
        for y in y0..=y1 {
            let mut run: Option<(i32, Rgb)> = None;
            for x in x0..=x1 + 1 {
                let d = middle + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - bolt;
                let l = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c - self.rod);
                let px = self
                    .template
                    .get(
                        (l.x + ORIGIN.x).floor() as i32,
                        (l.y + ORIGIN.y).floor() as i32,
                    )
                    .filter(|&(_, a)| a > 0.0 && x <= x1)
                    .map(|(col, _)| col);
                if px == run.map(|r| r.1) {
                    continue;
                }
                if let Some((from, col)) = run.take() {
                    ctx.draw_rect_layer(
                        RenderLayer::World,
                        middle + Vec2::new(from as f32, y as f32),
                        Vec2::new((x - from) as f32, 1.0),
                        linear(mix(col, HOT, shine), 1.0),
                    );
                }
                run = px.map(|col| (x, col));
            }
        }
        self.draw_toll(ctx, &|l| on(l.x, self.rod + l.y));
        self.draw_dust(ctx, hung.y);
        self.draw_crack(ctx);
    }

    //? A toll running out over the top: the metal jumps and throws its dust up.
    fn draw_toll(&self, ctx: &mut Context<JourneyAction>, at: &dyn Fn(Vec2) -> Vec2) {
        let t = f32::from(self.since_toll);
        if self.since_toll > 40 {
            return;
        }
        for side in [-1.0f32, 1.0] {
            let front = self.toll_at + side * t * TOLL_SPEED;
            for k in 0..28 {
                let x = front - side * k as f32 * 2.0;
                if x.abs() > SHOULDER || (x - self.toll_at) * side < 0.0 {
                    continue;
                }
                let d = if x.abs() > FLAT {
                    let n = (x.abs() - FLAT) / (SHOULDER - FLAT);
                    ROUND * (1.0 - (1.0 - n * n).max(0.0).sqrt())
                } else {
                    0.0
                };
                let left = 1.0 - k as f32 / 28.0;
                let high = 28.0 * left * left * (0.6 + 0.6 * rand01(k, t as i32, 5));
                let p = at(Vec2::new(x, d)).round();
                let col = if k < 3 { HOT } else { rgb(214, 150, 78) };
                ctx.draw_rect_layer(
                    RenderLayer::Effects,
                    p - Vec2::new(0.0, high.round()),
                    Vec2::new(2.0, high.round().max(1.0)),
                    linear(col, 0.35 + 0.6 * left),
                );
            }
        }
    }

    //? Every toll shakes the vault: grit comes down in threads, all across the pit.
    fn draw_dust(&self, ctx: &mut Context<JourneyAction>, vault: f32) {
        let t = f32::from(self.since_toll) / 60.0;
        if t > 2.6 {
            return;
        }
        let cam = Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
        for k in 0..70 {
            let x = (rand01(k, 1, 61) * 2400.0 - cam.x).rem_euclid(ctx.screen_width + 40.0);
            let late = t - 0.5 * rand01(k, 2, 61);
            if late <= 0.0 {
                continue;
            }
            let top = vault.max(cam.y - 30.0);
            let y = top + 90.0 * late + 330.0 * late * late + 60.0 * rand01(k, 3, 61);
            let a = (0.65 * (1.0 - late / 2.2)).max(0.0);
            let long = 2.0 + (9.0 * late).min(14.0) * rand01(k, 4, 61);
            ctx.draw_rect_layer(
                RenderLayer::Effects,
                Vec2::new((cam.x + x).round(), y.round()),
                Vec2::new(if k % 5 == 0 { 2.0 } else { 1.0 }, long.round()),
                linear(rgb(176, 142, 108), a),
            );
        }
    }

    //? It runs up from the lip, splitting as it goes.
    fn draw_crack(&self, ctx: &mut Context<JourneyAction>) {
        if self.crack <= 0.0 {
            return;
        }
        let long = TALL * 0.86 * self.crack;
        for (seed, from, share, way) in [
            (1, 0.0, 1.0, 0.16),
            (2, 0.34, 0.6, -0.42),
            (3, 0.52, 0.5, 0.5),
        ] {
            let start = TALL * 0.86 * from;
            let mut d = start;
            while d < long.min(start + TALL * 0.86 * share) {
                let spine =
                    |d: f32| 30.0 + d * 0.16 + 26.0 * (value_noise(d * 0.045, 1.0, 77) - 0.5);
                let off = if seed == 1 {
                    0.0
                } else {
                    (d - start) * way + 16.0 * (value_noise(d * 0.06, seed as f32, 78) - 0.5)
                };
                let x = if seed == 1 {
                    spine(d)
                } else {
                    spine(start) + off
                };
                let wide = (5.0 * (1.0 - d / (TALL * 0.9))).max(1.0).round();
                let p = self.at(Vec2::new(x, TALL - 1.0 - d)).round();
                for (dx, w, col) in [(0.0, wide, rgb(14, 8, 10)), (wide, 1.0, TONES[8])] {
                    ctx.draw_rect_layer(
                        RenderLayer::World,
                        p + Vec2::new(dx, 0.0),
                        Vec2::new(w, 1.0),
                        linear(col, 1.0),
                    );
                }
                d += 1.0;
            }
        }
    }

    //? What swings it: a crank wheel hung from the vault, and a rod from its pin to an iron
    //? collar on the rope.
    fn draw_machine(&self, ctx: &mut Context<JourneyAction>, bolt: Vec2) {
        let mut rect = |p: Vec2, w: f32, h: f32, col: Rgb| {
            ctx.draw_rect_layer(
                RenderLayer::World,
                p.round(),
                Vec2::new(w, h),
                linear(col, 1.0),
            );
        };
        let hub = bolt + WHEEL;
        let small = bolt + PINION;
        //* Their hangers: iron legs from the vault, braced.
        for (at, wide) in [(hub, 110.0), (small, 46.0)] {
            let long = at.y - bolt.y;
            for side in [-1.0f32, 1.0] {
                for d in 0..long as i32 {
                    let t = d as f32 / long;
                    let x = at.x + side * (wide - (wide - 9.0) * t);
                    rect(Vec2::new(x - 4.0, bolt.y + d as f32), 8.0, 1.0, W_DARK);
                    rect(Vec2::new(x - 3.0, bolt.y + d as f32), 2.0, 1.0, W_IRON);
                }
            }
            for t in [0.3f32, 0.62] {
                let half = wide - (wide - 9.0) * t;
                let y = bolt.y + long * t;
                rect(Vec2::new(at.x - half, y), half * 2.0, 5.0, W_DARK);
                rect(Vec2::new(at.x - half, y), half * 2.0, 1.0, W_LIT);
            }
        }
        //* They go round with the swing, and stand when it stands.
        let spin = if self.parted() { 0.4 } else { self.phase };
        wheel(&mut rect, small, PINION_R, 22.0, 5.0, -spin * 2.0);
        wheel(&mut rect, hub, WHEEL_R, 48.0, 8.0, spin);
        if self.parted() {
            return;
        }
        //* The rod, from the pin to the collar.
        let arm = COLLAR * self.amp.max(0.05);
        let pin = hub + Vec2::new(self.phase.sin(), -self.phase.cos()) * arm;
        let collar = self.bolt + turn(Vec2::new(0.0, COLLAR), self.angle);
        let long = (pin - collar).length();
        for k in 0..=(long / 2.0) as i32 {
            let p = collar + (pin - collar) * (k as f32 * 2.0 / long);
            rect(p - Vec2::new(1.0, 6.0), 3.0, 12.0, W_DARK);
            rect(p - Vec2::new(1.0, 5.0), 3.0, 3.0, W_LIT);
        }
        for p in [pin, collar] {
            rect(p - Vec2::splat(12.0), 24.0, 24.0, W_DARK);
            rect(p - Vec2::splat(10.0), 20.0, 20.0, W_IRON);
            rect(p - Vec2::splat(10.0), 20.0, 3.0, W_LIT);
        }
    }
}

//? A spoked iron wheel with a toothed rim.
fn wheel(
    rect: &mut dyn FnMut(Vec2, f32, f32, Rgb),
    at: Vec2,
    radius: f32,
    teeth: f32,
    spokes: f32,
    spin: f32,
) {
    let r = radius as i32;
    let apart = std::f32::consts::TAU / spokes;
    for y in -r..=r {
        let mut run: Option<(i32, Rgb)> = None;
        for x in -r..=r + 1 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let d = p.length();
            let turned = p.y.atan2(p.x) - spin;
            let col = if d > radius || x > r {
                None
            } else if d > radius - 6.0 {
                let on = (turned * teeth / std::f32::consts::TAU).rem_euclid(1.0) < 0.5;
                on.then_some(W_IRON)
            } else if d > radius - 18.0 {
                Some(if d > radius - 9.0 && p.y < 0.0 {
                    W_LIT
                } else if d < radius - 15.0 {
                    W_DARK
                } else {
                    W_IRON
                })
            } else if d < radius * 0.15 {
                Some(if d < radius * 0.05 { W_LIT } else { W_DARK })
            } else {
                let a = turned.rem_euclid(apart);
                let off = a.min(apart - a) * d;
                let wide = 3.0 + 4.0 * (1.0 - d / radius);
                (off < wide).then_some(if off < wide * 0.4 { W_IRON } else { W_DARK })
            };
            if col == run.map(|r| r.1) {
                continue;
            }
            if let Some((from, c)) = run.take() {
                rect(
                    at + Vec2::new(from as f32, y as f32),
                    (x - from) as f32,
                    1.0,
                    c,
                );
            }
            run = col.map(|c| (x, c));
        }
    }
}

fn on_bell(bolt: Vec2, angle: f32) -> impl Fn(f32, f32) -> Vec2 {
    move |x, d| bolt + turn(Vec2::new(x, d), angle)
}

//? Hemp, thick as her waist, laid in three strands. `cut` of them are parted round `at`.
fn draw_rope(
    ctx: &mut Context<JourneyAction>,
    on: &dyn Fn(f32, f32) -> Vec2,
    from: f32,
    to: f32,
    cut: u8,
    at: f32,
) {
    for d in from as i32..to as i32 {
        let near = 1.0 - ((d as f32 - at).abs() / 14.0).min(1.0);
        let gone = f32::from(cut) * 5.5 * near.powf(0.7);
        let (left, right) = (-10.0 + gone, 10.0);
        let p = on(0.0, d as f32).round();
        let mut x = left.round();
        while x < right {
            //* The lay of the strands, winding down.
            let lay = (d as f32 + x * 1.5).rem_euclid(17.0);
            let tone = if lay < 2.0 {
                0.42
            } else {
                1.16 - 0.04 * lay - 0.026 * (x + 10.0)
            };
            let col = if x < left + 1.0 || x > right - 2.0 {
                scale(HEMP, 0.3)
            } else {
                scale(HEMP, tone)
            };
            let w = 2.0f32.min(right - x);
            ctx.draw_rect_layer(
                RenderLayer::World,
                p + Vec2::new(x, 0.0),
                Vec2::new(w, 1.0),
                linear(col, 1.0),
            );
            x += 2.0;
        }
    }
    //* Parted strands, sticking out where they sprang.
    for k in 0..i32::from(cut) * 7 {
        let long = 5.0 + 13.0 * rand01(k, 1, 91);
        let up = if k % 2 == 0 { -1.0 } else { 1.0 };
        for i in 0..long as i32 {
            let t = i as f32;
            let p = on(
                -4.0 + 3.0 * rand01(k, 2, 91) - t * (0.35 + 0.6 * rand01(k, 3, 91)),
                at + up * (3.0 + t * 0.9),
            );
            ctx.draw_rect_layer(
                RenderLayer::World,
                p.round(),
                Vec2::ONE,
                linear(scale(HEMP, 0.7 + 0.5 * rand01(k, 4, 91)), 1.0),
            );
        }
    }
}

const ORIGIN: Vec2 = Vec2::new(MOUTH + 4.0, 34.0);
const HEMP: Rgb = rgb(172, 138, 92);
const IRON: Rgb = rgb(78, 74, 80);
const IRON_LIT: Rgb = rgb(124, 112, 106);
const IRON_DARK: Rgb = rgb(30, 28, 34);
const HOT: Rgb = rgb(255, 226, 160);
//? The wheel stands back from where she fights: darker, so that it is never in the way.
const W_IRON: Rgb = rgb(54, 46, 46);
const W_LIT: Rgb = rgb(82, 69, 62);
const W_DARK: Rgb = rgb(27, 21, 24);
const TONES: [Rgb; 9] = [
    rgb(30, 19, 20),
    rgb(50, 31, 25),
    rgb(74, 46, 30),
    rgb(101, 64, 36),
    rgb(131, 85, 44),
    rgb(162, 109, 55),
    rgb(192, 137, 72),
    rgb(221, 170, 100),
    rgb(246, 210, 146),
];
//? What floor 5 says in letters as tall as she is, and the line it leaves out: each, the
//? height of it, and how big a letter's dot is.
const WORDS: [(&str, f32, f32); 3] = [
    ("SO THAT I MAY", 194.0, 3.0),
    ("HEAR IT", 219.0, 4.0),
    ("ONE LAST TIME", 251.0, 2.0),
];

fn letter(x: f32, y: f32) -> bool {
    WORDS.iter().any(|(text, at, dot)| {
        let u = x / dot + (text.len() as f32 * 6.0 - 1.0) / 2.0;
        let v = (y - at) / dot;
        u >= 0.0
            && (0.0..7.0).contains(&v)
            && text
                .chars()
                .nth((u / 6.0) as usize)
                .is_some_and(|c| font::dot(c, (u % 6.0) as i32, v as i32))
    })
}

//? Bronze, lit from the left and from under its mouth, in flat tones, with its mouldings
//? and what is cast on it standing out.
fn paint() -> Canvas {
    let (w, h) = (ORIGIN.x as i32 * 2, ORIGIN.y as i32 + TALL as i32 + 4);
    let mut canvas = Canvas::new(w as u32, h as u32);
    let inside = |x: f32, y: f32| (0.0..TALL).contains(&y) && x.abs() < half_at(y);
    let bands = [
        (78.0, 3.0),
        (87.0, 8.0),
        (101.0, 3.0),
        (276.0, 3.0),
        (285.0, 8.0),
        (299.0, 3.0),
        (338.0, 4.0),
        (349.0, 11.0),
        (367.0, 4.0),
        (420.0, 5.0),
    ];
    for py in 0..h {
        for px in 0..w {
            let (x, y) = (px as f32 + 0.5 - ORIGIN.x, py as f32 + 0.5 - ORIGIN.y);
            //* The ring the rope is made fast to.
            let r = Vec2::new(x / 28.0, (y + 7.0) / 23.0).length();
            if y < 0.0 && (0.5..1.0).contains(&r) {
                let col = if !(0.6..0.9).contains(&r) {
                    IRON_DARK
                } else if x < 0.0 {
                    IRON_LIT
                } else {
                    IRON
                };
                canvas.set(px, py, col, 1.0);
                continue;
            }
            if !inside(x, y) {
                continue;
            }
            let rim = [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)];
            if rim.iter().any(|(dx, dy)| !inside(x + dx, y + dy)) {
                //* The top edge is what she stands on: it has to read.
                let top = y < ROUND && !inside(x, y - 1.5);
                canvas.set(px, py, if top { TONES[8] } else { TONES[0] }, 1.0);
                continue;
            }
            let across = x / half_at(y);
            //* Round: the light slides off it, and comes back a little at the far edge.
            let mut l = 4.9 - 3.4 * (across + 0.42).abs().powf(1.2);
            if across > 0.86 {
                l += 1.1;
            }
            if (across + 0.52).abs() < 0.06 {
                l += 1.7;
            }
            l += 1.2 * ((y - 280.0) / (TALL - 280.0)).clamp(0.0, 1.0);
            //* Skin of the casting: broad, faint patches, never specks.
            l += (fbm(x * 0.017 + 9.0, y * 0.012, 41, 3) - 0.5) * 1.5;
            for (at, thick) in bands {
                let d = y - at;
                if (0.0..1.5).contains(&d) {
                    l += 1.7;
                } else if (0.0..thick).contains(&d) {
                    l += 0.6;
                } else if (thick..thick + 2.0).contains(&d) {
                    l -= 1.8;
                }
            }
            if letter(x, y) {
                l += 2.3;
            } else if letter(x - 1.5, y - 1.5) {
                l -= 2.0;
            }
            canvas.set(px, py, TONES[(l.round() as i32).clamp(1, 8) as usize], 1.0);
        }
    }
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    const PIT: f32 = 2000.0;

    fn bell() -> GreatSwing {
        GreatSwing::new(Vec2::new(600.0, 450.0), 34.0)
    }

    #[test]
    fn a_point_on_it_goes_there_and_back() {
        let mut b = bell();
        b.angle = 0.4;
        let l = Vec2::new(-30.0, 80.0);
        assert!((b.local(b.at(l)) - l).length() < 0.01);
        //* Right positive: the bell is to the right of its bolt.
        assert!(b.at(Vec2::ZERO).x > b.bolt.x + 50.0);
        //* How fast a point moves is what it does in a tick.
        b.speed = 0.9;
        let (p, v) = (b.at(l), b.velocity(b.at(l)));
        b.angle += b.speed * 0.001;
        assert!(((b.at(l) - p) / 0.001 - v).length() < 1.0);
    }

    #[test]
    fn its_top_is_ground_at_any_tilt_and_leans_the_way_it_hangs() {
        let mut b = bell();
        assert_eq!(b.ground(600.0).unwrap().y, 450.0);
        assert!(b.ground(600.0 + SHOULDER + 2.0).is_none());
        for a in [-0.4, -0.2, 0.2, 0.4] {
            b.angle = a;
            let crown = b.at(Vec2::ZERO);
            let g = b.ground(crown.x).expect("no ground on the crown");
            assert!((g.y - crown.y).abs() < 0.5, "{} against {}", g.y, crown.y);
            assert!((g.slope + a).abs() < 0.02, "slope {} at {a}", g.slope);
        }
    }

    //? She is far too light to swing it, whatever she does. The machine is not.
    #[test]
    fn only_the_machine_swings_it() {
        let mut b = bell();
        let (mut x, mut most) = (0.0f32, 0.0f32);
        for _ in 0..3600 {
            let goal = if b.speed >= 0.0 { 90.0 } else { -90.0 };
            x += (goal - x).clamp(-5.0, 5.0);
            b.step(DT, Some(b.at(Vec2::new(x, 0.0))), PIT);
            most = most.max(b.angle.abs());
        }
        assert!((0.005..0.045).contains(&most), "she swings it to {most}");
        b.drive = 0.3;
        for _ in 0..900 {
            b.step(DT, None, PIT);
            most = most.max(b.angle.abs());
        }
        assert!((0.28..0.34).contains(&most), "the machine to {most}");
    }

    #[test]
    fn a_toll_passes_everywhere_on_top_once_and_a_jump_clears_it() {
        let mut b = bell();
        b.toll(10.0);
        let mut at = [Vec::new(), Vec::new(), Vec::new()];
        for t in 0..80 {
            b.step(DT, None, PIT);
            for (x, hits) in [-110.0, 40.0, 120.0].into_iter().zip(&mut at) {
                if b.tolls_at(x) {
                    hits.push(t);
                }
            }
        }
        for hits in &at {
            assert!((1..=2).contains(&hits.len()), "{at:?}");
        }
        assert!(at[0][0] > at[1][0] && at[2][0] > at[1][0]);
    }

    #[test]
    fn three_blows_part_the_rope_and_it_lands_on_its_mouth() {
        let mut b = bell();
        let blade = AABB::new(b.at(Vec2::new(8.0, -30.0)), Vec2::new(26.0, 16.0));
        for k in 1..=STRANDS {
            assert!(!b.parted());
            assert!(b.cut(&blade));
            assert_eq!(b.cuts, k);
        }
        assert!(b.parted());
        let landed = (0..600).filter(|_| b.step(DT, None, 1400.0)).count();
        assert_eq!(landed, 1);
        assert!((b.at(Vec2::new(0.0, TALL)).y - 1400.0).abs() < 0.1);
        //* The end she holds on to stays where it was.
        assert!(b.end_of_rope().unwrap().y < 450.0);
    }
}
