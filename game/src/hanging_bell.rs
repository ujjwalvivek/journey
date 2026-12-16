/**--------------------------------------------------------------------------------
 *!  A great bell hanging on two chains (the GreatBell entity in LDtk).
 *?  The second way to beat a Warden: grapple up to a chain and strike it. The bell
 *?  is a rigid body: cut one chain and it swings from the other until its weight
 *?  hangs under that chain's bolt; cut both and it falls, lands on its lip, rocks
 *?  and settles, and whatever is under it is crushed. The chains are ropes: whole
 *?  ones run bolt to yoke, cut ones leave a stub swinging at each end.
 *--------------------------------------------------------------------------------**/
use crate::art::canvas::{Canvas, Rgb, linear, rgb, scale};
use crate::art::world::paint_bell;
use crate::input::JourneyAction;
use crate::rope::Rope;
use engine::{AABB, Context, RenderLayer, Vec2};

//? The template: bell and yoke, with the crown (top centre of the yoke) at ORIGIN.
const BELL_W: i32 = 64;
const BELL_H: i32 = 70;
const TEMPLATE: Vec2 = Vec2::new(80.0, 84.0);
const ORIGIN: Vec2 = Vec2::new(40.0, 2.0);
//? Where the chains meet the yoke, either side of the crown.
const ATTACH_X: f32 = 14.0;
//? The bell's weight sits low, toward the thick lip; how its mass spreads (radius of
//? gyration squared, so the angular inertia per unit mass).
const COM: Vec2 = Vec2::new(0.0, 46.0);
const INERTIA: f32 = 30.0 * 30.0;
//? Points that can touch the floor: the lip's two edges, the shoulders, the crown.
const CONTACTS: [Vec2; 5] = [
    Vec2::new(-32.0, 74.0),
    Vec2::new(32.0, 74.0),
    Vec2::new(-24.0, 14.0),
    Vec2::new(24.0, 14.0),
    Vec2::new(0.0, 0.0),
];
//? Half the width of what it crushes when it lands.
pub const CRUSH_HALF_W: f32 = 30.0;
const LINK: f32 = 3.0;
const SUBSTEPS: u32 = 8;
//? Her middle above the yoke when she stands on it.
const HOLD_HEIGHT: f32 = 14.0;
const IRON: Rgb = rgb(52, 50, 56);
const TIMBER: Rgb = rgb(114, 80, 48);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BellState {
    //? On both chains: still.
    Hanging,
    //? On one chain.
    Swinging,
    Falling,
    //? Down: rocking on its lip until it settles.
    Fallen,
}

//? Something that happened to the bell this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BellEvent {
    Cut { at: Vec2 },
    Landed { x: f32, y: f32 },
}

struct Chain {
    bolt: Vec2,
    length: f32,
    intact: bool,
    //? Whole: bolt to yoke. Cut: the stub left on the bolt; `stub` is the one on the yoke.
    rope: Rope,
    stub: Option<Rope>,
}

pub struct HangingBell {
    chains: [Chain; 2],
    //? Rigid body: centre of mass, velocity, angle, spin.
    com: Vec2,
    vel: Vec2,
    angle: f32,
    spin: f32,
    pub state: BellState,
    template: Canvas,
}

fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

//? Velocity of a point `r` from the centre of a body spinning at `w`.
fn spin_vel(w: f32, r: Vec2) -> Vec2 {
    Vec2::new(-w * r.y, w * r.x)
}

impl HangingBell {
    pub fn new(crown: Vec2, bolts: [f32; 2]) -> Self {
        let mut template = Canvas::new(TEMPLATE.x as u32, TEMPLATE.y as u32);
        let (ox, oy) = (ORIGIN.x as i32, ORIGIN.y as i32);
        //? The yoke: a timber beam the chains lift by, iron straps at its ends.
        for dx in -17..=17 {
            for dy in 0..5 {
                let k = match dy {
                    0 => 1.15,
                    4 => 0.55,
                    _ => 0.85,
                };
                template.set(ox + dx, oy + dy, scale(TIMBER, k), 1.0);
            }
        }
        for side in [-1, 1] {
            let x = ox + side * ATTACH_X as i32;
            template.fill_rect(x - 1, oy - 1, 3, 7, IRON, 1.0);
        }
        paint_bell(&mut template, ox - BELL_W / 2, oy + 4, BELL_W, BELL_H, 0.85);
        let chain = |i: usize| {
            let attach = crown + Self::attach_local(i);
            let bolt = Vec2::new(attach.x, bolts[i]);
            Chain {
                bolt,
                length: attach.y - bolt.y,
                intact: true,
                rope: Rope::between(bolt, attach, LINK, 1.0),
                stub: None,
            }
        };
        Self {
            chains: [chain(0), chain(1)],
            com: crown + COM,
            vel: Vec2::ZERO,
            angle: 0.0,
            spin: 0.0,
            state: BellState::Hanging,
            template,
        }
    }

    fn attach_local(i: usize) -> Vec2 {
        Vec2::new(if i == 0 { -ATTACH_X } else { ATTACH_X }, 0.0)
    }

    //? A point on the bell (relative to its crown, upright) in the world.
    fn to_world(&self, local: Vec2) -> Vec2 {
        let (s, c) = self.angle.sin_cos();
        let d = local - COM;
        self.com + Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c)
    }

    //? Where she holds on to chain `i`: standing on the yoke's end. None once it is cut.
    pub fn hold(&self, i: usize) -> Option<Vec2> {
        if matches!(self.state, BellState::Falling | BellState::Fallen) || !self.chains[i].intact {
            return None;
        }
        Some(self.to_world(Self::attach_local(i)) - Vec2::new(0.0, HOLD_HEIGHT))
    }

    pub fn centre(&self) -> Vec2 {
        self.com
    }

    //? Off both its chains.
    pub fn is_loose(&self) -> bool {
        matches!(self.state, BellState::Falling | BellState::Fallen)
    }

    pub fn centre_x(&self) -> f32 {
        self.com.x
    }

    //? A strike (her active hitbox) against the chains still holding.
    pub fn strike(&mut self, hitbox: &AABB) -> Option<BellEvent> {
        if matches!(self.state, BellState::Falling | BellState::Fallen) {
            return None;
        }
        let (lo, hi) = (
            hitbox.min() - Vec2::splat(3.0),
            hitbox.max() + Vec2::splat(3.0),
        );
        let inside = |p: Vec2| p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y;
        for i in 0..2 {
            let chain = &self.chains[i];
            if !chain.intact {
                continue;
            }
            //? Cut at the link her blade meets.
            let Some(k) = chain.rope.points.iter().position(|&p| inside(p)) else {
                continue;
            };
            return self.cut(i, k);
        }
        None
    }

    //? Cut chain `i` where she is holding it.
    pub fn cut_held(&mut self, i: usize) -> Option<BellEvent> {
        self.hold(i)?;
        self.cut(i, self.chains[i].rope.points.len().saturating_sub(8))
    }

    //? Part chain `i` at link `k`.
    fn cut(&mut self, i: usize, k: usize) -> Option<BellEvent> {
        let chain = &self.chains[i];
        let n = chain.rope.points.len();
        let k = k.clamp(1, n.saturating_sub(2).max(1));
        let at = chain.rope.points[k];
        let upper_len = (k as f32 * LINK).max(LINK);
        let lower_len = (chain.length - upper_len).max(LINK);
        let attach = self.to_world(Self::attach_local(i));
        let mut upper = Rope::hanging(chain.bolt, upper_len, LINK, 1.5);
        let mut lower = Rope::hanging(attach, lower_len, LINK, 1.5);
        //? The two ends spring apart as the link parts.
        let side = if i == 0 { -1.0 } else { 1.0 };
        upper.push(Vec2::new(side * 90.0, -40.0), 1.0 / 60.0);
        lower.push(Vec2::new(side * 60.0, -120.0), 1.0 / 60.0);
        let chain = &mut self.chains[i];
        chain.intact = false;
        chain.rope = upper;
        chain.stub = Some(lower);
        let other = 1 - i;
        self.state = if self.chains[other].intact {
            BellState::Swinging
        } else {
            BellState::Falling
        };
        Some(BellEvent::Cut { at })
    }

    //? Advance the bell and its chains; `floor_y` is the ground under it (world y).
    pub fn fixed_update(&mut self, dt: f32, gravity: f32, floor_y: f32) -> Option<BellEvent> {
        let mut event = None;
        if self.state != BellState::Hanging {
            let h = dt / SUBSTEPS as f32;
            for _ in 0..SUBSTEPS {
                if let Some(e) = self.substep(h, gravity, floor_y) {
                    event = Some(e);
                }
            }
        }
        //? Chains follow: whole ones are pinned at both ends, stubs hang free.
        for i in 0..2 {
            let attach = self.to_world(Self::attach_local(i));
            let chain = &mut self.chains[i];
            if chain.intact {
                chain
                    .rope
                    .step(dt, gravity, Vec2::ZERO, chain.bolt, Some(attach));
            } else {
                chain.rope.step(dt, gravity, Vec2::ZERO, chain.bolt, None);
                if let Some(stub) = &mut chain.stub {
                    stub.step(dt, gravity, Vec2::ZERO, attach, None);
                }
            }
        }
        event
    }

    fn substep(&mut self, h: f32, gravity: f32, floor_y: f32) -> Option<BellEvent> {
        self.vel.y += gravity * h;
        self.com += self.vel * h;
        self.angle += self.spin * h;

        //? A whole chain cannot stretch: pull the yoke back onto its circle round the bolt.
        for i in 0..2 {
            if !self.chains[i].intact {
                continue;
            }
            let a = self.to_world(Self::attach_local(i));
            let d = a - self.chains[i].bolt;
            let dist = d.length();
            let len = self.chains[i].length;
            if dist <= len {
                continue;
            }
            let n = d / dist;
            let r = a - self.com;
            let rn = cross(r, n);
            let vn = (self.vel + spin_vel(self.spin, r)).dot(n);
            if vn > 0.0 {
                let j = -vn / (1.0 + rn * rn / INERTIA);
                self.vel += n * j;
                self.spin += rn * j / INERTIA;
            }
            self.com -= n * (dist - len);
        }

        //? The floor: push out, then bounce a little and grip.
        let mut landed = None;
        if matches!(self.state, BellState::Falling | BellState::Fallen) {
            let deepest = CONTACTS
                .iter()
                .map(|&p| self.to_world(p).y - floor_y)
                .fold(f32::MIN, f32::max);
            if deepest > 0.0 {
                if self.state == BellState::Falling {
                    self.state = BellState::Fallen;
                    landed = Some(BellEvent::Landed {
                        x: self.com.x,
                        y: floor_y,
                    });
                }
                self.com.y -= deepest;
                let up = Vec2::new(0.0, -1.0);
                let along = Vec2::new(1.0, 0.0);
                for p in CONTACTS {
                    let w = self.to_world(p);
                    if w.y < floor_y - 0.5 {
                        continue;
                    }
                    let r = w - self.com;
                    let v = self.vel + spin_vel(self.spin, r);
                    let vn = v.dot(up);
                    if vn >= 0.0 {
                        continue;
                    }
                    let rn = cross(r, up);
                    let j = -1.25 * vn / (1.0 + rn * rn / INERTIA);
                    self.vel += up * j;
                    self.spin += rn * j / INERTIA;
                    let v = self.vel + spin_vel(self.spin, r);
                    let rt = cross(r, along);
                    let jt = (-v.dot(along) / (1.0 + rt * rt / INERTIA)).clamp(-0.6 * j, 0.6 * j);
                    self.vel += along * jt;
                    self.spin += rt * jt / INERTIA;
                }
                self.spin *= 0.995;
            }
        }
        self.spin *= 0.9995;
        landed
    }

    fn draw_rope(ctx: &mut Context<JourneyAction>, rope: &Rope) {
        for (k, w) in rope.points.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let lit = if k % 2 == 0 { 1.9 } else { 1.1 };
            let steps = (b - a).length().ceil().max(1.0) as i32;
            for s in 0..steps {
                let p = a + (b - a) * (s as f32 / steps as f32);
                ctx.draw_rect_layer(
                    RenderLayer::World,
                    p.round(),
                    Vec2::ONE,
                    linear(scale(IRON, lit), 1.0),
                );
            }
            //? Every other link is seen side-on: a little wider.
            if k % 2 == 1 {
                let m = ((a + b) / 2.0).round();
                ctx.draw_rect_layer(
                    RenderLayer::World,
                    m - Vec2::new(1.0, 0.0),
                    Vec2::new(3.0, 1.0),
                    linear(scale(IRON, 0.9), 1.0),
                );
            }
        }
    }

    pub fn draw(&self, ctx: &mut Context<JourneyAction>) {
        for chain in &self.chains {
            Self::draw_rope(ctx, &chain.rope);
            if let Some(stub) = &chain.stub {
                Self::draw_rope(ctx, stub);
            }
            //? The plate it is bolted to.
            ctx.draw_rect_layer(
                RenderLayer::World,
                (chain.bolt - Vec2::new(3.0, 0.0)).round(),
                Vec2::new(7.0, 3.0),
                linear(scale(IRON, 1.2), 1.0),
            );
        }

        //? The bell, turned: sample the template for each pixel around it.
        let centre = self.com.round();
        let (s, c) = self.angle.sin_cos();
        let half = (TEMPLATE.length() / 2.0).ceil() as i32 + 30;
        for y in -half..=half {
            let mut run: Option<(i32, [f32; 4])> = None;
            let flush =
                |ctx: &mut Context<JourneyAction>, run: &mut Option<(i32, [f32; 4])>, x: i32| {
                    if let Some((x0, col)) = run.take() {
                        ctx.draw_rect_layer(
                            RenderLayer::World,
                            centre + Vec2::new(x0 as f32, y as f32),
                            Vec2::new((x - x0) as f32, 1.0),
                            col,
                        );
                    }
                };
            for x in -half..=half + 1 {
                let d = centre + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - self.com;
                let local = Vec2::new(d.x * c + d.y * s, -d.x * s + d.y * c) + COM;
                let t = local + ORIGIN;
                let px = if x <= half {
                    self.template
                        .get(t.x.floor() as i32, t.y.floor() as i32)
                        .filter(|&(_, a)| a > 0.0)
                        .map(|(col, a)| linear(col, a))
                } else {
                    None
                };
                match (px, &run) {
                    (Some(col), Some((_, rc))) if *rc == col => {}
                    (Some(col), _) => {
                        flush(ctx, &mut run, x);
                        run = Some((x, col));
                    }
                    (None, _) => flush(ctx, &mut run, x),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: f32 = 1760.0;

    #[test]
    fn cut_one_chain_and_it_hangs_under_the_other_cut_both_and_it_lands_upright() {
        let crown = Vec2::new(100.0, 100.0);
        let mut bell = HangingBell::new(crown, [40.0, 40.0]);
        assert!(bell.hold(0).is_some() && bell.hold(1).is_some());
        //? Cut the right chain halfway up.
        let right = AABB::new(Vec2::new(114.0, 70.0), Vec2::new(10.0, 10.0));
        assert!(matches!(bell.strike(&right), Some(BellEvent::Cut { .. })));
        assert_eq!(bell.state, BellState::Swinging);
        for _ in 0..900 {
            bell.fixed_update(1.0 / 60.0, G, 400.0);
        }
        //? Settled: its weight straight under the left bolt, the yoke tipped up on the
        //? cut side.
        let bolt = bell.chains[0].bolt;
        assert!(
            (bell.com.x - bolt.x).abs() < 2.0,
            "com {:?} bolt {bolt:?}",
            bell.com
        );
        assert!(bell.angle > 0.15, "leans: {}", bell.angle);

        assert!(bell.hold(1).is_none() && bell.cut_held(1).is_none());
        assert!(bell.cut_held(0).is_some());
        assert_eq!(bell.state, BellState::Falling);
        let mut landed = false;
        for _ in 0..900 {
            if matches!(
                bell.fixed_update(1.0 / 60.0, G, 400.0),
                Some(BellEvent::Landed { .. })
            ) {
                landed = true;
            }
        }
        assert!(landed);
        assert!(bell.angle.abs() < 0.1, "settled on its lip: {}", bell.angle);
        let lip = bell.to_world(Vec2::new(0.0, 74.0)).y;
        assert!((lip - 400.0).abs() < 2.0, "resting on the floor: {lip}");
    }
}
