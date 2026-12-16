/**--------------------------------------------------------------------------------
 *!  What the sling does with a piece of flung metal (step 20): the hook goes out and
 *?  bites, the metal comes round her head on the line, faster and faster, and is let go.
 *?  It is hot: a worker it meets on the way round reels. molten.rs has the metal itself.
 *--------------------------------------------------------------------------------**/
use crate::enemy::EnemyHandle;
use engine::Vec2;

//? Ticks until the hook is in it, and round her.
pub const OUT: u16 = 5;
const ROUND: u16 = 28;
const TURNS: f32 = 1.35;
const CLOSE: f32 = 38.0;

#[derive(Debug, Clone)]
pub struct Whirl {
    pub t: u16,
    //? Where it was caught, and where from there about her.
    pub caught: Vec2,
    from: Vec2,
    side: f32,
    pub source: EnemyHandle,
    pub met: Vec<usize>,
}

impl Whirl {
    pub fn new(caught: Vec2, her: Vec2, source: EnemyHandle) -> Self {
        let from = caught - Self::middle(her);
        Self {
            t: 0,
            caught,
            from,
            //* Up and over first, whichever side it came from.
            side: if from.x >= 0.0 { -1.0 } else { 1.0 },
            source,
            met: Vec::new(),
        }
    }

    fn middle(her: Vec2) -> Vec2 {
        her - Vec2::new(0.0, 8.0)
    }

    //? Where it is this tick.
    pub fn at(&self, her: Vec2) -> Vec2 {
        if self.t <= OUT {
            return self.caught;
        }
        let k = (f32::from(self.t - OUT) / f32::from(ROUND)).min(1.0);
        let turn = self.side * std::f32::consts::TAU * TURNS * k.powf(1.7);
        let angle = self.from.y.atan2(self.from.x) + turn;
        let near = 1.0 - (1.0 - (k / 0.4).min(1.0)).powi(2);
        let r = self.from.length() + (CLOSE - self.from.length()) * near;
        let (s, c) = angle.sin_cos();
        //* Under her it passes close over the floor.
        let low = if s > 0.0 { 1.0 - 0.72 * near } else { 1.0 };
        Self::middle(her) + Vec2::new(c, s * low) * r
    }

    pub fn done(&self) -> bool {
        self.t >= OUT + ROUND
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_in_from_where_it_was_and_never_jumps() {
        let source = EnemyHandle {
            index: 0,
            generation: 0,
        };
        for caught in [Vec2::new(150.0, -60.0), Vec2::new(-90.0, 20.0)] {
            let mut w = Whirl::new(caught, Vec2::ZERO, source);
            let mut was = w.at(Vec2::ZERO);
            assert_eq!(was, caught);
            while !w.done() {
                w.t += 1;
                let at = w.at(Vec2::ZERO);
                assert!((at - was).length() < 34.0, "tick {}: {was} to {at}", w.t);
                was = at;
            }
            assert!(was.length() < 60.0);
        }
    }
}
