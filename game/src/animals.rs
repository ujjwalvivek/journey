/**--------------------------------------------------------------------------------
 *!  The small animals: pigeons, mice, moths, bats, a cat and rats (LEVELS.md).
 *?  They hurt nobody, block nothing and give nothing, and nothing can hurt them. They
 *?  answer to where she is and to what rings or falls, and go back to what they were at.
 *?  What flies finds its way through open air first, so it never goes through stone.
 *?  Everything here is in the level's own pixels, its top left at the origin. Pure logic:
 *?  art/animals.rs draws it.
 *--------------------------------------------------------------------------------**/
use crate::art::canvas::rand01;
use crate::ldtk::LdtkLevel;
use engine::Vec2;
use std::collections::VecDeque;

const CELL: f32 = 16.0;
const DT: f32 = 1.0 / crate::config::SIM_HZ as f32;

//? What an Animal in a level file can be. Perch and Hole are places: where pigeons can
//? land, and where what runs can hide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pigeons,
    Perch,
    Mouse,
    Rats,
    Hole,
    Moths,
    //? The pit's: only one, and it leaves when the fight starts.
    Moth,
    Bats,
    Cat,
}

impl Kind {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "Pigeons" => Self::Pigeons,
            "Perch" => Self::Perch,
            "Mouse" => Self::Mouse,
            "Rats" => Self::Rats,
            "Hole" => Self::Hole,
            "Moths" => Self::Moths,
            "Moth" => Self::Moth,
            "Bats" => Self::Bats,
            "Cat" => Self::Cat,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Wings,
    Leather,
    Squeak,
}

//? What they can notice this tick.
pub struct Around<'a> {
    pub her: Vec2,
    //? Where something rang or fell, and how far off it is felt.
    pub noises: &'a [(Vec2, f32)],
    pub fight: bool,
}

impl Around<'_> {
    fn noise(&self, at: Vec2) -> bool {
        self.noises.iter().any(|(n, r)| (*n - at).length() < *r)
    }

    fn near(&self, at: Vec2, x: f32, y: f32) -> bool {
        let d = (self.her - at).abs();
        d.x < x && d.y < y
    }
}

//? The open cells of a level.
struct Air {
    cols: i32,
    rows: i32,
    open: Vec<bool>,
}

impl Air {
    fn new(level: &LdtkLevel) -> Self {
        let (cols, rows) = (level.cols, level.rows);
        let cells = (0..rows).flat_map(|y| (0..cols).map(move |x| (x, y)));
        Self {
            cols: cols as i32,
            rows: rows as i32,
            open: cells
                .map(|(x, y)| level.material_at(x, y).is_none())
                .collect(),
        }
    }

    fn is_open(&self, (x, y): (i32, i32)) -> bool {
        (0..self.cols).contains(&x)
            && (0..self.rows).contains(&y)
            && self.open[(y * self.cols + x) as usize]
    }

    fn roomy(&self, (x, y): (i32, i32)) -> bool {
        (-1..=1).all(|dy| (-1..=1).all(|dx| self.is_open((x + dx, y + dy))))
    }

    fn cell(at: Vec2) -> (i32, i32) {
        ((at.x / CELL).floor() as i32, (at.y / CELL).floor() as i32)
    }

    fn middle((x, y): (i32, i32)) -> Vec2 {
        Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * CELL
    }

    //? Every cell that can be flown to, with the one before it and how many it is away.
    //? Clear of the stone, but for close to the start and `end`.
    fn spread(&self, from: (i32, i32), end: Option<(i32, i32)>) -> Vec<Option<((i32, i32), u32)>> {
        let mut seen = vec![None; self.open.len()];
        let close = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs().max((a.1 - b.1).abs()) <= 3;
        let mut next = VecDeque::from([from]);
        if !self.is_open(from) {
            return seen;
        }
        seen[(from.1 * self.cols + from.0) as usize] = Some((from, 0));
        while let Some(c) = next.pop_front() {
            let far = seen[(c.1 * self.cols + c.0) as usize].map_or(0, |s| s.1);
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let n = (c.0 + dx, c.1 + dy);
                //* Not cornerwise past the end of a wall.
                let free = self.is_open(n)
                    && self.is_open((c.0 + dx, c.1))
                    && self.is_open((c.0, c.1 + dy));
                let wide = self.roomy(n) || close(n, from) || end.is_some_and(|e| close(n, e));
                if !free || !wide || seen[(n.1 * self.cols + n.0) as usize].is_some() {
                    continue;
                }
                seen[(n.1 * self.cols + n.0) as usize] = Some((c, far + 1));
                next.push_back(n);
            }
        }
        seen
    }

    fn back(&self, seen: &[Option<((i32, i32), u32)>], to: (i32, i32)) -> Option<Vec<Vec2>> {
        let mut way = vec![Self::middle(to)];
        let mut at = to;
        loop {
            let (before, far) = seen[(at.1 * self.cols + at.0) as usize]?;
            if far == 0 {
                break;
            }
            at = before;
            way.push(Self::middle(at));
        }
        way.reverse();
        Some(way)
    }

    fn way(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        let (a, b) = (Self::cell(from), Self::cell(to));
        if !self.is_open(b) {
            return None;
        }
        let mut way = self.back(&self.spread(a, Some(b)), b)?;
        way.push(to);
        Some(way)
    }

    //? From a roost, down and away: well off to the side, and over her head wherever she
    //? may stand there.
    fn down(&self, from: Vec2) -> Option<Vec<Vec2>> {
        let start = Self::cell(from);
        let seen = self.spread(start, None);
        let cells = (0..self.rows).flat_map(|y| (0..self.cols).map(move |x| (x, y)));
        let far = |c: &(i32, i32)| seen[(c.1 * self.cols + c.0) as usize].map_or(0, |s| s.1);
        let there = |c: &(i32, i32)| {
            let high = (1..=6).all(|dy| self.is_open((c.0, c.1 + dy)));
            (20..=64).contains(&far(c)) && high && self.roomy(*c) && (c.0 - start.0).abs() >= 12
        };
        let best = cells
            .filter(there)
            .max_by_key(|c| (c.1 + far(c) as i32 / 2, c.0))?;
        self.back(&seen, best)
    }

    fn stands(&self, at: Vec2) -> bool {
        let (x, y) = Self::cell(at - Vec2::Y);
        self.is_open((x, y)) && !self.is_open((x, y + 1))
    }
}

//? Something in the air, on its way along open cells.
#[derive(Debug, Clone, Default)]
struct Flight {
    way: Vec<Vec2>,
    next: usize,
    speed: Vec2,
}

impl Flight {
    fn along(way: Vec<Vec2>, speed: Vec2) -> Self {
        Self {
            way,
            next: 0,
            speed,
        }
    }

    //? One tick of it; true once it is there.
    fn step(&mut self, at: &mut Vec2, pace: f32, air: &Air) -> bool {
        let Some(&end) = self.way.last() else {
            return true;
        };
        while self.next + 1 < self.way.len() && (self.way[self.next] - *at).length() < 22.0 {
            self.next += 1;
        }
        let to = self.way[self.next] - *at;
        let last = self.next + 1 == self.way.len();
        //* Slowing down to land.
        let pace = if last {
            pace * (to.length() / 34.0).clamp(0.3, 1.0)
        } else {
            pace
        };
        self.speed += (to.normalize_or_zero() * pace - self.speed) * 0.14;
        //* Along the stone rather than into it, where a corner is cut too fine.
        for way in [Vec2::new(self.speed.x, 0.0), Vec2::new(0.0, self.speed.y)] {
            let to = *at + way * DT;
            if air.is_open(Air::cell(to - Vec2::Y)) || !air.is_open(Air::cell(*at - Vec2::Y)) {
                *at = to;
            }
        }
        if last && to.length() < 3.0 {
            *at = end;
            return true;
        }
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Stand,
    Walk,
    Peck,
    Fly,
    Hang,
    Stretch,
    Sit,
    Wash,
    Run,
    Asleep,
    Eye,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Species {
    Pigeon,
    Mouse,
    Rat,
    Moth,
    Bat,
    Cat,
}

//? One of them, as it is to be drawn: its feet, or its middle in the air.
#[derive(Debug, Clone, Copy)]
pub struct Shown {
    pub species: Species,
    pub at: Vec2,
    pub right: bool,
    pub act: Act,
    //? Seconds it has been alive, each a little off the others.
    pub time: f32,
}

#[derive(Debug, Clone)]
struct Bird {
    at: Vec2,
    act: Act,
    right: bool,
    //* Ticks until it does something else, or until it is off.
    wait: u32,
    flight: Option<Flight>,
    off: bool,
    slot: f32,
    seed: i32,
}

impl Bird {
    fn new(at: Vec2, act: Act, slot: f32, seed: i32) -> Self {
        Self {
            at,
            act,
            right: rand01(seed, 1, 5) < 0.5,
            wait: 20 + (rand01(seed, 2, 5) * 90.0) as u32,
            flight: None,
            off: false,
            slot,
            seed,
        }
    }
}

struct Flock {
    birds: Vec<Bird>,
    perch: usize,
}

struct Roost {
    at: Vec2,
    bats: Vec<Bird>,
    way: Vec<Vec2>,
    //* Ticks since they left; None while they hang.
    out: Option<u32>,
}

//? A mouse, or a rat: out on the floor between its holes, or in one.
struct Rodent {
    species: Species,
    at: f32,
    floor: f32,
    //* Where it lives when nothing is the matter.
    home: f32,
    holes: Vec<f32>,
    act: Act,
    right: bool,
    to: f32,
    wait: u32,
    //* Gone to ground.
    hid: bool,
    fled: bool,
    seed: i32,
}

struct Lamp {
    foot: Vec2,
    moths: Vec<Moth>,
    leaves: bool,
}

struct Moth {
    at: Vec2,
    speed: Vec2,
    //* Ticks for which it does not care about the light.
    shaken: u32,
    seed: i32,
}

struct Cat {
    at: Vec2,
    eye: u32,
}

//? Where a pigeon can land: on stone, or on a beam of its own let into the wall beside it.
#[derive(Debug, Clone, Copy)]
pub struct Perch {
    pub at: Vec2,
    //? The wall its beam comes out of, if it has one.
    pub wall: Option<f32>,
}

//? How far up its post the flame of a moths' lamp is.
pub const FLAME: f32 = 35.0;
//? Half of a beam.
pub const BEAM: f32 = 30.0;

pub struct Animals {
    air: Air,
    flocks: Vec<Flock>,
    pub perches: Vec<Perch>,
    roosts: Vec<Roost>,
    rodents: Vec<Rodent>,
    pub holes: Vec<Vec2>,
    lamps: Vec<Lamp>,
    cats: Vec<Cat>,
    tick: u32,
}

impl Animals {
    pub fn new(level: &LdtkLevel, placed: &[(Vec2, Kind)]) -> Self {
        let air = Air::new(level);
        let of = |kind: Kind| placed.iter().filter(move |p| p.1 == kind).map(|p| p.0);
        let perches: Vec<Perch> = of(Kind::Perch)
            .chain(of(Kind::Pigeons))
            .map(|at| Perch {
                at,
                wall: (!air.stands(at)).then(|| {
                    let (x, y) = Air::cell(at);
                    let mut reach = (1..40).flat_map(|d| [x - d, x + d]);
                    let wall = reach.find(|x| !air.is_open((*x, y))).unwrap_or(x);
                    //* The near face of it.
                    (wall + i32::from(wall < x)) as f32 * CELL
                }),
            })
            .collect();
        let first = of(Kind::Perch).count();
        let flocks = of(Kind::Pigeons)
            .enumerate()
            .map(|(f, at)| {
                let n = 3 + (f * 2) % 3;
                let bird = |i: usize| {
                    let slot = (i as f32 - (n - 1) as f32 / 2.0) * 11.0;
                    Bird::new(
                        at + Vec2::new(slot, 0.0),
                        Act::Stand,
                        slot,
                        (f * 10 + i) as i32,
                    )
                };
                Flock {
                    birds: (0..n).map(bird).collect(),
                    perch: first + f,
                }
            })
            .collect();
        let roosts = of(Kind::Bats)
            .enumerate()
            .map(|(r, at)| Roost {
                at,
                bats: (0..5)
                    .map(|i| {
                        let slot = (i as f32 - 2.0) * 9.0;
                        let hung = at + Vec2::new(slot, 0.0);
                        Bird::new(hung, Act::Hang, slot, (100 + r * 10 + i) as i32)
                    })
                    .collect(),
                way: air.down(at + Vec2::Y).unwrap_or_default(),
                out: None,
            })
            .collect();
        let holes: Vec<Vec2> = of(Kind::Hole).collect();
        let runs = of(Kind::Mouse)
            .map(|at| (at, Species::Mouse, 1))
            .chain(of(Kind::Rats).map(|at| (at, Species::Rat, 3)));
        let mut rodents = Vec::new();
        for (at, species, many) in runs {
            let near = |h: &&Vec2| h.y == at.y && (h.x - at.x).abs() < 22.0 * CELL;
            let mine: Vec<f32> = holes.iter().filter(near).map(|h| h.x).collect();
            for i in 0..many {
                let x = at.x + (i as f32 - (many - 1) as f32 / 2.0) * 16.0;
                rodents.push(Rodent {
                    species,
                    at: x,
                    floor: at.y,
                    home: x,
                    holes: mine.clone(),
                    act: Act::Sit,
                    right: i % 2 == 0,
                    to: x,
                    wait: 40 + 50 * i,
                    hid: false,
                    fled: false,
                    seed: 200 + rodents.len() as i32,
                });
            }
        }
        let lamps = of(Kind::Moths)
            .map(|at| (at, 4))
            .chain(of(Kind::Moth).map(|at| (at, 1)))
            .enumerate()
            .map(|(l, (foot, many))| Lamp {
                foot,
                moths: (0..many)
                    .map(|i| Moth {
                        at: foot - Vec2::new(0.0, FLAME + 8.0),
                        speed: Vec2::ZERO,
                        shaken: 0,
                        seed: (300 + l * 10 + i) as i32,
                    })
                    .collect(),
                leaves: many == 1,
            })
            .collect();
        Self {
            flocks,
            perches,
            roosts,
            rodents,
            holes,
            lamps,
            cats: of(Kind::Cat).map(|at| Cat { at, eye: 0 }).collect(),
            air,
            tick: 0,
        }
    }

    pub fn lamps(&self) -> impl Iterator<Item = Vec2> {
        self.lamps.iter().map(|l| l.foot)
    }

    //? Whether it is rats that hide in this one: the nearest thing that runs says so.
    pub fn is_mould(&self, hole: Vec2) -> bool {
        let far = |r: &&Rodent| (Vec2::new(r.home, r.floor) - hole).length();
        let nearest = self.rodents.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.is_some_and(|r| r.species == Species::Rat)
    }

    pub fn step(&mut self, around: &Around, out: &mut Vec<(Sound, Vec2)>) {
        self.tick += 1;
        for f in 0..self.flocks.len() {
            self.step_flock(f, around, out);
        }
        for r in &mut self.roosts {
            r.step(&self.air, around, out);
        }
        for r in &mut self.rodents {
            r.step(self.tick, around, out);
        }
        for l in &mut self.lamps {
            l.step(self.tick, around);
        }
        for c in &mut self.cats {
            if around.near(c.at, 46.0, 40.0) && c.eye == 0 {
                c.eye = 1;
            } else if c.eye > 0 {
                //* Seen her. Not again until she has gone away and come back.
                c.eye = (c.eye + 1).min(100);
                if c.eye == 100 && !around.near(c.at, 90.0, 80.0) {
                    c.eye = 0;
                }
            }
        }
    }

    fn step_flock(&mut self, f: usize, around: &Around, out: &mut Vec<(Sound, Vec2)>) {
        let here = self.perches[self.flocks[f].perch].at;
        let settled = self.flocks[f]
            .birds
            .iter()
            .all(|b| b.flight.is_none() && !b.off);
        if settled && (around.near(here, 78.0, 52.0) || around.noise(here)) {
            let taken: Vec<usize> = self.flocks.iter().map(|f| f.perch).collect();
            let far = |i: &usize| (self.perches[*i].at - around.her).length();
            let mut free: Vec<usize> = (0..self.perches.len())
                .filter(|i| !taken.contains(i))
                .collect();
            //* Away from her first, and then the nearest.
            free.sort_by(|a, b| {
                let key = |i: &usize| (far(i) < 170.0, (self.perches[*i].at - here).length());
                let (a, b) = (key(a), key(b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            });
            let to = free.into_iter().find_map(|i| {
                let way = self
                    .air
                    .way(here - Vec2::Y * 6.0, self.perches[i].at - Vec2::Y * 20.0)?;
                Some((i, way))
            });
            if let Some((to, way)) = to {
                let end = self.perches[to].at;
                let flock = &mut self.flocks[f];
                flock.perch = to;
                out.push((Sound::Wings, here));
                for b in &mut flock.birds {
                    let mut mine = way.clone();
                    //* Each a little beside the others.
                    mine.push(end + Vec2::new(b.slot, 0.0));
                    let side = if b.at.x < around.her.x { -1.0 } else { 1.0 };
                    let up = Vec2::new(side * 50.0, -120.0 - 40.0 * rand01(b.seed, 3, 6));
                    b.flight = Some(Flight::along(mine, up));
                    b.wait = (rand01(b.seed, self.tick as i32, 7) * 14.0) as u32;
                    b.off = true;
                }
            }
        }
        let tick = self.tick;
        let flock = &mut self.flocks[f];
        let perch = self.perches[flock.perch].at;
        for b in &mut flock.birds {
            b.wait = b.wait.saturating_sub(1);
            if let Some(flight) = &mut b.flight {
                if b.wait > 0 {
                    continue;
                }
                b.act = Act::Fly;
                let pace = 150.0 + 40.0 * rand01(b.seed, 4, 6);
                let there = flight.step(&mut b.at, pace, &self.air);
                if flight.speed.x.abs() > 8.0 {
                    b.right = flight.speed.x > 0.0;
                }
                if there {
                    b.flight = None;
                    b.off = false;
                    b.act = Act::Stand;
                    b.wait = 50;
                }
                continue;
            }
            if b.act == Act::Walk {
                let to = b.at.x + if b.right { 0.22 } else { -0.22 };
                if (to - perch.x - b.slot).abs() < 7.0 && (to - perch.x).abs() < BEAM - 4.0 {
                    b.at.x = to;
                } else {
                    b.wait = 0;
                }
            }
            if b.wait == 0 {
                let r = rand01(b.seed, tick as i32, 8);
                (b.act, b.wait) = match b.act {
                    Act::Stand if r < 0.45 => (Act::Peck, 26),
                    Act::Stand if r < 0.8 => {
                        //* Back toward its own place.
                        b.right = b.at.x < perch.x + b.slot;
                        (Act::Walk, 20 + (r * 40.0) as u32)
                    }
                    _ => (Act::Stand, 30 + (r * 130.0) as u32),
                };
            }
        }
    }

    //? All of them that are out, to be drawn.
    pub fn shown(&self) -> Vec<Shown> {
        let mut all = Vec::new();
        let time = |seed: i32| self.tick as f32 * DT + rand01(seed, 9, 9) * 10.0;
        let birds = self.flocks.iter().flat_map(|f| &f.birds);
        let birds = birds.map(|b| (Species::Pigeon, b));
        let bats = self.roosts.iter().flat_map(|r| &r.bats);
        for (species, b) in birds.chain(bats.map(|b| (Species::Bat, b))) {
            all.push(Shown {
                species,
                at: b.at,
                right: b.right,
                act: b.act,
                time: time(b.seed),
            });
        }
        for r in self.rodents.iter().filter(|r| !r.hid) {
            all.push(Shown {
                species: r.species,
                at: Vec2::new(r.at, r.floor),
                right: r.right,
                act: r.act,
                time: time(r.seed),
            });
        }
        for m in self.lamps.iter().flat_map(|l| &l.moths) {
            all.push(Shown {
                species: Species::Moth,
                at: m.at,
                right: m.speed.x > 0.0,
                act: Act::Fly,
                time: time(m.seed),
            });
        }
        for c in &self.cats {
            let open = (8..75).contains(&c.eye);
            all.push(Shown {
                species: Species::Cat,
                at: c.at,
                right: false,
                act: if open { Act::Eye } else { Act::Asleep },
                time: time(400),
            });
        }
        all
    }
}

impl Roost {
    fn under(&self, her: Vec2) -> bool {
        (her.x - self.at.x).abs() < 40.0 && (0.0..330.0).contains(&(her.y - self.at.y))
    }

    fn step(&mut self, air: &Air, around: &Around, out: &mut Vec<(Sound, Vec2)>) {
        const STAY: u32 = 60 * 9;
        let stirred = self.under(around.her) || around.noise(self.at);
        match &mut self.out {
            None if stirred && !self.way.is_empty() => {
                self.out = Some(0);
                out.push((Sound::Leather, self.at));
                for (i, b) in self.bats.iter_mut().enumerate() {
                    b.flight = Some(Flight::along(self.way.clone(), Vec2::new(0.0, 130.0)));
                    b.wait = 5 * i as u32;
                    b.off = true;
                }
            }
            Some(t) => {
                *t += 1;
                let back = *t > STAY && !stirred && self.bats.iter().all(|b| b.flight.is_none());
                if back && self.bats.iter().all(|b| b.off) {
                    for (i, b) in self.bats.iter_mut().enumerate() {
                        let mut way: Vec<Vec2> = self.way.iter().rev().copied().collect();
                        way.push(self.at + Vec2::new(b.slot, 0.0));
                        b.flight = Some(Flight::along(way, Vec2::ZERO));
                        b.wait = 9 * i as u32;
                        b.off = false;
                    }
                } else if back {
                    self.out = None;
                }
            }
            None => {}
        }
        let end = self.way.last().copied().unwrap_or(self.at);
        for b in &mut self.bats {
            b.wait = b.wait.saturating_sub(1);
            if let Some(flight) = &mut b.flight {
                if b.wait > 0 {
                    continue;
                }
                b.act = Act::Fly;
                let there = flight.step(&mut b.at, 190.0 + 50.0 * rand01(b.seed, 4, 6), air);
                b.right = flight.speed.x > 0.0;
                if there {
                    b.flight = None;
                    if !b.off {
                        b.act = Act::Hang;
                        b.wait = 200;
                    }
                }
            } else if b.off {
                //* Round and round in the dark down there until it is quiet.
                b.act = Act::Fly;
                let t = self.out.unwrap_or(0) as f32 * DT * (1.6 + rand01(b.seed, 5, 6));
                let a = t + b.slot;
                let to = end + Vec2::new(a.cos() * 13.0, (a * 1.7).sin() * 9.0);
                b.right = to.x > b.at.x;
                b.at += (to - b.at) * 0.08;
            } else if b.wait == 0 {
                //* One of them now and then stretches a wing.
                b.act = if b.act == Act::Hang {
                    Act::Stretch
                } else {
                    Act::Hang
                };
                b.wait = if b.act == Act::Stretch {
                    34
                } else {
                    200 + (rand01(b.seed, b.at.x as i32, 7) * 500.0) as u32
                };
            }
        }
    }
}

impl Rodent {
    fn step(&mut self, tick: u32, around: &Around, out: &mut Vec<(Sound, Vec2)>) {
        let here = Vec2::new(self.at, self.floor);
        let rat = self.species == Species::Rat;
        let (sight, back) = if rat { (118.0, 210.0) } else { (84.0, 170.0) };
        let rang = around.noise(here);
        let scared = rang || around.near(here, sight, 44.0);
        if self.hid {
            let safe = !around.near(here, back, 60.0) && !rang && !around.fight;
            self.wait = if safe {
                self.wait.saturating_sub(1)
            } else {
                240
            };
            if self.wait == 0 {
                self.hid = false;
                self.fled = false;
                self.act = Act::Sit;
                self.wait = 70;
            }
            return;
        }
        if scared && !self.fled {
            self.fled = true;
            //* A hole on the far side of it from her, if there is one.
            let away = (self.at - around.her.x).signum();
            let cost = |h: f32| {
                let past = (h - self.at) * away < -6.0;
                (h - self.at).abs() + if past { 1000.0 } else { 0.0 }
            };
            let hole = self
                .holes
                .iter()
                .copied()
                .min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
            self.to = hole.unwrap_or(self.at);
            //* A mouse stops dead at a sound before it runs.
            let still = if rang && !rat { 22 } else { 0 };
            self.wait = still + (rand01(self.seed, tick as i32, 11) * 8.0) as u32;
            self.act = Act::Sit;
            if rat {
                out.push((Sound::Squeak, here));
            }
        }
        self.wait = self.wait.saturating_sub(1);
        if self.act == Act::Run {
            let d = self.to - self.at;
            let pace = match (self.fled, rat) {
                (true, true) => 150.0,
                (true, false) => 130.0,
                _ => 46.0,
            };
            self.at += d.clamp(-pace * DT, pace * DT);
            self.right = d > 0.0;
            if d.abs() < 1.0 {
                self.act = Act::Sit;
                self.wait = 40 + (rand01(self.seed, tick as i32, 12) * 120.0) as u32;
                //* Home: in, whether it was chased or only passing.
                if self.holes.iter().any(|h| (h - self.at).abs() < 2.0) {
                    self.hid = true;
                    self.wait = if self.fled { 240 } else { 150 };
                }
            }
        } else if self.wait == 0 {
            if !self.fled {
                let r = rand01(self.seed, tick as i32, 13);
                if r < 0.4 {
                    self.act = if self.act == Act::Wash {
                        Act::Sit
                    } else {
                        Act::Wash
                    };
                    self.wait = 70;
                    return;
                }
                //* About the place, and now and then in at one mould and out again.
                self.to = if rat && r > 0.9 {
                    self.holes[(r * 97.0) as usize % self.holes.len()]
                } else {
                    self.home + 84.0 * (rand01(self.seed, tick as i32, 15) - 0.5)
                };
            }
            self.act = Act::Run;
        }
    }
}

impl Lamp {
    fn step(&mut self, tick: u32, around: &Around) {
        let flame = self.foot - Vec2::new(0.0, FLAME);
        let rang = around.noise(flame);
        for m in &mut self.moths {
            let r = |k: i32| rand01(m.seed, k, 21);
            let t = tick as f32 * DT;
            if rang && m.shaken == 0 {
                m.shaken = 90 + (r(1) * 60.0) as u32;
                m.speed += Vec2::new((r(2) - 0.5) * 200.0, -70.0 * r(3));
            }
            if self.leaves && around.fight {
                m.shaken = 2;
                m.speed += Vec2::new(5.0, -8.0);
            }
            m.shaken = m.shaken.saturating_sub(1);
            //* Round the light on a path that never quite closes, knocking against it.
            let a = t * (2.3 + 1.6 * r(4)) * if r(5) < 0.5 { -1.0 } else { 1.0 } + r(6) * 6.0;
            let wide = 7.0 + 9.0 * (0.5 + 0.5 * (t * 0.9 + r(7) * 6.0).sin());
            let to = flame + Vec2::new(a.cos() * wide, (a * 1.31).sin() * wide * 0.8 - 2.0);
            let pull = if m.shaken > 0 { 0.6 } else { 26.0 };
            m.speed += (to - m.at) * pull * DT;
            let flutter = Vec2::new((t * 23.0 + r(8) * 9.0).sin(), (t * 19.0 + r(9) * 9.0).cos());
            m.speed += flutter * 5.0;
            m.speed *= 0.94;
            m.at += m.speed * DT;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{FLOORS, Level};

    fn floor(n: usize) -> (LdtkLevel, Vec<(Vec2, Kind)>, Animals) {
        let level = Level::read_floor(n).expect("the floor reads");
        let placed: Vec<(Vec2, Kind)> = level
            .entities
            .iter()
            .filter(|e| e.identifier == "Animal")
            .map(|e| {
                let kind = LdtkLevel::field(e, "kind").expect("a kind");
                let kind = Kind::from_name(&kind).expect("a kind that is known");
                (Vec2::new(e.px[0], e.px[1]), kind)
            })
            .collect();
        let animals = Animals::new(&level, &placed);
        (level, placed, animals)
    }

    const FAR: Vec2 = Vec2::new(-9000.0, -9000.0);

    #[test]
    fn each_floor_has_some_and_none_where_a_worker_stands() {
        for n in 0..FLOORS.len() {
            let (level, placed, _) = floor(n);
            assert!(!placed.is_empty(), "floor {}", n + 1);
            for e in level.entities.iter().filter(|e| e.identifier == "Enemy") {
                for (at, kind) in &placed {
                    let d = (Vec2::new(e.px[0], e.px[1]) - *at).abs();
                    //* The Listener's rats are at home there.
                    let home = n == 4 && *kind == Kind::Rats && at.y == 126.0 * CELL;
                    assert!(
                        home || d.x > 7.0 * CELL || d.y > 3.0 * CELL,
                        "{kind:?} {at} floor {}",
                        n + 1
                    );
                }
            }
        }
    }

    #[test]
    fn rodents_in_the_workshop_have_holes() {
        use crate::bot::play::STRETCHES;
        use crate::workshop::{cut, playground};
        let cuts = STRETCHES.iter().enumerate().map(|(n, scene)| {
            let floor = crate::level::Level::read_floor(n).expect("the floor reads");
            (scene.name, cut(scene, floor))
        });
        let playground = ("playground", playground().expect("the playground reads"));
        for (name, level) in std::iter::once(playground).chain(cuts) {
            let placed: Vec<(Vec2, Kind)> = level
                .entities
                .iter()
                .filter(|e| e.identifier == "Animal")
                .map(|e| {
                    let kind = LdtkLevel::field(e, "kind").expect("a kind");
                    (
                        Vec2::new(e.px[0], e.px[1]),
                        Kind::from_name(&kind).expect("a known kind"),
                    )
                })
                .collect();
            let animals = Animals::new(&level, &placed);
            assert!(
                animals.rodents.iter().all(|r| !r.holes.is_empty()),
                "{name}"
            );
        }
    }

    #[test]
    fn what_stands_has_floor_under_it_and_what_runs_has_floor_all_the_way() {
        for n in 0..FLOORS.len() {
            let (_, placed, animals) = floor(n);
            for (at, kind) in placed {
                let up = matches!(kind, Kind::Perch | Kind::Pigeons | Kind::Bats);
                assert!(
                    up || animals.air.stands(at),
                    "{kind:?} {at} floor {}",
                    n + 1
                );
                assert!(kind != Kind::Pigeons || animals.air.stands(at));
            }
            for r in &animals.rodents {
                assert!(!r.holes.is_empty());
                for h in &r.holes {
                    let (from, to) = (r.at.min(*h), r.at.max(*h));
                    for x in (from as i32..to as i32).step_by(8) {
                        assert!(animals.air.stands(Vec2::new(x as f32, r.floor)), "{x}");
                    }
                }
            }
        }
    }

    #[test]
    fn chased_about_nothing_goes_through_stone_or_gets_stuck() {
        for n in 0..FLOORS.len() {
            let (level, _, mut a) = floor(n);
            let mut flown = 0;
            for t in 0..60 * 150 {
                //* She turns up next to one after another of them, and is far away between.
                let all = a.shown();
                let who = all.get(t / 240 % all.len().max(1));
                let her = who
                    .filter(|_| t % 240 < 30)
                    .map_or(FAR, |s| s.at + Vec2::Y * 20.0);
                let noises = [(her, if t % 480 == 5 { 200.0 } else { 0.0 })];
                let around = Around {
                    her,
                    noises: &noises,
                    fight: false,
                };
                a.step(&around, &mut Vec::new());
                for s in a.shown() {
                    let air = s.act == Act::Fly && s.species != Species::Moth;
                    flown += usize::from(air);
                    let (x, y) = Air::cell(s.at - Vec2::Y);
                    assert!(
                        !air || a.air.is_open((x, y)),
                        "{s:?} in stone, floor {} {t}",
                        n + 1
                    );
                    assert!(s.at.x > 0.0 && s.at.x < (level.cols * 16) as f32, "{s:?}");
                }
            }
            assert_eq!(flown > 0, matches!(n, 0 | 2), "floor {}", n + 1);
            for _ in 0..60 * 40 {
                let around = Around {
                    her: FAR,
                    noises: &[],
                    fight: false,
                };
                a.step(&around, &mut Vec::new());
            }
            assert!(
                a.flocks
                    .iter()
                    .flat_map(|f| &f.birds)
                    .all(|b| b.flight.is_none())
            );
            assert!(
                a.roosts.iter().all(|r| r.out.is_none()),
                "bats not home, floor {}",
                n + 1
            );
        }
    }

    #[test]
    fn rats_run_from_her_into_a_mould_and_stay_out_for_the_listener() {
        let (_, _, mut a) = floor(4);
        let quiet = Around {
            her: FAR,
            noises: &[],
            fight: false,
        };
        (0..30).for_each(|_| a.step(&quiet, &mut Vec::new()));
        assert!(a.rodents.iter().all(|r| !r.hid));
        let her = Vec2::new(a.rodents[0].at - 60.0, a.rodents[0].floor - 12.0);
        let mut heard = Vec::new();
        let near = Around {
            her,
            noises: &[],
            fight: false,
        };
        (0..240).for_each(|_| a.step(&near, &mut heard));
        assert!(a.rodents[..3].iter().all(|r| r.hid));
        assert!(heard.iter().any(|h| h.0 == Sound::Squeak));
    }

    #[test]
    fn the_cat_only_opens_an_eye() {
        let (_, _, mut a) = floor(3);
        let at = a.cats[0].at;
        let mut eyes = 0;
        for _ in 0..300 {
            let noises = [(at, 500.0)];
            a.step(
                &Around {
                    her: at,
                    noises: &noises,
                    fight: true,
                },
                &mut Vec::new(),
            );
            eyes += usize::from(a.shown().iter().any(|s| s.act == Act::Eye));
            assert!(a.cats[0].at == at);
        }
        assert!((30..120).contains(&eyes), "{eyes}");
    }

    #[test]
    fn the_pits_moth_leaves_when_the_fight_starts() {
        let (_, _, mut a) = floor(5);
        let flame = a.lamps[0].foot - Vec2::new(0.0, FLAME);
        let step = |a: &mut Animals, fight| {
            let around = Around {
                her: FAR,
                noises: &[],
                fight,
            };
            (0..300).for_each(|_| a.step(&around, &mut Vec::new()));
            (a.lamps[0].moths[0].at - flame).length()
        };
        assert!(step(&mut a, false) < 40.0);
        assert!(step(&mut a, true) > 200.0);
    }
}
