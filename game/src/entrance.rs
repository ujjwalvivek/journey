/**--------------------------------------------------------------------------------
 *!  Entrances (step 17, LEVELS.md): the first time she meets each of the six.
 *?  The view leaves her and goes to them, they do the one thing that is theirs, their name is
 *?  stamped, and it comes back as the fight starts. Played in the game itself, with the same
 *?  figures. Once each; dying goes straight to the fight, and any button skips the rest.
 *?  Until it has played they wait where it finds them, and nothing wakes them.
 *--------------------------------------------------------------------------------**/
use crate::art::tuner::ease;
use crate::audio::AudioEvent;
use crate::enemy::{Enemy, EnemyState, EnemyType, HALL_PHRASE};
use crate::rigger::SHORTEST;
use engine::Vec2;

//? The view goes there and comes back; a skipped one comes back quicker.
pub const THERE: u16 = 38;
pub const BACK: u16 = 34;
pub const CUT: u16 = 14;
//? The press that brought her here does not skip it.
pub const DEAF: u16 = 20;
pub const BARS: f32 = 34.0;

//? The tower's: his arm goes up to the hook, takes the bell off it, and comes down.
const REACHES: (u16, u16) = (46, 64);
const LOWERS: (u16, u16) = (78, 108);
const ON_HOOK: f32 = 1.95;
const AT_SIDE: f32 = 0.35;
const TURNS: u16 = 114;
//? The hall's: from the far end of it, past the edge of any view of hers.
const WALKS: (u16, u16) = (4, 140);
const STRIDE: f32 = 76.0;
//? The shafts': let down fast, stopped short.
const DROPS: (u16, u16) = (40, 78);
//? The furnaces': how deep he is, and when he comes up.
const DEEP: f32 = 130.0;
const RISES: (u16, u16) = (62, 122);
//? The Listener hangs the fork up, goes along the row with a hand on every one, and stands at
//? the end of it. Then the row begins to hum by itself, from the middle out.
const HANGS_UP: (u16, u16) = (54, 72);
const ALONG: (u16, u16) = (92, 190);
pub const ROW: f32 = 42.0;
pub const FORKS: usize = 7;
const LETS_GO: u16 = 206;
const HUMS: u16 = 218;
const HEARS: u16 = 246;
//? The founder has an iron bar in the teeth of the wheel over him. Three heaves, and the machine takes it.
const HEAVES: [(u16, u16); 3] = [(34, 66), (112, 146), (230, 272)];
const HEAVE: f32 = 0.26;
pub const ALL_OF_IT: f32 = HEAVE * 3.0;
pub const CATCHES: u16 = 272;
//? Where he stands, from the wheel's hub, and the least the machine swings the bell.
pub const AT_WHEEL: f32 = 58.0;
pub const IDLES: f32 = 0.08;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Tower,
    Hall,
    Shafts,
    Furnaces,
    Listener,
    Founder,
}

//? Something to look at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Place,
    Rack,
    Wheel,
    //* Him and the great bell.
    Both,
}

//? When the Listener's hand is on a fork of the row.
fn touched(k: usize) -> u16 {
    ALONG.0 + (f32::from(ALONG.1 - ALONG.0) * k as f32 / (FORKS - 1) as f32) as u16
}

//? The scene while it plays.
#[derive(Debug, Clone, Copy)]
pub struct Entrance {
    //* Which of the floor's enemies.
    pub enemy: usize,
    pub who: Who,
    pub t: u16,
    //* Where the view was.
    pub from: Vec2,
    pub skipped: bool,
    //* Ticks since the view started back, and where it was then: its middle, how close.
    pub back: Option<u16>,
    pub last: (Vec2, f32),
    pub zoom: f32,
}

fn part(t: u16, (from, to): (u16, u16)) -> f32 {
    (f32::from(t.saturating_sub(from)) / f32::from(to - from)).min(1.0)
}

impl Who {
    pub fn name(self) -> &'static str {
        match self {
            Who::Tower => "THE TOWER WARDEN",
            Who::Hall => "THE HALL WARDEN",
            Who::Shafts => "THE SHAFT WARDEN",
            Who::Furnaces => "THE FURNACE WARDEN",
            Who::Listener => "THE LISTENER",
            Who::Founder => "THE FOUNDER",
        }
    }

    //? When the name is stamped, and when the view starts back.
    pub fn stamped(self) -> u16 {
        match self {
            Who::Tower => 132,
            Who::Hall => 152,
            Who::Shafts => 112,
            Who::Furnaces => 136,
            Who::Listener => 268,
            Who::Founder => 350,
        }
    }

    pub fn leaves(self) -> u16 {
        self.stamped()
            + match self {
                Who::Listener | Who::Founder => 104,
                _ => 84,
            }
    }

    //? What the view goes to, from when to when, and how close: in whole steps, so that a
    //? pixel stays square while it holds.
    pub fn shots(self) -> &'static [(u16, u16, Spot, f32)] {
        match self {
            Who::Listener => &[
                (0, THERE, Spot::Rack, 3.0),
                (ALONG.0, ALONG.1 + 10, Spot::Place, 3.0),
                (HEARS, HEARS + 24, Spot::Place, 2.0),
            ],
            Who::Founder => &[
                (0, 46, Spot::Wheel, 1.0),
                (74, 124, Spot::Place, 2.0),
                (162, 224, Spot::Both, 1.0),
            ],
            _ => &[(0, THERE, Spot::Place, 2.0)],
        }
    }

    //? What is heard, and when.
    pub fn sounds(self, t: u16) -> Vec<AudioEvent> {
        use AudioEvent::{Fling, Hammer, MenuNote, ParryNote, Splash, Toll, Turned};
        if t == self.stamped() {
            return match self {
                Who::Founder => vec![Toll],
                Who::Listener => vec![ParryNote(0), ParryNote(2), ParryNote(4)],
                _ => vec![AudioEvent::Strike],
            };
        }
        match (self, t) {
            (Who::Tower, 64) => vec![Turned],
            (Who::Tower, 104) => vec![ParryNote(0)],
            (Who::Hall, 30 | 66 | 102) => vec![AudioEvent::Land],
            (Who::Hall, 138) => vec![ParryNote(0)],
            (Who::Shafts, 40) => vec![Fling],
            (Who::Shafts, 78) => vec![Hammer, ParryNote(0)],
            (Who::Furnaces, 62 | 92) => vec![Splash],
            (Who::Furnaces, 118) => vec![ParryNote(0)],
            (Who::Listener, 30) => vec![MenuNote(6)],
            (Who::Listener, 72) => vec![MenuNote(7)],
            (Who::Listener, _) if t >= HUMS => match t - HUMS {
                0 => vec![MenuNote(3)],
                12 => vec![MenuNote(2)],
                24 => vec![MenuNote(1)],
                _ => Vec::new(),
            },
            (Who::Listener, _) => (0..FORKS)
                .find(|k| touched(*k) == t)
                .map(|k| MenuNote(6 - k as u8))
                .into_iter()
                .collect(),
            (Who::Founder, 46 | 124 | 244) => vec![Turned],
            (Who::Founder, CATCHES) => vec![Hammer],
            _ => Vec::new(),
        }
    }
}

impl Entrance {
    //? One tick. True once it is over.
    pub fn step(&mut self) -> bool {
        self.t += 1;
        if let Some(b) = &mut self.back {
            *b += 1;
            return *b >= self.returns();
        }
        if self.t >= self.who.leaves() || self.skipped && self.t > DEAF {
            self.t = self.t.max(self.who.leaves());
            self.back = Some(0);
        }
        false
    }

    fn returns(&self) -> u16 {
        if self.skipped { CUT } else { BACK }
    }

    //? How far the view is from her to them, 0 to 1.
    pub fn away(&self) -> f32 {
        let there = ease(part(self.t, (0, THERE)));
        match self.back {
            Some(b) => there * (1.0 - ease(part(b, (0, self.returns())))),
            None => there,
        }
    }

    //? The middle of the view, and how close it is. `at`: where a spot is, seen so close.
    pub fn view(&mut self, her: Vec2, at: impl Fn(Spot, f32) -> Vec2) -> (Vec2, f32) {
        if let Some(b) = self.back {
            let k = ease(part(b, (0, self.returns())));
            let (from, zoom) = self.last;
            return (from + (her - from) * k, zoom.powf(1.0 - k));
        }
        let mut now = (her, 1.0f32);
        for &(from, to, spot, zoom) in self.who.shots() {
            let k = ease(part(self.t, (from, to)));
            now.0 += (at(spot, zoom) - now.0) * k;
            now.1 *= (zoom / now.1).powf(k);
        }
        self.last = now;
        now
    }

    //? Ticks since the name was stamped, and how much of it shows.
    pub fn stamp(&self) -> Option<(u16, f32)> {
        //* Skipped before it was: it never is.
        if self.skipped && self.back.is_some() {
            return None;
        }
        let since = self.t.checked_sub(self.who.stamped())?;
        let left = self.back.map_or(1.0, |b| 1.0 - part(b, (0, BACK / 2)));
        Some((since, left))
    }
}

//? A hand on the tower Warden's bell: how high the arm is, and how the bell hangs from it, if
//? he has it.
#[derive(Debug, Clone, Copy)]
pub struct Held {
    pub arm: f32,
    pub bell: Option<f32>,
}

impl Enemy {
    pub fn who(&self) -> Option<Who> {
        if self.enemy_type != EnemyType::Warden {
            return None;
        }
        Some(if self.founder.is_some() {
            Who::Founder
        } else if self.duel.is_some() {
            Who::Listener
        } else if self.wade.is_some() {
            Who::Furnaces
        } else if self.hang.is_some() {
            Who::Shafts
        } else if self.phrase == HALL_PHRASE {
            Who::Hall
        } else {
            Who::Tower
        })
    }

    //? Not met yet: it waits where its entrance finds it.
    pub fn wait_for_her(&mut self) {
        self.stage = self.who().map(|_| 0);
        self.take_place(0);
    }

    //? Where it is and which way it looks, `t` ticks into its entrance. They all come to her
    //? from the far side: `stage_side` is the way to her.
    pub fn take_place(&mut self, t: u16) {
        let home = self.spawn_position;
        let on = self.stage_side;
        match self.who() {
            Some(Who::Tower) => self.entity.facing_right = (t < TURNS) != (on > 0.0),
            Some(Who::Hall) => {
                let long = f32::from(WALKS.1 - WALKS.0) / 60.0 * STRIDE;
                let left = 1.0 - part(t, WALKS);
                self.entity.position.x = home.x - on * long * left;
                self.entity.facing_right = on > 0.0;
                let walks = t > WALKS.0 && t < WALKS.1;
                //* For the drawing of it: the ground is crossed above.
                self.entity.velocity.x = if walks { on * STRIDE } else { 0.0 };
                self.state = if walks {
                    EnemyState::Patrol { direction: 1 }
                } else {
                    EnemyState::Idle
                };
            }
            Some(Who::Shafts) => {
                if let Some(h) = &mut self.hang {
                    let p = part(t, DROPS);
                    h.len = SHORTEST + (h.want - SHORTEST) * p * p;
                    if t < DROPS.1 {
                        (h.angle, h.speed) = (0.0, 0.0);
                    } else if t == DROPS.1 {
                        h.speed = 0.9;
                    }
                    self.entity.position = h.body();
                }
                self.entity.facing_right = on > 0.0;
            }
            Some(Who::Furnaces) => {
                if let Some(w) = &mut self.wade {
                    w.sunk = DEEP * (1.0 - ease(part(t, RISES)));
                }
                self.entity.facing_right = on > 0.0;
            }
            Some(Who::Listener) => {
                //* From the near end of the rack to the far one.
                self.entity.position.x = home.x + on * ROW * (1.0 - part(t, ALONG));
                self.entity.facing_right = (t < HEARS) != (on > 0.0);
            }
            //* He does not hear her, and does not turn.
            Some(Who::Founder) | None => {}
        }
    }

    //? How much of the dark is still on it.
    pub fn shade(&self) -> f32 {
        let Some(t) = self.stage else {
            return 0.0;
        };
        match self.who() {
            Some(Who::Shafts) => 1.0 - part(t, (DROPS.0 + 4, DROPS.1 - 6)),
            _ => 0.0,
        }
    }

    pub fn held(&self) -> Option<Held> {
        let t = self.stage.filter(|_| self.who() == Some(Who::Tower))?;
        let up = ease(part(t, REACHES));
        let down = ease(part(t, LOWERS));
        //* Taken by its haft, it hangs straight, and swings once as his arm stops.
        let late = f32::from(t.saturating_sub(LOWERS.1 - 8));
        let sway = 0.5 * (late * 0.16).sin() * (-late / 22.0).exp();
        let lift = 0.14 * part(t, (REACHES.1, LOWERS.0));
        Some(Held {
            arm: AT_SIDE + (ON_HOOK + lift - AT_SIDE) * (up - down),
            bell: (t >= REACHES.1).then_some(AT_SIDE * down + sway),
        })
    }

    //? The Listener's free hand, from the ear (0) to the rack (1), then down (2), and whether
    //? the fork is in it.
    pub fn listens(&self) -> Option<(f32, bool)> {
        let t = self.stage.filter(|_| self.who() == Some(Who::Listener))?;
        let k = ease(part(t, HANGS_UP)) + ease(part(t, (ALONG.1, LETS_GO)));
        (k < 2.0).then_some((k, t < HANGS_UP.1))
    }
}

impl Enemy {
    //? How far into a step the Listener is, going along the row.
    pub fn strolls(&self) -> Option<f32> {
        let t = self.stage.filter(|_| self.who() == Some(Who::Listener))?;
        (t > ALONG.0 && t < ALONG.1).then(|| f32::from(t - ALONG.0) * 0.16)
    }

    //? How hard each fork of the row rings, 0 to 1: as it is touched, and then by itself.
    pub fn row(&self) -> [f32; FORKS] {
        let Some(t) = self.stage.filter(|_| self.who() == Some(Who::Listener)) else {
            return [0.0; FORKS];
        };
        std::array::from_fn(|k| {
            let since = t.checked_sub(touched(k)).map_or(99.0, f32::from);
            let off = (k as i32 - FORKS as i32 / 2).unsigned_abs() as u16;
            let hum = part(t, (HUMS + off * 12, HUMS + off * 12 + 20));
            let dies = 1.0 - part(t, (Who::Listener.stamped() + 40, Who::Listener.leaves()));
            (1.0 - since / 34.0).max(hum * dies).max(0.0)
        })
    }
}

//? How far round the founder has pushed the wheel, and where his hand is on it: 0 as he
//? takes hold, 1 as he lets go. No hand once the machine has it.
pub fn heaves(t: u16) -> (f32, Option<f32>) {
    //* Slow to start and slow to stop: it is heavy.
    let turned = HEAVES.iter().map(|h| ease(part(t, *h))).sum::<f32>() * HEAVE;
    if t >= CATCHES {
        return (turned, None);
    }
    //* Back for the next tooth as soon as one is done.
    let next = HEAVES.iter().position(|h| t < h.1).unwrap_or(0);
    let pushed = ease(part(t, HEAVES[next]));
    let back = match next {
        0 => 1.0,
        n => ease(part(t, (HEAVES[n - 1].1 + 6, HEAVES[n - 1].1 + 28))),
    };
    (turned, Some(pushed + (1.0 - back) * (1.0 - pushed)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(who: Who) -> Entrance {
        Entrance {
            enemy: 0,
            who,
            t: 0,
            from: Vec2::ZERO,
            skipped: false,
            back: None,
            last: (Vec2::ZERO, 1.0),
            zoom: 1.0,
        }
    }
    const ALL: [Who; 6] = [
        Who::Tower,
        Who::Hall,
        Who::Shafts,
        Who::Furnaces,
        Who::Listener,
        Who::Founder,
    ];

    #[test]
    fn they_last_three_to_five_seconds_and_the_last_two_longer() {
        for who in ALL {
            let mut e = scene(who);
            let mut ticks = 1;
            while !e.step() {
                ticks += 1;
            }
            let long = match who {
                Who::Listener | Who::Founder => 360..=500,
                _ => 180..=300,
            };
            assert!(long.contains(&ticks), "{who:?} {ticks}");
            assert!(e.away() < 0.01);
        }
    }

    #[test]
    fn a_button_ends_one_at_once_but_not_before_it_is_heard() {
        let mut e = scene(Who::Hall);
        e.skipped = true;
        let mut ticks = 1;
        while !e.step() {
            ticks += 1;
            assert!(e.stamp().is_none() || e.back.is_none());
        }
        assert!(ticks > DEAF && ticks <= DEAF + CUT + 2, "{ticks}");
    }

    //? Whatever was skipped, they end up where the fight wants them.
    #[test]
    fn they_end_in_their_places() {
        let home = Vec2::new(400.0, 100.0);
        let mut e = Enemy::new(home, EnemyType::Warden);
        e.phrase = HALL_PHRASE;
        e.stage_side = -1.0;
        e.wait_for_her();
        //* Further off than she can see when it starts.
        assert!(e.entity.position.x > home.x + 150.0);
        e.take_place(Who::Hall.leaves());
        assert!((e.entity.position.x - home.x).abs() < 0.5);
        assert!(!e.entity.facing_right && e.state == EnemyState::Idle);

        let mut e = Enemy::new(home, EnemyType::Warden);
        e.hang = Some(crate::rigger::Hang::new(home, -60.0));
        e.wait_for_her();
        assert!(e.entity.position.y < home.y - 60.0);
        e.take_place(DROPS.1);
        assert!((e.entity.position - home).length() < 1.0);
    }
}
