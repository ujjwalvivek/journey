/**--------------------------------------------------------------------------------
 *!  The bells she hooks: each a weight on a chain, never a fixed point.
 *?  A bell swings under its bolt in the draught, when she passes, and above all when she
 *?  hangs from it: the rope's pull moves it, and what it does moves her. It also tips on
 *?  the end of its chain, toward the rope in its lip, and rocks when let go. The hook
 *?  sits in the lip, wherever that is this tick.
 *--------------------------------------------------------------------------------**/
use crate::config::GRAVITY;
use engine::Vec2;

//? How heavy a bell is against her.
const WEIGHT: f32 = 3.0;
//? Its middle to the lip.
pub const LIP: f32 = 14.0;
const FURTHEST: f32 = 0.75;
//? Air and the bolt taking the swing out of it.
const DRAG: f32 = 0.55;
//? Tipping on the chain's end: how hard it rights itself and how soon it settles.
const RIGHTING: f32 = 90.0;
const SETTLING: f32 = 4.5;
const TIP_MOST: f32 = 0.6;

#[derive(Debug, Clone, Copy)]
pub struct AnchorBell {
    pub bolt: Vec2,
    //* Bolt to the bell's middle.
    len: f32,
    //* Angle of the chain from straight down, right positive, and its speed.
    angle: f32,
    speed: f32,
    tip: f32,
    tip_speed: f32,
}

impl AnchorBell {
    pub fn new(rest: Vec2, bolt_y: f32) -> Self {
        Self {
            bolt: Vec2::new(rest.x, bolt_y),
            len: (rest.y - bolt_y).max(24.0),
            angle: 0.0,
            speed: 0.0,
            tip: 0.0,
            tip_speed: 0.0,
        }
    }

    //? The level has moved, or its art has come in: same bell, same swing.
    pub fn place(&mut self, rest: Vec2, bolt_y: f32) {
        self.bolt = Vec2::new(rest.x, bolt_y);
        self.len = (rest.y - bolt_y).max(24.0);
    }

    pub fn centre(&self) -> Vec2 {
        self.bolt + Vec2::new(self.angle.sin(), self.angle.cos()) * self.len
    }

    //? How far the bell itself is turned.
    pub fn turned(&self) -> f32 {
        self.angle + self.tip
    }

    //? Where the hook holds.
    pub fn lip(&self) -> Vec2 {
        let t = self.turned();
        self.centre() + Vec2::new(t.sin(), t.cos()) * LIP
    }

    //? What she swings about: the lip as it would be without the bell's own rocking, which
    //? would otherwise soak up her swing.
    pub fn hold(&self) -> Vec2 {
        self.bolt + Vec2::new(self.angle.sin(), self.angle.cos()) * (self.len + LIP)
    }

    //? A knock: a change of speed, in pixels a second, as if given to something of her weight.
    pub fn knock(&mut self, change: Vec2) {
        let along = Vec2::new(self.angle.cos(), -self.angle.sin());
        self.speed += change.dot(along) / WEIGHT / self.len;
    }

    //? One tick. `rope`: from the lip to her hands, while the hook is in it.
    pub fn step(&mut self, dt: f32, draught: f32, rope: Option<Vec2>) {
        self.speed += (draught - GRAVITY * 0.6 * self.angle.sin()) / self.len * dt;
        self.speed *= 1.0 - DRAG * dt;
        self.angle += self.speed * dt;
        if self.angle.abs() > FURTHEST {
            self.angle = self.angle.clamp(-FURTHEST, FURTHEST);
            self.speed = 0.0;
        }
        let toward = rope.map_or(0.0, |r| (r.x.atan2(r.y) - self.angle) * 0.45);
        let toward = toward.clamp(-TIP_MOST, TIP_MOST);
        self.tip_speed += (toward - self.tip) * RIGHTING * dt - self.tip_speed * SETTLING * dt;
        //* The chain starting to move drags the top first: the bell lags behind.
        self.tip_speed -= self.speed * 0.6 * dt;
        self.tip += self.tip_speed * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn a_pulled_bell_moves_and_comes_back_to_rest() {
        let rest = Vec2::new(100.0, 200.0);
        let mut b = AnchorBell::new(rest, 80.0);
        for _ in 0..20 {
            b.knock(Vec2::new(25.0, 10.0));
            b.step(DT, 0.0, Some(Vec2::new(60.0, 60.0)));
        }
        assert!(b.centre().x > rest.x + 8.0, "at {}", b.centre());
        assert!(b.turned() > 0.1, "turned {}", b.turned());
        let mut left = 0.0f32;
        for _ in 0..1200 {
            b.step(DT, 0.0, None);
            left = left.min(b.centre().x - rest.x);
        }
        assert!(left < -3.0, "it never swung back past the middle");
        assert!((b.centre() - rest).length() < 2.0, "at {}", b.centre());
        assert!((b.lip() - b.centre()).length() - LIP < 0.01);
    }
}
