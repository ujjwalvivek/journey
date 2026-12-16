/**--------------------------------------------------------------------------------
 *!  The great bell over the founder's pit (step 15, the SwingBell entity in LDtk).
 *?  One huge weight on one rope. A crank wheel under the vault drives it, never she: her
 *?  weight only makes it lean. Its top is ground to stand on, tilting as it swings, and
 *?  carries her. The hook holds under the lip, either side, and pulls her up to the crown.
 *?  The founder tolls it: what runs over its top then throws off whoever stands on it.
 *?  At the end the rope is cut. It falls, rings once, and cracks.
 *--------------------------------------------------------------------------------**/
use crate::art::canvas::{Rgb, linear, rand01, rgb, value_noise};
use crate::art::great_bell as art;
use crate::input::JourneyAction;
use engine::{AABB, BlendMode, Context, Rect, RenderLayer, Vec2};

//? The bell, from its crown: half the flat of the top, half the shoulders, how far the
//? shoulders round off, half the mouth, and the whole height.
pub const FLAT: f32 = 118.0;
const SHOULDER: f32 = 184.0;
pub const ROUND: f32 = 58.0;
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
pub const CUT_AT: f32 = 76.0;
//? Where the rope is lashed to the bell, over the crown.
const LASHED: f32 = 40.0;
//? The wheel, from the bolt, and how far down the rope its rod takes hold.
const WHEEL: Vec2 = Vec2::new(330.0, 310.0);
pub const WHEEL_R: f32 = 150.0;
const COLLAR: f32 = 284.0;
//? How far from the hub the chain lies on it: on its teeth.
const CHAIN_R: f32 = 156.0;
//? How far he has the bell to wind up.
pub const WOUND: f32 = 90.0;
//* And the small one that turns it, on the far side of it.
const PINION: Vec2 = Vec2::new(536.0, 238.0);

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
    //? How far the founder has pushed the wheel by hand.
    pub pushed: f32,
    //? How far below its place it still hangs, before he has wound it up.
    low: f32,
    //? The floor the chain over the wheel goes down through, on the side of the rim.
    pub rim: f32,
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
}

pub fn half_at(d: f32) -> f32 {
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
            pushed: 0.0,
            low: 0.0,
            rim: f32::MAX,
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

    //? The crown where it hangs at rest.
    pub fn crown(&self) -> Vec2 {
        self.vault() + Vec2::new(0.0, self.rod)
    }

    //? Where the rope comes out of the vault, however much of it has been let down.
    fn vault(&self) -> Vec2 {
        self.bolt - Vec2::new(0.0, self.low)
    }

    pub fn hang_low(&mut self, by: f32) {
        self.bolt.y += by - self.low;
        self.low = by;
    }

    pub fn wheel(&self) -> Vec2 {
        self.vault() + WHEEL
    }

    //? A tooth on the underside of the wheel: `k` 0 near him, 1 as far as he can push it.
    pub fn tooth(&self, k: f32) -> Vec2 {
        let along = 26.0 - 38.0 * k;
        let r = WHEEL_R - 8.0;
        self.wheel() + Vec2::new(along, (r * r - along * along).sqrt())
    }

    pub fn rod(&self) -> f32 {
        self.rod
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

    //? `sheet`: what art/great_bell.rs painted. All of it lies under the workers and her.
    pub fn draw(&self, ctx: &mut Context<JourneyAction>, sheet: usize) {
        let k = ctx.interpolation_alpha;
        let angle = self.prev_angle + (self.angle - self.prev_angle) * k;
        let bolt = self.prev_bolt + (self.bolt - self.prev_bolt) * k;
        let on = |x: f32, d: f32| bolt + turn(Vec2::new(x, d), angle);
        let hung = self.stub.map_or(self.vault(), |s| s.bolt);
        //* The rod goes to the rope and the rope hides its end.
        self.draw_machine(ctx, hung, sheet);

        let mut put = |at: Vec2, piece: Rect, pivot: Vec2, angle: f32, blend, color| {
            ctx.draw_sprite_turned_layer(
                RenderLayer::Background,
                blend,
                at,
                piece,
                pivot,
                -angle,
                color,
                sheet,
            );
        };
        let white = [1.0; 4];
        let top = Vec2::new(art::ROPE_W * 0.5, 0.0);
        match self.stub {
            Some(s) => {
                let rope = art::rope(STRANDS - 1, 0.0, s.long);
                put(s.bolt, rope, top, s.angle, BlendMode::Alpha, white);
                let left = art::rope(0, s.long + 8.0, self.rod - LASHED);
                let at = on(0.0, s.long + 8.0);
                put(at, left, top, angle, BlendMode::Alpha, white);
            }
            None => {
                let rope = art::rope(self.cuts, 0.0, self.rod - LASHED);
                put(bolt, rope, top, angle, BlendMode::Alpha, white);
            }
        }
        let crown = on(0.0, self.rod);
        put(
            crown,
            art::BELL,
            art::CROWN_IN,
            angle,
            BlendMode::Alpha,
            white,
        );
        let struck = f32::from(self.since_struck.min(50)) / 50.0;
        let shine = (1.0 - struck) * (1.0 - struck) * 0.5;
        if shine > 0.01 {
            let lit = [1.0, 0.9, 0.7, shine];
            put(
                crown,
                art::BELL,
                art::CROWN_IN,
                angle,
                BlendMode::Additive,
                lit,
            );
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
                for (dx, w, col) in [(0.0, wide, rgb(14, 8, 10)), (wide, 1.0, rgb(252, 228, 162))] {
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

    //? What swings it: a crank wheel hung from the vault and the small one that turns it, and
    //? a rod from its pin to the collar on the rope. They go round with the swing, and stand
    //? when it stands.
    fn draw_machine(&self, ctx: &mut Context<JourneyAction>, bolt: Vec2, sheet: usize) {
        let (hub, small) = (bolt + WHEEL, bolt + PINION);
        let spin = if self.parted() { 0.4 } else { self.phase } + self.pushed;
        let mut put = |at: Vec2, piece: Rect, pivot: Vec2, angle: f32, k: f32| {
            ctx.draw_sprite_turned_layer(
                RenderLayer::Background,
                BlendMode::Alpha,
                at,
                piece,
                pivot,
                angle,
                [k, k * 0.94, k * 0.94, 1.0],
                sheet,
            );
        };
        //? The chain over the wheel: up out of the pit on the bell's side, down through the rim
        //? on the other. It goes as the wheel goes.
        let arc = std::f32::consts::PI * CHAIN_R;
        let down = self.rim - hub.y;
        let lost = 1100.0;
        let on =
            (spin * 12.0 * 2.0 * art::LINK / std::f32::consts::TAU).rem_euclid(2.0 * art::LINK);
        let mut n = 0;
        loop {
            let u = on + (n as f32 - 1.0) * art::LINK;
            let piece = art::LINKS[n % 2];
            n += 1;
            let mid = Vec2::new(piece.w, piece.h) * 0.5;
            if u < lost {
                let y = hub.y + lost - u;
                put(Vec2::new(hub.x - CHAIN_R, y), piece, mid, 0.0, 0.62);
            } else if u < lost + arc {
                let a = (u - lost) / CHAIN_R;
                let at = hub - Vec2::new(a.cos(), a.sin()) * CHAIN_R;
                put(at, piece, mid, a, 0.62);
            } else {
                //* Cut off where it goes under the floor.
                let top = u - lost - arc - art::LINK * 0.5;
                let h = (down - top).min(art::LINK);
                if h < 1.0 {
                    break;
                }
                let at = Vec2::new(hub.x + CHAIN_R, hub.y + top);
                let part = Rect {
                    h: h.floor(),
                    ..piece
                };
                put(at, part, Vec2::new(mid.x, 0.0), 0.0, 0.62);
            }
        }
        //* Hung on two iron legs each, from the vault.
        for (at, wide) in [(small, 46.0f32), (hub, 104.0)] {
            for side in [-1.0f32, 1.0] {
                let top = Vec2::new(at.x + side * wide, bolt.y);
                let d = at - top;
                let bar = Rect {
                    w: d.length(),
                    ..art::BAR
                };
                put(top, bar, Vec2::new(0.0, 9.0), d.y.atan2(d.x), 0.42);
            }
        }
        let half = |r: Rect| Vec2::new(r.w, r.h) * 0.5;
        put(small, art::PINION, half(art::PINION), -spin * 2.0, 0.50);
        put(hub, art::WHEEL, half(art::WHEEL), spin, 0.62);
        if self.parted() {
            return;
        }
        let arm = COLLAR * self.amp.max(0.05);
        let pin = hub + Vec2::new(self.phase.sin(), -self.phase.cos()) * arm;
        let collar = self.bolt + turn(Vec2::new(0.0, COLLAR), self.angle);
        let d = pin - collar;
        let bar = Rect {
            w: d.length().min(art::BAR.w),
            ..art::BAR
        };
        put(collar, bar, Vec2::new(0.0, 9.0), d.y.atan2(d.x), 0.74);
        put(pin, art::BOSS, half(art::BOSS), 0.0, 0.80);
        put(collar, art::BOSS, half(art::BOSS), self.angle, 0.95);
    }
}

const HOT: Rgb = rgb(255, 226, 160);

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
