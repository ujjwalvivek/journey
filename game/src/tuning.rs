/**--------------------------------------------------------------------------------
 *!  What her moves cost and what she has to spend (step 19, PROGRESSION.md).
 *?  The four moves the floors need cost three points each, but each have a point of their own,
 *?  lying right before it is needed; once she has picked it up that move costs one. So
 *?  nothing is locked: at first the move she needs next is the only one she can afford.
 *?  The other points come from the Wardens, beaten either way. No floor can be left
 *?  without beating its Warden and passing what lies on it, so the points she has are
 *?  counted from where she is, and only what she has tuned is saved.
 *--------------------------------------------------------------------------------**/
use crate::level::{FLOORS, Level};
use crate::player::{Abilities, Move};
use std::sync::LazyLock;

pub const PRICE: u8 = 3;
pub const OWN_PRICE: u8 = 1;

//? The three she needs nowhere. Together they take every point the Wardens give.
fn bought(m: Move) -> Option<u8> {
    match m {
        Move::Through | Move::Note => Some(2),
        Move::Sling => Some(1),
        _ => None,
    }
}

//? The moves that lie on each floor, read off the maps once.
static LYING: LazyLock<Vec<Vec<Move>>> = LazyLock::new(|| {
    (0..FLOORS.len())
        .map(|f| {
            let source = Level::read_floor(f);
            let entities = source.iter().flat_map(|s| &s.entities);
            entities
                .filter(|e| e.identifier == "Unlock")
                .filter_map(|e| crate::ldtk::LdtkLevel::field(e, "move"))
                .filter_map(|m| Move::from_name(&m))
                .collect()
        })
        .collect()
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Purse {
    //? Every point of this descent, spent or not.
    pub points: u8,
    //? The moves whose own point she has picked up.
    pub found: Abilities,
}

impl Purse {
    //? On a floor, with these moves picked up there and its Warden beaten or not.
    pub fn new(floor: usize, taken: impl IntoIterator<Item = Move>, beaten: bool) -> Self {
        let mut found = Self::above(floor);
        taken.into_iter().for_each(|m| found.grant(m));
        //* There is nothing after the founder to spend his on.
        let last = FLOORS.len() - 1;
        let wardens = floor.min(last) + usize::from(beaten && floor < last);
        Self {
            points: found.list().count() as u8 + wardens as u8,
            found,
        }
    }

    //? The moves that lie on the floors above this one.
    pub fn above(floor: usize) -> Abilities {
        let mut found = Abilities::NONE;
        let lying = LYING.iter().take(floor).flatten();
        lying.for_each(|m| found.grant(*m));
        found
    }

    pub fn price(&self, m: Move) -> u8 {
        if let Some(price) = bought(m) {
            return price;
        }
        if self.found.has(m) { OWN_PRICE } else { PRICE }
    }

    //? What is left to spend with these tuned.
    pub fn free(&self, tuned: Abilities) -> u8 {
        let spent: u8 = tuned.list().map(|m| self.price(m)).sum();
        self.points.saturating_sub(spent)
    }

    pub fn can_tune(&self, tuned: Abilities, m: Move) -> bool {
        let stands = m.needs().is_none_or(|n| tuned.has(n));
        stands && !tuned.has(m) && self.free(tuned) >= self.price(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn affordable(p: Purse, tuned: Abilities) -> Vec<Move> {
        Move::ALL
            .into_iter()
            .filter(|m| p.can_tune(tuned, *m))
            .collect()
    }

    fn with(moves: &[Move]) -> Abilities {
        let mut a = Abilities::NONE;
        moves.iter().for_each(|m| a.grant(*m));
        a
    }

    #[test]
    fn the_first_purchase_is_certain_and_the_next_move_is_always_in_reach() {
        let hook = with(&[Move::Hook]);
        assert!(affordable(Purse::new(0, [], false), Abilities::NONE).is_empty());
        let first = Purse::new(0, [Move::Hook], false);
        assert_eq!(affordable(first, Abilities::NONE), [Move::Hook]);
        //* The Warden's point is enough for the sling and nothing else.
        assert_eq!(affordable(Purse::new(1, [], false), hook), [Move::Sling]);
        let second = Purse::new(1, [Move::Dash], false);
        assert_eq!(
            affordable(second, hook),
            [Move::Dash, Move::Sling, Move::Note]
        );
        let slung = with(&[Move::Hook, Move::Sling]);
        assert_eq!(affordable(second, slung), [Move::Dash]);
    }

    #[test]
    fn from_the_third_floor_on_she_can_choose() {
        let two = with(&[Move::Hook, Move::Dash]);
        let p = Purse::new(2, [Move::Swing], false);
        assert_eq!(p.free(two), 3);
        assert_eq!(
            affordable(p, two),
            [
                Move::DownStrike,
                Move::Swing,
                Move::Through,
                Move::Sling,
                Move::Note
            ]
        );
    }

    #[test]
    fn all_seven_take_every_point_there_is() {
        let p = Purse::new(FLOORS.len() - 1, [], false);
        assert_eq!(p.free(Abilities::NONE), 9);
        assert_eq!(p.free(Abilities::ALL), 0);
        let all: u8 = Move::ALL.into_iter().map(|m| p.price(m)).sum();
        assert_eq!(all, p.points);
    }

    #[test]
    fn whatever_she_has_tuned_the_move_lying_there_can_be_had_after_an_undo() {
        for (floor, lying) in LYING.iter().enumerate() {
            let p = Purse::new(floor, lying.iter().copied(), false);
            let needed = p.found.list().count() as u8;
            assert!(p.points >= needed * OWN_PRICE, "floor {}", floor + 1);
        }
    }

    #[test]
    fn a_move_bought_dear_gives_the_difference_back_when_its_point_is_found() {
        let all = with(&[Move::Hook, Move::Dash, Move::Swing, Move::DownStrike]);
        let before = Purse::new(3, [], false);
        let after = Purse::new(3, [Move::DownStrike], false);
        assert_eq!(before.free(all), 0);
        assert_eq!(after.free(all), before.points + 1 - 4);
    }

    #[test]
    fn the_founder_gives_nothing() {
        let a = Purse::new(5, [], false);
        assert_eq!(a, Purse::new(5, [], true));
        assert_eq!(a.points, 4 + 5);
    }
}

//? She can undo any move at a shrine and walk off without it, so every place on every floor
//? has to let her go with nothing but running, jumping and jumping off walls: to a shrine,
//? where she can tune again, or to a death, which takes her to one.
#[cfg(test)]
mod nowhere_to_be_stuck {
    use crate::config::*;
    use crate::ldtk::Material;
    use crate::level::{FLOORS, Level};
    use engine::Vec2;
    use std::collections::{HashMap, HashSet};

    const CELL: f32 = 16.0;
    const DT: f32 = 1.0 / 60.0;

    //? On the ground in a cell, or against a wall on this side of it.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    enum At {
        Ground(i32, i32),
        Wall(i32, i32, i32),
        Free,
    }

    struct Floor {
        level: Level,
    }

    impl Floor {
        fn material(&self, c: i32, r: i32) -> Option<Material> {
            let m = self.level.materials.as_ref().unwrap();
            if c < 0 || c >= m.cols as i32 {
                return Some(Material::Stone);
            }
            if r < 0 || r >= m.rows as i32 {
                return None;
            }
            m.material_at(c as usize, r as usize)
        }

        fn solid(&self, c: i32, r: i32) -> bool {
            matches!(
                self.material(c, r),
                Some(Material::Stone | Material::Brick | Material::Bronze)
            )
        }

        fn holds(&self, c: i32, r: i32) -> bool {
            self.material(c, r).is_some()
        }

        fn rows(&self) -> i32 {
            self.level.materials.as_ref().unwrap().rows as i32
        }

        //? Out of it: at a shrine, in the metal, through the hatch or down a pit.
        fn out(&self, p: Vec2) -> bool {
            let world = p + Vec2::new(0.0, self.level.top);
            let source = self.level.materials.as_ref().unwrap();
            let over_the_pit = source.entities.iter().find(|e| e.identifier == "SwingBell");
            //* Below the great bell's lip there is only the pit. The ladles' pits fill up.
            let pours = self.level.pours.iter().map(|p| &p.0);
            p.y > self.rows() as f32 * CELL
                || over_the_pit.is_some_and(|e| p.y > e.px[1] + crate::great_swing::TALL + 100.0)
                || self.level.molten.iter().chain(pours).any(|m| {
                    let d = (world - m.center).abs();
                    d.x < m.size.x / 2.0 && d.y < m.size.y / 2.0 + 12.0
                })
                || self.level.hatch.iter().any(|h| {
                    let d = (world - h.aabb.center).abs();
                    d.x < h.aabb.size.x / 2.0 && d.y < 24.0
                })
                || (self.level.bells.iter().zip(&self.level.bell_floors)).any(|(b, f)| {
                    (b.x - world.x).abs() < 16.0 && world.y < *f && f - world.y < 48.0
                })
        }

        fn fits(&self, p: Vec2) -> bool {
            let (w, h) = (PLAYER_WIDTH / 2.0, PLAYER_HEIGHT / 2.0);
            let (c0, c1) = (((p.x - w) / CELL) as i32, ((p.x + w - 0.1) / CELL) as i32);
            let (r0, r1) = (
                ((p.y - h) / CELL).floor() as i32,
                ((p.y + h - 0.1) / CELL).floor() as i32,
            );
            (c0..=c1).all(|c| (r0..=r1).all(|r| !self.solid(c, r)))
        }

        //? Through the air from `p` until something stops her. `held` ticks she cannot steer,
        //? then runs at `steer`, and the other way from tick `turn` on.
        fn fly(&self, mut p: Vec2, mut v: Vec2, held: u32, steer: f32, turn: u32) -> At {
            for t in 0..600 {
                if t >= held {
                    v.x = if t < turn { steer } else { -steer };
                }
                v.y = (v.y + GRAVITY * DT).min(MAX_FALL_SPEED);
                let side = Vec2::new(p.x + v.x * DT, p.y);
                if self.fits(side) {
                    p = side;
                } else if v.y > 0.0 {
                    let s = v.x.signum() as i32;
                    return At::Wall((p.x / CELL) as i32, (p.y / CELL).floor() as i32, s);
                }
                let feet = p.y + PLAYER_HEIGHT / 2.0;
                let down = Vec2::new(p.x, p.y + v.y * DT);
                if v.y > 0.0 {
                    let (was, now) = (
                        ((feet - 0.1) / CELL).floor() as i32,
                        ((feet + v.y * DT) / CELL).floor() as i32,
                    );
                    let c = (p.x / CELL) as i32;
                    if let Some(r) = (was + 1..=now).find(|r| self.holds(c, *r)) {
                        let stands = Vec2::new(p.x, r as f32 * CELL - PLAYER_HEIGHT / 2.0);
                        return if self.out(stands) {
                            At::Free
                        } else {
                            At::Ground(c, r - 1)
                        };
                    }
                    p = down;
                } else if self.fits(down) {
                    p = down;
                } else {
                    v.y = 0.0;
                }
                if self.out(p) {
                    return At::Free;
                }
            }
            At::Free
        }

        fn from(&self, at: At) -> Vec<At> {
            let mut to = Vec::new();
            match at {
                At::Free => {}
                At::Ground(c, r) => {
                    let stand = |c: i32| {
                        Vec2::new(
                            (c as f32 + 0.5) * CELL,
                            (r + 1) as f32 * CELL - PLAYER_HEIGHT / 2.0,
                        )
                    };
                    if self.out(stand(c)) {
                        to.push(At::Free);
                    }
                    for s in [-1, 1] {
                        if !self.fits(stand(c + s)) {
                            continue;
                        }
                        to.push(if self.holds(c + s, r + 1) {
                            At::Ground(c + s, r)
                        } else {
                            self.fly(stand(c + s), Vec2::ZERO, 0, 0.0, 600)
                        });
                    }
                    for up in [0.55, 0.8, 1.0] {
                        let v = Vec2::new(0.0, -JUMP_POWER * up);
                        for steer in [0.0, 0.5, 1.0, -0.5, -1.0] {
                            for turn in [600, 10, 18, 26] {
                                let run = steer * MOVEMENT_SPEED;
                                to.push(self.fly(stand(c), v, 0, run, turn));
                            }
                        }
                    }
                }
                At::Wall(c, r, s) => {
                    let x = (c as f32 + 0.5) * CELL + s as f32 * (CELL - PLAYER_WIDTH) / 2.0;
                    let p = Vec2::new(x - s as f32, (r as f32 + 0.5) * CELL);
                    if !self.fits(p) {
                        return to;
                    }
                    to.push(self.fly(p, Vec2::ZERO, 0, 0.0, 600));
                    let v = Vec2::new(-s as f32 * WALL_JUMP_POWER_X, -WALL_JUMP_POWER_Y);
                    for steer in [0.0, MOVEMENT_SPEED, -MOVEMENT_SPEED] {
                        let held = WALL_JUMP_LOCK_TICKS as u32;
                        to.push(self.fly(p, v, held, steer, 600));
                    }
                }
            }
            to
        }
    }

    #[test]
    fn with_no_moves_at_all_there_is_always_a_way_to_a_shrine_or_a_death() {
        let mut stuck = Vec::new();
        for n in 0..FLOORS.len() {
            let f = Floor {
                level: Level::load(640.0, 360.0, n),
            };
            let cols = f.level.materials.as_ref().unwrap().cols as i32;
            let cells = (1..f.rows() - 1).flat_map(|r| (1..cols - 1).map(move |c| (c, r)));
            let ground: Vec<At> = cells
                .filter(|&(c, r)| f.holds(c, r + 1) && !f.solid(c, r) && !f.solid(c, r - 1))
                .map(|(c, r)| At::Ground(c, r))
                .collect();
            let mut back: HashMap<At, Vec<At>> = HashMap::new();
            let mut seen: HashSet<At> = ground.iter().copied().collect();
            let mut todo = ground.clone();
            while let Some(at) = todo.pop() {
                for to in f.from(at) {
                    back.entry(to).or_default().push(at);
                    if seen.insert(to) {
                        todo.push(to);
                    }
                }
            }
            let mut gets_out = HashSet::from([At::Free]);
            let mut todo = vec![At::Free];
            while let Some(at) = todo.pop() {
                for from in back.get(&at).into_iter().flatten() {
                    if gets_out.insert(*from) {
                        todo.push(*from);
                    }
                }
            }
            for at in ground.iter().filter(|at| !gets_out.contains(at)) {
                stuck.push((n + 1, *at));
            }
        }
        assert!(stuck.is_empty(), "{} places: {stuck:?}", stuck.len());
    }
}
