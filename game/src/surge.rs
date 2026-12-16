/**--------------------------------------------------------------------------------
 *!  What runs at her and cannot be parried (step 13): the sheet of fire a Stoker lets
 *?  out along the floor, and the waves the furnaces' Warden beats up in his pit.
 *?  Both go over or they kill. Fire is a head with a burning tail behind it; a wave is
 *?  one crest. Neither hurts a worker: they know where to stand.
 *--------------------------------------------------------------------------------**/
use engine::{AABB, Vec2};

const DT: f32 = 1.0 / 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Fire,
    Wave,
    //? The founder's bell slammed into the floor: a jolt that runs out both ways.
    Shock,
}

#[derive(Debug, Clone, Copy)]
pub struct Surge {
    pub kind: Kind,
    //* The floor it runs along, or the metal's surface.
    pub base: f32,
    pub from: f32,
    pub head: f32,
    pub dir: f32,
    //* As far as it can go.
    end: f32,
    pub age: u16,
    //? Ticks since the head stopped.
    pub spent: u16,
}

impl Surge {
    pub const FIRE_HIGH: f32 = 17.0;
    pub const WAVE_HIGH: f32 = 54.0;
    const FIRE_SPEED: f32 = 205.0;
    const WAVE_SPEED: f32 = 140.0;
    pub const SHOCK_HIGH: f32 = 20.0;
    const SHOCK_SPEED: f32 = 250.0;
    const FIRE_FAR: f32 = 216.0;
    //? How long the floor burns behind the head.
    pub const TAIL: u16 = 18;

    //? `lo`, `hi`: the ledge's or the pit's ends.
    pub fn new(kind: Kind, at: Vec2, dir: f32, lo: f32, hi: f32) -> Self {
        let far = match kind {
            Kind::Fire => Self::FIRE_FAR,
            Kind::Wave | Kind::Shock => f32::INFINITY,
        };
        Self {
            kind,
            base: at.y,
            from: at.x,
            head: at.x,
            dir,
            end: (at.x + dir * far).clamp(lo, hi),
            age: 0,
            spent: 0,
        }
    }

    fn speed(&self) -> f32 {
        match self.kind {
            Kind::Fire => Self::FIRE_SPEED,
            Kind::Wave => Self::WAVE_SPEED,
            Kind::Shock => Self::SHOCK_SPEED,
        }
    }

    //? One tick. False once there is nothing left of it.
    pub fn step(&mut self, solids: &[AABB]) -> bool {
        self.age += 1;
        if self.spent > 0 {
            self.spent += 1;
            return self.spent < Self::TAIL;
        }
        self.head += self.dir * self.speed() * DT;
        let nose = AABB::new(Vec2::new(self.head, self.base - 8.0), Vec2::new(4.0, 8.0));
        let wall = self.kind != Kind::Wave && solids.iter().any(|s| s.check_collision(&nose));
        if (self.head - self.end) * self.dir >= 0.0 || wall {
            self.spent = 1;
        }
        true
    }

    //? How high it stands at `x`, 0 to 1, for what it hits and for drawing it.
    pub fn at(&self, x: f32) -> f32 {
        let behind = (self.head - x) * self.dir;
        match self.kind {
            Kind::Fire => {
                let tail = self.speed() * DT * f32::from(Self::TAIL);
                let gone = self.speed() * DT * f32::from(self.spent);
                let started = (x - self.from) * self.dir >= 0.0;
                if started && (0.0..tail - gone).contains(&behind) {
                    1.0 - 0.45 * behind / tail
                } else {
                    0.0
                }
            }
            Kind::Shock => {
                let left = 1.0 - f32::from(self.spent) / f32::from(Self::TAIL);
                let wide = if behind < 0.0 { 5.0 } else { 20.0 };
                (-(behind / wide).powi(2)).exp() * left
            }
            Kind::Wave => {
                let left = 1.0 - f32::from(self.spent) / f32::from(Self::TAIL);
                let grown = (f32::from(self.age) / 14.0).min(1.0);
                //* Steep in front, sloping away behind.
                let wide = if behind < 0.0 { 11.0 } else { 26.0 };
                (-(behind / wide).powi(2)).exp() * left * grown
            }
        }
    }

    pub fn hits(&self, body: &AABB) -> bool {
        let (high, inset) = match self.kind {
            Kind::Fire => (Self::FIRE_HIGH, 2.0),
            Kind::Wave => (Self::WAVE_HIGH, 0.0),
            Kind::Shock => (Self::SHOCK_HIGH, 1.0),
        };
        let feet = self.base - body.max().y;
        let under = body.min().y < self.base + 4.0;
        under
            && [body.min().x + inset, body.center.x, body.max().x - inset]
                .iter()
                .any(|x| self.at(*x) * high > feet + 3.0 && self.at(*x) > 0.25)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //? She stands at 100 px from where it starts and jumps `at` ticks in, or never.
    fn survives(kind: Kind, jump: Option<u16>) -> bool {
        let mut s = Surge::new(kind, Vec2::new(0.0, 100.0), 1.0, -50.0, 400.0);
        //* On a low plate the Warden's waves reach over.
        let floor = if kind == Kind::Wave { 68.0 } else { 100.0 };
        let (mut y, mut vy) = (floor, 0.0f32);
        for t in 0..240u16 {
            if jump == Some(t) {
                vy = -600.0;
            }
            if vy != 0.0 || y < floor {
                vy += 1760.0 * DT;
                y = (y + vy * DT).min(floor);
                if y >= floor {
                    vy = 0.0;
                }
            }
            let her = AABB::new(Vec2::new(100.0, y - 12.0), Vec2::new(8.0, 24.0));
            let on = s.step(&[]);
            if on && s.hits(&her) {
                return false;
            }
        }
        true
    }

    #[test]
    fn it_kills_who_stands_and_a_jump_in_time_clears_it() {
        for kind in [Kind::Fire, Kind::Wave, Kind::Shock] {
            assert!(!survives(kind, None), "{kind:?}");
            let ways = (0..70).filter(|t| survives(kind, Some(*t))).count();
            println!("{kind:?}: {ways} ticks to jump in");
            assert!((8..30).contains(&ways), "{kind:?}: {ways}");
        }
    }

    #[test]
    fn fire_stops_at_a_wall_and_at_the_end_of_its_ledge() {
        let wall = AABB::new(Vec2::new(80.0, 60.0), Vec2::new(16.0, 200.0));
        let mut s = Surge::new(Kind::Fire, Vec2::new(0.0, 100.0), 1.0, -50.0, 400.0);
        while s.step(&[wall]) {}
        assert!(s.head < 76.0);
        let mut s = Surge::new(Kind::Fire, Vec2::new(0.0, 100.0), 1.0, -50.0, 60.0);
        while s.step(&[]) {}
        assert!(s.head < 64.0);
    }
}
