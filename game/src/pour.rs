/**--------------------------------------------------------------------------------
 *!  The pour (step 13): a ladle tips, its channel fills with metal, stands full, drains.
 *?  It keeps the floor's time, always the same: dry long enough to fight or run in, then
 *?  the ladle leans and dribbles, the stream comes down, and everything under the high
 *?  mark is under metal. The stream kills as surely as the pool. Steam is the other half:
 *?  a vent throws her upward and hurts nobody.
 *--------------------------------------------------------------------------------**/
use crate::beat::Beat;
use engine::{AABB, Vec2};

//? One round, in bars, and how it is shared out, in hundredths.
const BARS: u64 = 4;
const DRY: u64 = 38;
const TIPPING: u64 = 12;
const RISING: u64 = 16;
const FULL: u64 = 16;
//? How fast the stream's front falls, pixels a tick.
const FALL: f32 = 11.0;
pub const STREAM: f32 = 12.0;
//? How far out from the lip it is thrown.
pub const THROW: f32 = 9.0;
//? How fast the metal runs out along the channel from where it lands, and how long its nose is.
const RUN: f32 = 8.0;
pub const NOSE: f32 = 56.0;
//? The skin of it she may skim past, as on the standing pools.
const SKIN: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Dry,
    Tipping,
    Rising,
    Full,
    Draining,
}

#[derive(Debug, Clone, Copy)]
pub struct Pour {
    //* What fills: its top is the high mark, its bottom the channel's floor.
    pub area: AABB,
    //* The lip the metal leaves by.
    pub lip: Vec2,
    //* Which third of the round it starts on.
    turn: u64,
    pub part: Part,
    //? How far into the part, 0 to 1, and ticks since it began.
    pub through: f32,
    since: u64,
    //? Ticks the stream takes to run dry after the ladle rights itself.
    pub up: f32,
}

impl Pour {
    pub fn new(area: AABB, lip: Vec2, turn: u64) -> Self {
        Self {
            area,
            lip,
            turn,
            part: Part::Dry,
            through: 0.0,
            since: 0,
            up: 0.0,
        }
    }

    fn at(t: u64, round: u64) -> (Part, f32, u64) {
        let mut from = 0;
        for (part, share) in [
            (Part::Dry, DRY),
            (Part::Tipping, TIPPING),
            (Part::Rising, RISING),
            (Part::Full, FULL),
        ] {
            let long = round * share / 100;
            if t < from + long {
                return (part, (t - from) as f32 / long as f32, t - from);
            }
            from += long;
        }
        let long = round - from;
        (Part::Draining, (t - from) as f32 / long as f32, t - from)
    }

    //? One tick. True as the stream starts.
    pub fn step(&mut self, beat: &Beat) -> bool {
        let round = u64::from(beat.ticks_per_beat()) * 4 * BARS;
        let was = self.part;
        let t = (beat.tick() + round - self.turn * round / 3) % round;
        (self.part, self.through, self.since) = Self::at(t, round);
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        self.up = match self.part {
            Part::Dry | Part::Tipping => 0.0,
            Part::Rising => ease(self.through),
            Part::Full => 1.0,
            Part::Draining => 1.0 - ease(self.through),
        };
        self.part == Part::Rising && was == Part::Tipping
    }

    //? World y of the surface, when there is any metal in it.
    pub fn surface(&self) -> Option<f32> {
        (self.up > 0.01).then(|| self.area.max().y - self.area.size.y * self.up)
    }

    //? Whether it is this one's metal that comes in over a pool whose surface is at `at`. Other
    //? channels can lie right over it, storeys up.
    pub fn fills(&self, at: Vec2) -> bool {
        let (lo, hi) = (self.area.min(), self.area.max());
        lo.x < at.x && hi.x > at.x && lo.y < at.y && hi.y + 8.0 > at.y
    }

    //? How far over the ladle leans, 0 to 1.
    pub fn lean(&self) -> f32 {
        match self.part {
            Part::Dry => 0.0,
            Part::Tipping => self.through,
            Part::Rising => 1.0,
            Part::Full => (1.0 - self.through * 1.6).max(0.0),
            Part::Draining => 0.0,
        }
    }

    //? The falling stream: from the lip to the metal, or as far as it has got.
    pub fn stream(&self) -> Option<AABB> {
        let floor = self.surface().unwrap_or(self.area.max().y);
        let (top, bottom) = match self.part {
            Part::Rising => (self.lip.y, self.lip.y + FALL * self.since as f32),
            //* The last of it, let go of by the lip.
            Part::Full => (self.lip.y + FALL * self.since as f32, floor),
            _ => return None,
        };
        let bottom = bottom.min(floor);
        (bottom > top + 1.0).then(|| {
            AABB::from_top_left(
                Vec2::new(self.lands() - STREAM / 2.0, top),
                Vec2::new(STREAM, bottom - top),
            )
        })
    }

    //? World x where the stream comes down.
    pub fn lands(&self) -> f32 {
        self.lip.x + THROW
    }

    //? How far from there the metal has run. It comes as a wave, not everywhere at once.
    pub fn reach(&self) -> f32 {
        match self.part {
            Part::Rising => {
                let falls = ((self.area.max().y - self.lip.y) / FALL) as u64;
                RUN * self.since.saturating_sub(falls) as f32
            }
            _ => f32::INFINITY,
        }
    }

    //? The metal itself, what kills.
    pub fn body(&self) -> Option<AABB> {
        let top = self.surface()? + SKIN;
        let floor = self.area.max().y;
        //* The thin end of the wave is only seen.
        let run = self.reach() - NOSE * 0.6;
        let left = self.area.min().x.max(self.lands() - run);
        let right = self.area.max().x.min(self.lands() + run);
        (floor > top && right > left).then(|| {
            AABB::from_top_left(Vec2::new(left, top), Vec2::new(right - left, floor - top))
        })
    }

    pub fn burns(&self, body: &AABB) -> bool {
        [self.body(), self.stream()]
            .into_iter()
            .flatten()
            .any(|m| m.check_collision(body))
    }
}

//? Over a vent: how far to either side, and how high over the grate, the steam takes her.
const VENT_HALF: f32 = 13.0;
const VENT_REACH: f32 = 26.0;

//? Whether a vent at `foot` takes hold of feet at `feet`.
pub fn lifts(foot: Vec2, feet: Vec2) -> bool {
    (feet.x - foot.x).abs() < VENT_HALF && (-VENT_REACH..=3.0).contains(&(feet.y - foot.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROUND: u64 = 576;

    fn at(t: u64) -> Pour {
        let area = AABB::from_top_left(Vec2::new(0.0, 100.0), Vec2::new(400.0, 96.0));
        let mut p = Pour::new(area, Vec2::new(200.0, -40.0), 0);
        let mut beat = Beat::new(100);
        for _ in 0..t {
            beat.advance();
        }
        p.step(&beat);
        p
    }

    #[test]
    fn it_fills_stands_and_drains_without_a_jump() {
        let floor = AABB::new(Vec2::new(50.0, 180.0), Vec2::new(8.0, 24.0));
        let mut last = 0.0f32;
        let mut burnt = 0;
        for t in 0..ROUND * 2 {
            let p = at(t);
            assert!((p.up - last).abs() < 0.03, "at {t}: {} to {}", last, p.up);
            last = p.up;
            burnt += u64::from(p.burns(&floor));
        }
        //* The low way is open for a good part of it.
        assert!((ROUND * 7 / 10..ROUND).contains(&burnt), "{burnt}");
    }

    #[test]
    fn the_ladle_leans_before_anything_falls() {
        let first = (0..ROUND).find(|t| at(*t).stream().is_some()).unwrap();
        let leans = (0..ROUND).find(|t| at(*t).lean() > 0.0).unwrap();
        assert!(first >= leans + 60, "only {} ticks", first - leans);
        //* The stream gets down before the metal has risen to anyone's knees.
        let down = (0..ROUND)
            .find(|t| at(*t).stream().is_some_and(|s| s.max().y > 180.0))
            .unwrap();
        assert!(at(down).up < 0.2);
    }

    #[test]
    fn it_runs_out_from_where_it_lands() {
        let at_x = |x: f32| {
            let her = AABB::new(Vec2::new(x, 180.0), Vec2::new(8.0, 24.0));
            (0..ROUND).find(|t| at(*t).burns(&her)).unwrap()
        };
        assert!(at_x(209.0) + 10 < at_x(120.0));
        assert!(at_x(120.0) + 6 < at_x(30.0));
    }

    #[test]
    fn it_fills_its_own_pit_and_not_one_storeys_below() {
        let p = at(0);
        assert!(p.fills(Vec2::new(50.0, 192.0)) && p.fills(Vec2::new(50.0, 196.0)));
        assert!(!p.fills(Vec2::new(50.0, 1400.0)) && !p.fills(Vec2::new(50.0, 40.0)));
        assert!(!p.fills(Vec2::new(500.0, 192.0)));
    }

    #[test]
    fn above_the_high_mark_is_safe() {
        let island = AABB::new(Vec2::new(50.0, 88.0), Vec2::new(8.0, 24.0));
        assert!((0..ROUND).all(|t| !at(t).burns(&island)));
    }
}
