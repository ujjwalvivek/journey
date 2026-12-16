/**--------------------------------------------------------------------------------
 *!  Who she has met on the way down, and how it ended (LORE.md, the ending).
 *?  A worker whose blow she answered and who was left alive is spared: they felt the
 *?  note. One she killed is killed. One she only ran past is neither. Workers come back
 *?  when she dies or rings a shrine, so the last meeting is the one that counts.
 *?  A Warden is in here once it is beaten, and does not come back.
 *--------------------------------------------------------------------------------**/
use crate::enemy::{Enemy, EnemyType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meeting {
    pub floor: usize,
    //* Its place in the floor's list of enemies.
    pub worker: usize,
    pub spared: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Met(Vec<Meeting>, Vec<usize>);

impl Met {
    //? Floors whose last fight has had its entrance (entrance.rs).
    pub fn has_entered(&self, floor: usize) -> bool {
        self.1.contains(&floor)
    }

    pub fn enter(&mut self, floor: usize) {
        if !self.has_entered(floor) {
            self.1.push(floor);
        }
    }

    pub fn entered(&self) -> &[usize] {
        &self.1
    }

    pub fn get(&self, floor: usize, worker: usize) -> Option<bool> {
        self.0
            .iter()
            .find(|m| m.floor == floor && m.worker == worker)
            .map(|m| m.spared)
    }

    //? Returns whether this changed anything.
    pub fn set(&mut self, floor: usize, worker: usize, spared: bool) -> bool {
        match self
            .0
            .iter_mut()
            .find(|m| m.floor == floor && m.worker == worker)
        {
            Some(m) if m.spared == spared => return false,
            Some(m) => m.spared = spared,
            None => self.0.push(Meeting {
                floor,
                worker,
                spared,
            }),
        }
        true
    }

    //? Take note of how things stand on a floor. Returns whether anything changed.
    pub fn look(&mut self, floor: usize, enemies: &[Enemy]) -> bool {
        let mut changed = false;
        for (i, e) in enemies.iter().enumerate() {
            let outcome = if !e.is_alive() {
                Some(false)
            } else if e.is_kneeling() || e.answered && e.enemy_type != EnemyType::Warden {
                Some(true)
            } else {
                None
            };
            if let Some(spared) = outcome {
                changed |= self.set(floor, i, spared);
            }
        }
        changed
    }

    //? `floor:worker` pairs of those spared, or of those killed, for the save.
    pub fn to_text(&self, spared: bool) -> String {
        self.0
            .iter()
            .filter(|m| m.spared == spared)
            .map(|m| format!("{}:{}", m.floor, m.worker))
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn read(&mut self, text: &str, spared: bool) {
        for pair in text.split(',') {
            if let Some((f, w)) = pair.trim().split_once(':')
                && let (Ok(f), Ok(w)) = (f.parse(), w.parse())
            {
                self.set(f, w, spared);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::Vec2;

    #[test]
    fn the_last_meeting_counts() {
        let fresh = || Enemy::new(Vec2::ZERO, EnemyType::Ringer);
        let mut met = Met::default();
        let mut e = [fresh(), fresh()];
        assert!(!met.look(0, &e));
        e[0].on_parried();
        assert!(met.look(0, &e));
        assert_eq!(met.get(0, 0), Some(true));
        assert_eq!(met.get(0, 1), None);
        e[0].kill();
        met.look(0, &e);
        assert_eq!(met.get(0, 0), Some(false));
        //? Back in its place: still counted as killed, until she answers it and lets it be.
        e[0] = fresh();
        assert!(!met.look(0, &e));
        assert_eq!(met.get(0, 0), Some(false));
        e[0].on_parried();
        met.look(0, &e);
        assert_eq!(met.get(0, 0), Some(true));
    }

    #[test]
    fn a_warden_counts_once_it_is_beaten() {
        let mut met = Met::default();
        let mut w = [Enemy::new(Vec2::ZERO, EnemyType::Warden)];
        w[0].on_parried();
        assert!(!met.look(1, &w));
        w[0].kneel();
        met.look(1, &w);
        assert_eq!(met.get(1, 0), Some(true));
        w[0].kill();
        met.look(1, &w);
        assert_eq!(met.get(1, 0), Some(false));
    }
}
