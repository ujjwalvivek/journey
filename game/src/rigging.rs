/**--------------------------------------------------------------------------------
 *!  Everything that hangs to be hooked on a floor: the bells on their own chains, and
 *?  the counterweights (step 12), two bells on one chain over a pair of wheels.
 *?  Hang from one and it goes down, its partner goes up by as much; let go and they
 *?  settle level again, slowly. Nothing else moves them.
 *--------------------------------------------------------------------------------**/
use crate::anchor_bell::AnchorBell;
use crate::level::Level;
use engine::Vec2;

//? Middle of a pair to either bell, and the wheels' size.
pub const HALF: f32 = 80.0;
pub const WHEEL: f32 = 19.0;
//? How far one can go down below level.
const FURTHEST: f32 = 104.0;
//? With her on it: how soon it gathers speed, and the most it reaches.
const GATHER: f32 = 120.0;
const FASTEST: f32 = 78.0;
//? Going back on their own.
const SETTLE: f32 = 34.0;

#[derive(Debug, Clone, Copy)]
pub struct Pair {
    //* Between the bells when they hang level.
    pub middle: Vec2,
    //* Height of the wheels' axles.
    pub axle: f32,
    //? How far the left bell is below level (and the right one above it), and how fast.
    pub shift: f32,
    pub speed: f32,
}

impl Pair {
    pub fn new(middle: Vec2, axle: f32) -> Self {
        Self {
            middle,
            axle,
            shift: 0.0,
            speed: 0.0,
        }
    }

    //? The upper bell stops short of its wheel.
    fn most(&self) -> f32 {
        (self.middle.y - self.axle - 44.0).clamp(0.0, FURTHEST)
    }

    //? `load`: which side she hangs from, -1 left, 1 right, 0 neither.
    pub fn step(&mut self, dt: f32, load: f32) {
        let goal = if load != 0.0 {
            -load * FASTEST
        } else {
            (-self.shift * 1.4).clamp(-SETTLE, SETTLE)
        };
        let step = GATHER * dt;
        self.speed += (goal - self.speed).clamp(-step, step);
        self.shift += self.speed * dt;
        let most = self.most();
        if self.shift.abs() > most {
            self.shift = self.shift.clamp(-most, most);
            self.speed = 0.0;
        }
    }

    //? Where each bell hangs at rest on its length of chain, left then right.
    fn rests(&self) -> [Vec2; 2] {
        [
            self.middle + Vec2::new(-HALF, self.shift),
            self.middle + Vec2::new(HALF, -self.shift),
        ]
    }
}

#[derive(Debug, Default)]
pub struct Rigging {
    //? The single bells in the level's order, then two for every pair.
    pub bells: Vec<AnchorBell>,
    pub pairs: Vec<Pair>,
    singles: usize,
}

impl Rigging {
    //? Hang what the level has, or after it has moved, hang it where it is now.
    pub fn place(&mut self, level: &Level) {
        self.singles = level.grapple_nodes.len();
        if self.pairs.len() != level.pairs.len() {
            self.pairs = level.pairs.iter().map(|p| Pair::new(p.0, p.1)).collect();
        }
        for (pair, &(middle, axle)) in self.pairs.iter_mut().zip(&level.pairs) {
            (pair.middle, pair.axle) = (middle, axle);
        }
        let nodes = level.grapple_nodes.iter().zip(&level.bolts);
        let singles = nodes.map(|(n, bolt)| (n.position, *bolt));
        let paired = self
            .pairs
            .iter()
            .flat_map(|p| p.rests().map(|r| (r, p.axle)));
        let all: Vec<(Vec2, f32)> = singles.chain(paired).collect();
        self.bells.truncate(all.len());
        for (i, (rest, bolt)) in all.into_iter().enumerate() {
            match self.bells.get_mut(i) {
                Some(b) => b.place(rest, bolt),
                None => self.bells.push(AnchorBell::new(rest, bolt)),
            }
        }
    }

    //? One tick. `held`: the bell her hook is in, what her rope did to it, and her hands.
    pub fn step(
        &mut self,
        level: &Level,
        dt: f32,
        time: f32,
        held: Option<(usize, Vec2, Vec2)>,
        passing: Option<(Vec2, Vec2)>,
    ) {
        for (k, pair) in self.pairs.iter_mut().enumerate() {
            let left = self.singles + k * 2;
            let load = match held {
                Some((i, ..)) if i == left => -1.0,
                Some((i, ..)) if i == left + 1 => 1.0,
                _ => 0.0,
            };
            pair.step(dt, load);
        }
        self.place(level);
        for (i, bell) in self.bells.iter_mut().enumerate() {
            let draught = (time * 0.7 + i as f32 * 2.3).sin() * 22.0;
            let mut rope = None;
            if let Some((_, tug, hands)) = held.filter(|h| h.0 == i) {
                rope = Some(hands - bell.lip());
                bell.knock(tug);
            } else if let Some((at, vel)) = passing
                && (bell.centre() - at).length() < 26.0
                && vel.length() > 60.0
            {
                bell.knock(Vec2::new(vel.x * 0.04, 0.0));
            }
            bell.step(dt, draught, rope);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_goes_down_as_the_other_goes_up_and_they_settle_level() {
        let mut p = Pair::new(Vec2::new(200.0, 300.0), 100.0);
        for _ in 0..90 {
            p.step(1.0 / 60.0, -1.0);
        }
        let [left, right] = p.rests();
        assert!(left.y > 340.0, "left at {}", left.y);
        assert!((left.y + right.y - 600.0).abs() < 0.01);
        for _ in 0..600 {
            p.step(1.0 / 60.0, -1.0);
        }
        assert!(p.rests()[1].y > p.axle + 40.0);
        let mut slowest = 0.0f32;
        for _ in 0..900 {
            p.step(1.0 / 60.0, 0.0);
            slowest = slowest.min(p.speed);
        }
        assert!(p.shift.abs() < 1.0, "still {} off", p.shift);
        assert!(slowest > -40.0);
    }
}
