/**--------------------------------------------------------------------------------
 *!  The title's tune: the bell tower's melody (score.rs), slowed until there is a second
 *?  to every beat, under the clapper in the title's A. The tune keeps the time and the
 *?  clapper follows it: both are read off the one clock here, so they cannot drift apart.
 *?  The clapper is at one end of its swing on every second, and that is where the notes
 *?  are. On every eighth it goes the whole way and the bell is struck.
 *?  Low strings hold each note into the next; under them one low rod to every swing.
 *?  The clock starts with the splash screens, six swings before the first blow.
 *?  Pure logic, like the score: it returns notes and angles.
 *--------------------------------------------------------------------------------**/
use crate::config::SIM_HZ;
use crate::score::{Note, Voice};

//? Swings from one blow to the next, and those before the first.
pub const ROUND: u64 = 8;
pub const LEAD: u64 = 6;
const SWING: u64 = SIM_HZ as u64;
//? The tune, and the rest after it with only the bell.
const TUNE: u64 = 64;
const REST: u64 = 8;

//? The tower's two phrases as they fall at this speed: the swing, and the note. An octave
//? lower than she hears them there.
const MELODY: [(u64, u8); 26] = [
    (0, 52),
    (3, 53),
    (4, 52),
    (8, 48),
    (11, 50),
    (12, 48),
    (14, 45),
    (16, 50),
    (19, 52),
    (20, 53),
    (22, 50),
    (24, 52),
    (26, 47),
    (32, 57),
    (35, 55),
    (36, 52),
    (40, 53),
    (43, 52),
    (44, 48),
    (48, 50),
    (50, 52),
    (51, 53),
    (52, 52),
    (54, 50),
    (55, 47),
    (56, 45),
];

//? What lies under each round of eight: the root, its fifth, and the octave over it.
const UNDER: [[u8; 3]; 8] = [
    [45, 52, 57], //* A minor
    [41, 48, 53], //* F
    [38, 45, 50], //* D minor
    [40, 47, 52], //* E minor
    [45, 52, 57], //* A minor
    [41, 48, 53], //* F
    [38, 45, 50], //* D minor
    [45, 52, 57], //* A minor
];

//? Every sound it asks for; the floors use none of them.
pub fn voices() -> Vec<Voice> {
    let mut notes = Vec::new();
    let mut o = Overture::default();
    (0..SWING * (LEAD + TUNE + REST)).for_each(|_| o.tick(&mut notes));
    notes.into_iter().map(|n| n.voice).collect()
}

//? What swing `n` after the first blow brings.
fn swing_notes(n: u64, out: &mut Vec<Note>) {
    let mut add = |voice, gain, pan| out.push(Note { voice, gain, pan });
    if n.is_multiple_of(ROUND) {
        add(Voice::Knell(45), 0.5, 0.0);
    }
    let at = n % (TUNE + REST);
    let place = (at % ROUND) as usize;
    let chord = UNDER.get((at / ROUND) as usize).unwrap_or(&UNDER[0]);
    //* The rods go side to side with the clapper.
    let low = chord[[0, 1, 2, 1, 0, 1, 2, 1][place]];
    let pan = if at.is_multiple_of(2) { -0.35 } else { 0.35 };
    add(Voice::Rod(low), if place == 0 { 0.34 } else { 0.22 }, pan);
    if let Some(i) = MELODY.iter().position(|(s, _)| *s == at) {
        let next = MELODY.get(i + 1).map_or(TUNE - 2, |m| m.0);
        let held = Voice::Held(MELODY[i].1, (next - at) as u8);
        add(held, 0.46, 0.1);
    }
}

//? The clock and what has been heard of it.
#[derive(Debug, Clone, Default)]
pub struct Overture {
    tick: u64,
}

impl Overture {
    //? From the first blow, with no splash before it.
    pub fn struck() -> Self {
        Self { tick: LEAD * SWING }
    }

    //? One tick of the clock, and the notes that fall on it.
    pub fn tick(&mut self, out: &mut Vec<Note>) {
        if self.tick.is_multiple_of(SWING) {
            let swing = self.tick / SWING;
            match swing.checked_sub(LEAD) {
                Some(n) => swing_notes(n, out),
                //* One low note as each splash comes up, the second a fifth over the first.
                None if swing.is_multiple_of(LEAD / 2) => out.push(Note {
                    voice: Voice::Rod(if swing == 0 { 45 } else { 52 }),
                    gain: 0.5,
                    pan: 0.0,
                }),
                None => {}
            }
        }
        self.tick += 1;
    }

    //? Seconds since the first blow, below 0 before it. `part`: how far into the next tick.
    pub fn seconds(&self, part: f32) -> f32 {
        //* The tick last counted is the one being shown.
        let now = self.tick.saturating_sub(1) as f32 + part;
        now / SWING as f32 - LEAD as f32
    }
}

//? How far the clapper hangs out, `t` seconds after the first blow: at the end of its swing
//? on every whole second, and against the bell on every eighth.
pub fn clapper(t: f32) -> f32 {
    let into = t.rem_euclid(ROUND as f32);
    let last = (into - (ROUND as f32 - 1.0)).clamp(0.0, 1.0);
    let reach = 0.36 + 0.24 * (-0.9 * into).exp() + 0.24 * last * last * (3.0 - 2.0 * last);
    reach.min(0.60) * (t * std::f32::consts::PI).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notes_fall_where_the_clapper_turns() {
        let mut o = Overture::struck();
        let mut blows = 0;
        for _ in 0..SWING * (TUNE + REST) {
            let mut notes = Vec::new();
            o.tick(&mut notes);
            let t = o.seconds(0.0);
            if !notes.is_empty() {
                assert_eq!(t.fract(), 0.0);
                let (before, after) = (clapper(t - 0.02), clapper(t + 0.02));
                assert!(clapper(t).abs() >= before.abs().max(after.abs()) - 0.002);
            }
            if notes.iter().any(|n| matches!(n.voice, Voice::Knell(_))) {
                blows += 1;
                assert!(clapper(t).abs() > 0.59, "struck without touching at {t}");
            }
        }
        assert_eq!(blows, (TUNE + REST) / ROUND);
    }

    #[test]
    fn the_clapper_never_jumps() {
        for i in 0..60 * 20 {
            let t = i as f32 / 60.0;
            assert!(
                (clapper(t) - clapper(t + 1.0 / 60.0)).abs() < 0.05,
                "at {t}"
            );
        }
    }

    #[test]
    fn all_of_it_has_a_sound() {
        let known: Vec<Voice> = crate::score::instruments()
            .into_iter()
            .map(|v| v.0)
            .collect();
        assert!(voices().iter().all(|v| known.contains(v)));
    }
}
