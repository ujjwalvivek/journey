/**--------------------------------------------------------------------------------
 *!  Drop hammers (step 12, CAST.md): great iron heads on guides, hauled up and let fall.
 *?  They keep the floor's time and nobody's else: one falls on the first beat of every
 *?  bar, whatever she does. Nothing turns one aside. What is under it when it falls is
 *?  crushed, worker or not. Before it goes it shudders on its latch. Down, or on its way
 *?  up, it is a block of iron like any other: she can stand on it and ride.
 *--------------------------------------------------------------------------------**/
use crate::beat::Beat;
use engine::{AABB, Vec2};

pub const HEAD: Vec2 = Vec2::new(46.0, 40.0);
//? How long it lies after a blow, hangs at the top, shudders, and falls, in ticks.
const LIES: u64 = 16;
const HANGS: u64 = 10;
pub const SHUDDERS: u64 = 26;
const FALLS: u64 = 18;
//? The highest the face of one goes over its plate.
const HIGHEST: f32 = 224.0;
//? Teeth on the ratchet that hauls it: it goes up in this many pulls.
const PULLS: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Down,
    Rising,
    Up,
    Shudder,
    Falling,
}

#[derive(Debug, Clone, Copy)]
pub struct Hammer {
    //* Middle of the plate it falls on, at floor height, and the stone above it.
    pub foot: Vec2,
    pub ceiling: f32,
    //* Floor to the face of the head when it is all the way up.
    lift: f32,
    //* Which third of the bar it falls on.
    turn: u64,
    //* World y of the head's face, now and a tick ago.
    pub face: f32,
    before: f32,
    pub part: Part,
    //? Ticks since it last struck.
    pub since: u64,
}

impl Hammer {
    pub fn new(foot: Vec2, ceiling: f32, turn: u64) -> Self {
        //* Room over the head for someone riding it.
        let room = foot.y - ceiling - HEAD.y - 44.0;
        Self {
            foot,
            ceiling,
            lift: room.clamp(24.0, HIGHEST),
            turn,
            face: foot.y,
            before: foot.y,
            part: Part::Down,
            since: u64::MAX,
        }
    }

    //? Where the head is `t` ticks after a blow, as a share of its lift, and what it is doing.
    fn at(t: u64, bar: u64) -> (f32, Part) {
        let rise = bar - LIES - HANGS - SHUDDERS - FALLS;
        if t < LIES {
            return (0.0, Part::Down);
        }
        let t = t - LIES;
        if t < rise {
            let pulls = t as f32 / rise as f32 * PULLS;
            let part = pulls.fract();
            //* Each pull starts quick and ends on its tooth.
            return (
                (pulls.floor() + 1.0 - (1.0 - part).powi(2)) / PULLS,
                Part::Rising,
            );
        }
        let t = t - rise;
        if t < HANGS {
            return (1.0, Part::Up);
        }
        let t = t - HANGS;
        if t < SHUDDERS {
            return (1.0, Part::Shudder);
        }
        let f = (t - SHUDDERS) as f32 / FALLS as f32;
        (1.0 - f * f, Part::Falling)
    }

    //? One tick. True when it strikes.
    pub fn step(&mut self, beat: &Beat) -> bool {
        let bar = u64::from(beat.ticks_per_beat()) * 4;
        let t = (beat.tick() + self.turn * bar / 3) % bar;
        let was = self.part;
        let (up, part) = Self::at(t, bar);
        self.before = self.face;
        self.face = self.foot.y - self.lift * up;
        self.part = part;
        let struck = part == Part::Down && matches!(was, Part::Falling | Part::Shudder);
        self.since = if struck {
            0
        } else {
            self.since.saturating_add(1)
        };
        struck
    }

    pub fn head(&self) -> AABB {
        AABB::new(Vec2::new(self.foot.x, self.face - HEAD.y / 2.0), HEAD)
    }

    //? The block of iron she can stand on or bump into; nothing while it falls.
    pub fn solid(&self) -> Option<AABB> {
        (self.part != Part::Falling).then(|| self.head())
    }

    //? How far it has carried what stands on it this tick (up is negative).
    pub fn carries(&self, feet: Vec2) -> Option<f32> {
        let top = self.before - HEAD.y;
        let on = (feet.y - top).abs() < 3.0 && (feet.x - self.foot.x).abs() < HEAD.x / 2.0 + 3.0;
        (on && self.part == Part::Rising).then_some(self.face - self.before)
    }

    //? Whether it comes down on `body` this tick. Standing on top of it is not under it.
    pub fn crushes(&self, body: &AABB) -> bool {
        let coming = self.part == Part::Falling || self.since == 0;
        if !coming || body.center.y < self.before - 6.0 {
            return false;
        }
        let top = self.before - 8.0;
        let swept = AABB::new(
            Vec2::new(self.foot.x, (top + self.face) / 2.0),
            Vec2::new(HEAD.x - 6.0, (self.face - top).max(1.0)),
        );
        swept.check_collision(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hammer() -> Hammer {
        Hammer::new(Vec2::new(100.0, 400.0), 200.0, 0)
    }

    #[test]
    fn it_falls_on_the_first_beat_of_every_bar_at_any_tempo() {
        for bpm in [90, 100, 150] {
            let mut beat = Beat::new(bpm);
            let mut h = hammer();
            let mut blows = Vec::new();
            for _ in 0..800 {
                beat.advance();
                if h.step(&beat) {
                    blows.push(beat.tick());
                }
            }
            let bar = u64::from(beat.ticks_per_beat()) * 4;
            assert!(blows.len() >= 4);
            assert!(blows.iter().all(|t| t % bar == 0), "{bpm}: {blows:?}");
        }
    }

    #[test]
    fn it_crushes_what_is_under_it_and_spares_who_stands_on_it() {
        let mut beat = Beat::new(100);
        let mut h = hammer();
        let under = AABB::new(Vec2::new(110.0, 388.0), Vec2::new(8.0, 24.0));
        let beside = AABB::new(Vec2::new(130.0, 388.0), Vec2::new(8.0, 24.0));
        let mut crushed = 0;
        for _ in 0..288 {
            beat.advance();
            h.step(&beat);
            let above = h.head().min().y - 12.0;
            let on_top = AABB::new(Vec2::new(100.0, above), Vec2::new(8.0, 24.0));
            assert!(!h.crushes(&beside) && !h.crushes(&on_top));
            crushed += usize::from(h.crushes(&under));
            if h.part != Part::Falling && h.since > 0 {
                assert!(!h.crushes(&under), "crushed by a hammer {:?}", h.part);
            }
        }
        assert!(crushed >= 2);
    }

    //? She rides one from the floor to the top without sinking in or being left behind.
    #[test]
    fn it_carries_her_all_the_way_up() {
        let mut beat = Beat::new(100);
        let mut h = hammer();
        while !h.step(&beat) {
            beat.advance();
        }
        let mut feet = Vec2::new(104.0, h.head().min().y);
        for _ in 0..110 {
            beat.advance();
            h.step(&beat);
            if let Some(dy) = h.carries(feet) {
                feet.y += dy;
            }
            if h.part == Part::Falling {
                break;
            }
            assert!((feet.y - h.head().min().y).abs() < 0.6, "{:?}", h.part);
        }
        assert!(feet.y < 400.0 - HEAD.y - 60.0);
    }
}
