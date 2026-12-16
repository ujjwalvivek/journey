/**--------------------------------------------------------------------------------
 *!  The tower's dented bell goes into the metal (LORE.md, floor 4).
 *?  It hangs over the standing pit in the frame it had at the top of the tower. When she
 *?  comes near the chain runs out: it goes down, rings once as it touches, and is gone.
 *?  Nothing she does stops it, and no word is said.
 *--------------------------------------------------------------------------------**/
use engine::Vec2;

const HIGH: f32 = 118.0;
const NEAR: Vec2 = Vec2::new(250.0, 120.0);
const LOWER: f32 = 34.0;
const SINK: f32 = 13.0;
pub const DEEP: f32 = 46.0;

#[derive(Debug, Clone, Copy)]
pub struct Offering {
    //* Where it meets the metal, and the foot of the frame over that (negative: under).
    pub at: Vec2,
    pub over: f32,
    going: bool,
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Touches,
    Gone,
}

impl Offering {
    pub fn new(at: Vec2) -> Self {
        Self {
            at,
            over: HIGH,
            going: false,
            speed: 0.0,
        }
    }

    pub fn gone(&self) -> bool {
        self.over <= -DEEP
    }

    pub fn step(&mut self, her: Vec2, dt: f32) -> Option<Event> {
        let d = (her - self.at).abs();
        self.going |= d.x < NEAR.x && d.y < NEAR.y;
        if !self.going || self.gone() {
            return None;
        }
        let was = self.over;
        let goal = if was > 0.0 { LOWER } else { SINK };
        self.speed += (goal - self.speed) * (dt * 2.5).min(1.0);
        self.over -= self.speed * dt;
        if was > 0.0 && self.over <= 0.0 {
            return Some(Event::Touches);
        }
        (was > -DEEP && self.gone()).then_some(Event::Gone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_for_her_goes_in_once_and_is_gone() {
        let at = Vec2::new(500.0, 100.0);
        let mut o = Offering::new(at);
        for _ in 0..600 {
            assert_eq!(o.step(Vec2::new(0.0, 60.0), 1.0 / 60.0), None);
        }
        assert_eq!(o.over, HIGH);
        //* Near once is enough: going away does not stop it.
        o.step(at - Vec2::new(200.0, 40.0), 1.0 / 60.0);
        let events: Vec<Event> = (0..900)
            .filter_map(|_| o.step(Vec2::ZERO, 1.0 / 60.0))
            .collect();
        assert_eq!(events, [Event::Touches, Event::Gone]);
    }
}
