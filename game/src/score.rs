/**--------------------------------------------------------------------------------
 *!  The score: floor 1's music, written note by note as the floor is played.
 *?  The game clock asks for notes on every 16th; nothing is a recorded loop except
 *?  the drone. Out of a fight a slow, muted tune plays far off over it, with rests
 *?  where only a bell sounds. A
 *?  fight brings in a bowed bass, bronze bars and drums; more workers and clean
 *?  parries bring in more, and it thins as they fall, down to a closing phrase.
 *?  The drums play around the beat, never a thump on every one, and no enemy waits
 *?  for any of it.
 *?  Pure logic: `Score` returns notes, `audio.rs` plays them, `examples/score.rs`
 *?  writes them to a file.
 *--------------------------------------------------------------------------------**/
use crate::beat::Beat;
use cadence::{EuclideanPattern, Lfsr};
pub use resonance::instruments::Frame;
use resonance::instruments::{self as inst, Hall, Tierce};

pub const RATE: u32 = 44_100;
const BAR: u64 = 16;
//? A fight is over once nobody has fought for this many 16ths.
const LINGER: u64 = 8;
//? The whole score against the game's own sounds: under the blows and the parry's bell.
const MIX: f32 = 0.42;

//? A minor pentatonic over two octaves: what parries and far bells ring. Every one of
//? these sits well over every chord below, so a parry is never a wrong note.
pub const BELLS: [f32; 8] = [220.0, 261.63, 293.66, 329.63, 392.0, 440.0, 523.25, 587.33];

//? A natural minor from A2: what the bars play.
const BARS: [f32; 15] = [
    110.0, 123.47, 130.81, 146.83, 164.81, 174.61, 196.0, 220.0, 246.94, 261.63, 293.66, 329.63,
    349.23, 392.0, 440.0,
];

//? The eight bars of a fight, one chord each: bass note, and the root's place in `BARS`.
const CHORDS: [(f32, usize); 8] = [
    (55.0, 0),  //* A minor
    (55.0, 0),  //* A minor
    (87.31, 5), //* F
    (98.0, 6),  //* G
    (55.0, 0),  //* A minor
    (65.41, 2), //* C
    (73.42, 3), //* D minor
    (82.41, 4), //* E minor
];

//? The tune she walks to, two phrases of eight bars: (16th, place in `BARS`, held long).
//? It climbs a little and always sinks back; the second phrase comes home to A.
const PHRASE: u64 = BAR * 8;
const REST: u64 = BAR * 4;
const TUNE: [&[(u64, u8, bool)]; 2] = [
    &[
        (0, 11, true),
        (12, 12, false),
        (16, 11, true),
        (32, 9, true),
        (44, 10, false),
        (48, 9, false),
        (56, 7, false),
        (64, 10, true),
        (76, 11, false),
        (80, 12, false),
        (88, 10, false),
        (96, 11, false),
        (104, 8, true),
    ],
    &[
        (0, 14, true),
        (12, 13, false),
        (16, 11, true),
        (32, 12, true),
        (44, 11, false),
        (48, 9, true),
        (64, 10, false),
        (72, 11, false),
        (76, 12, false),
        (80, 11, false),
        (88, 10, false),
        (92, 8, false),
        (96, 7, true),
    ],
];
//? The bass under it: (16th, place in `CHORDS`).
const UNDER: [&[(u64, usize)]; 2] = [
    &[(0, 0), (32, 2), (64, 6), (96, 7)],
    &[(0, 0), (32, 2), (64, 6), (80, 7), (96, 0)],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voice {
    //? The tune's muted strings: an index into `BARS`, and whether the note is held long.
    Tune(u8, bool),
    //? A bell across the floor, padded: an index into `BELLS`.
    Far(u8),
    //? A bronze bar: an index into `BARS`.
    Bar(u8),
    //? The bowed bass: an index into `CHORDS`.
    Bow(u8),
    LowDrum,
    HighDrum,
    Anvil(u8),
    //? The Warden's bell.
    Toll,
}

//? Chords that share a bass note share its sound.
fn bow_for(chord: usize) -> Voice {
    let first = CHORDS.iter().position(|c| c.0 == CHORDS[chord].0);
    Voice::Bow(first.unwrap_or(0) as u8)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub voice: Voice,
    pub gain: f32,
    pub pan: f32,
}

//? What the score needs to know about the floor, every tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scene {
    //? Workers in the fight and still standing, the Warden included.
    pub workers: u8,
    pub warden: bool,
    //? Enemies alive on the whole floor: one fewer means one has just fallen.
    pub standing: u16,
    pub she_is_down: bool,
}

pub struct Score {
    rng: Lfsr,
    last_step: Option<u64>,
    //? The 16th the fight's first bar starts on.
    fight: Option<u64>,
    last_seen: u64,
    //? 0..=1: built by clean parries, lost slowly, and all at once when she dies.
    heat: f32,
    felled: bool,
    next_far: u64,
    //? Which phrase of the tune comes next or is playing, and the 16th it starts on.
    phrase: usize,
    tune_at: u64,
    queued: Vec<(u64, Note)>,
    scene: Scene,
}

impl Default for Score {
    fn default() -> Self {
        Self {
            rng: Lfsr::new(0x57a1),
            last_step: None,
            fight: None,
            last_seen: 0,
            heat: 0.0,
            felled: false,
            next_far: BAR,
            phrase: 0,
            tune_at: BAR * 2,
            queued: Vec::new(),
            scene: Scene::default(),
        }
    }
}

impl Score {
    //? How much of the score is in: 0 out of a fight, up to 1.
    pub fn intensity(&self) -> f32 {
        if self.fight.is_none() {
            return 0.0;
        }
        let crowd = 0.2 * f32::from(self.scene.workers.saturating_sub(1).min(2));
        let warden = if self.scene.warden { 0.35 } else { 0.0 };
        (0.3 + crowd + warden + 0.4 * self.heat).min(1.0)
    }

    //? How loud the drone should be, 0..=1.
    pub fn drone(&self) -> f32 {
        if self.fight.is_some() { 0.75 } else { 0.5 }
    }

    //? A blow answered. Its bell has already rung; two echoes follow, in time.
    pub fn parried(&mut self, beat: &Beat, note: u8) {
        self.heat = (self.heat + 0.3).min(1.0);
        let now = beat.step();
        let top = BELLS.len() as u8 - 1;
        for (after, up, gain, pan) in [(3, 0, 0.34, -0.5), (6, 2, 0.22, 0.5)] {
            self.queued.push((
                now + after,
                Note {
                    voice: Voice::Far((note + up).min(top)),
                    gain,
                    pan,
                },
            ));
        }
    }

    fn she_fell(&mut self) {
        self.heat = 0.0;
        self.felled = false;
        self.fight = None;
        self.queued.clear();
        self.next_far = self.last_step.unwrap_or(0) + BAR;
        self.tune_at = self.next_far + BAR;
    }

    //? Call on every tick of the clock, hitstop included. Adds the notes due now.
    pub fn tick(&mut self, beat: &Beat, scene: Scene, out: &mut Vec<Note>) {
        if scene.she_is_down && !self.scene.she_is_down {
            self.she_fell();
        }
        self.felled |= scene.standing < self.scene.standing;
        self.scene = scene;
        let step = beat.step();
        //* The clock started over: a new run.
        if self.last_step.is_some_and(|last| step < last) {
            *self = Self::default();
            self.scene = scene;
        }
        if self.last_step == Some(step) {
            return;
        }
        self.last_step = Some(step);

        if scene.workers > 0 {
            self.last_seen = step;
            if self.fight.is_none() {
                //* The bass swells in at once; the first bar starts on the next beat.
                self.fight = Some(step.next_multiple_of(4) + 4);
                self.felled = false;
                self.play(out, Voice::Bow(0), 0.5, 0.0);
                self.play(out, Voice::LowDrum, 0.45, 0.0);
            }
        } else if self.fight.is_some() && step >= self.last_seen + LINGER {
            self.fight = None;
            self.next_far = step + BAR * 2;
            self.tune_at = step + BAR * 3;
            if self.felled {
                self.close(step);
            }
        }

        self.heat = (self.heat - 0.006).max(0.0);
        match self.fight {
            Some(start) if step >= start && scene.workers > 0 => {
                self.fight_step(step - start, out);
            }
            None if step >= self.tune_at => self.tune_step(step),
            None if step >= self.next_far => {
                let pick = self.roll(6) as u8;
                self.play(out, Voice::Far(pick), 0.26, 0.7);
                //* Sometimes another answers from the other side.
                if self.roll(3) == 0 {
                    let answer = Note {
                        voice: Voice::Far((pick + 2) % 6),
                        gain: 0.16,
                        pan: -0.7,
                    };
                    self.queued.push((step + 6, answer));
                }
                self.next_far = step + BAR * 2 + u64::from(self.roll(24));
            }
            _ => {}
        }

        self.queued.retain(|(at, note)| {
            if *at <= step {
                out.push(Note {
                    gain: note.gain * MIX,
                    ..*note
                });
            }
            *at > step
        });
    }

    //? Its notes go through `queued`, so they come out with everything else due now.
    fn tune_step(&mut self, step: u64) {
        let at = step - self.tune_at;
        if let Some(&(_, note, long)) = TUNE[self.phrase].iter().find(|(x, ..)| *x == at) {
            let note = Note {
                voice: Voice::Tune(note, long),
                gain: 0.5,
                pan: -0.15,
            };
            self.queued.push((step, note));
        }
        if let Some(&(_, chord)) = UNDER[self.phrase].iter().find(|(x, _)| *x == at) {
            let note = Note {
                voice: bow_for(chord),
                gain: 0.22,
                pan: 0.1,
            };
            self.queued.push((step, note));
        }
        if at + 1 == PHRASE {
            self.phrase = (self.phrase + 1) % TUNE.len();
            self.next_far = step + BAR / 2;
            //* A breath between the phrases, a long rest after both.
            self.tune_at = step + 1 + if self.phrase == 0 { REST * 2 } else { BAR };
        }
    }

    fn fight_step(&mut self, at: u64, out: &mut Vec<Note>) {
        let level = self.intensity();
        let bar = at / BAR;
        let s = (at % BAR) as usize;
        let chord = (bar % CHORDS.len() as u64) as usize;
        let root = CHORDS[chord].1;

        if s == 0 {
            let bow = bow_for(chord);
            self.play(out, bow, 0.55 + 0.25 * level, 0.0);
            if self.scene.warden && bar.is_multiple_of(2) {
                self.play(out, Voice::Toll, 0.6, 0.15);
            }
        }

        //? The bars: the chord spread over two octaves, busier as it heats up. The pattern
        //? turns a little every bar, so it keeps moving instead of marching.
        let pulses = 5 + (level * 6.0) as usize;
        let figure = EuclideanPattern::<16>::new(pulses, 16, (bar as usize * 3) % 16);
        if figure.is_active(s) {
            const SPREAD: [usize; 8] = [0, 4, 7, 2, 4, 9, 7, 4];
            let count = (0..s).filter(|&i| figure.is_active(i)).count();
            let place = root + SPREAD[(count + bar as usize * 2) % SPREAD.len()];
            //* Clear of the bass below, and of the top of the bars above.
            let place = match place {
                0..4 => place + 7,
                15.. => place - 7,
                _ => place,
            };
            let accent = if count.is_multiple_of(3) { 0.5 } else { 0.32 };
            let pan = if count.is_multiple_of(2) { -0.35 } else { 0.35 };
            let gain = accent * (0.75 + 0.4 * level);
            self.play(out, Voice::Bar(place as u8), gain, pan);
        }

        //? Drums lean on the off-beats: two bars that answer each other.
        const LOW: [&[usize]; 2] = [&[0, 3, 6, 11], &[3, 6, 10, 14]];
        const HIGH: [&[usize]; 2] = [&[5, 9, 13, 14], &[1, 7, 12, 15]];
        let side = (bar % 2) as usize;
        if let Some(i) = LOW[side].iter().position(|&x| x == s) {
            let gain = [0.75, 0.45, 0.6, 0.4][i] * (0.45 + 0.6 * level);
            self.play(out, Voice::LowDrum, gain, 0.0);
        }
        if level >= 0.45 && HIGH[side].contains(&s) {
            self.play(out, Voice::HighDrum, 0.2 + 0.25 * level, 0.3);
        }

        //? Hammers on anvils, once the floor is busy.
        if level >= 0.6 {
            let hammers = EuclideanPattern::<16>::new(5, 16, 3 + side * 4);
            if hammers.is_active(s) {
                self.play(out, Voice::Anvil((s % 2) as u8), 0.12 + 0.12 * level, -0.45);
            }
        }

        //? Three clean parries in a row and the bells take up a tune over it all.
        if self.heat >= 0.7 {
            const PEAL: [(u64, u8); 10] = [
                (0, 5),
                (6, 4),
                (12, 3),
                (16, 4),
                (22, 6),
                (32, 5),
                (38, 3),
                (44, 4),
                (48, 2),
                (54, 1),
            ];
            let place = at % (BAR * 4);
            if let Some(&(_, n)) = PEAL.iter().find(|(x, _)| *x == place) {
                self.play(out, Voice::Far(n), 0.42, 0.2);
            }
        }
    }

    //? The last worker is down: a short fall home to A.
    fn close(&mut self, step: u64) {
        for (after, voice, gain, pan) in [
            (0, Voice::Bow(0), 0.6, 0.0),
            (0, Voice::LowDrum, 0.5, 0.0),
            (0, Voice::Bar(11), 0.45, 0.3),
            (2, Voice::Bar(9), 0.4, -0.3),
            (4, Voice::Bar(7), 0.45, 0.0),
            (6, Voice::Far(0), 0.45, 0.0),
        ] {
            self.queued.push((step + after, Note { voice, gain, pan }));
        }
    }

    //? A hand is never exact: every note lands a little louder or softer.
    fn play(&mut self, out: &mut Vec<Note>, voice: Voice, gain: f32, pan: f32) {
        let gain = gain * MIX * (0.9 + 0.02 * self.roll(11) as f32);
        out.push(Note { voice, gain, pan });
    }

    fn roll(&mut self, sides: u16) -> u16 {
        self.rng.next_u16() % sides
    }
}

//? The hall everything rings in: stone, high, open to the furnaces below.
const HALL: Hall = Hall {
    seconds: 1.9,
    damping: 0.35,
    predelay: 0.018,
};

//? A bell whose third belongs to A minor: C and G need a major one.
fn tuned_bell(index: usize, seconds: f32, soft: f32) -> Vec<f32> {
    let tierce = match index {
        1 | 4 | 6 => Tierce::Major,
        _ => Tierce::Minor,
    };
    inst::bell(RATE, BELLS[index], seconds, tierce, soft)
}

fn placed(dry: &[f32], pan: f32, wet: f32, peak: f32) -> Vec<Frame> {
    let mut out = HALL.place(RATE, dry, pan, wet);
    inst::normalize(&mut out, peak);
    out
}

//? The bell a parry rings: struck hard, close by.
pub fn parry_bell(index: usize) -> Vec<Frame> {
    placed(&tuned_bell(index, 2.6, 0.1), 0.0, 0.35, 0.55)
}

pub fn drone() -> Vec<Frame> {
    let mut out = inst::drone(RATE, &[(55.0, 1.0), (82.41, 0.55), (110.0, 0.35)], 16);
    inst::normalize(&mut out, 0.3);
    out
}

//? Every sound the score can ask for.
pub fn instruments() -> Vec<(Voice, Vec<Frame>)> {
    let mut all = Vec::new();
    for i in 0..BELLS.len() {
        let far = placed(&tuned_bell(i, 2.4, 0.75), 0.0, 0.9, 0.5);
        all.push((Voice::Far(i as u8), far));
    }
    for (i, &f) in BARS.iter().enumerate() {
        let bar = placed(&inst::bar(RATE, f, 1.1), 0.0, 0.22, 0.5);
        all.push((Voice::Bar(i as u8), bar));
    }
    for (i, &(f, _)) in CHORDS.iter().enumerate() {
        if bow_for(i) != Voice::Bow(i as u8) {
            continue;
        }
        let bow = placed(&inst::bowed(RATE, f, 2.9, 0.12, 0.0), 0.0, 0.2, 0.42);
        all.push((Voice::Bow(i as u8), bow));
    }
    for &(_, note, long) in TUNE.into_iter().flatten() {
        let voice = Voice::Tune(note, long);
        if all.iter().any(|(v, _)| *v == voice) {
            continue;
        }
        let seconds = if long { 3.4 } else { 1.7 };
        let dry = inst::bowed(RATE, BARS[note as usize], seconds, 0.35, 0.8);
        all.push((voice, placed(&dry, 0.0, 0.7, 0.4)));
    }
    all.push((
        Voice::LowDrum,
        placed(&inst::drum(RATE, 62.0, 1.1, 0.5), 0.0, 0.3, 0.75),
    ));
    all.push((
        Voice::HighDrum,
        placed(&inst::drum(RATE, 147.0, 0.6, 0.8), 0.0, 0.35, 0.5),
    ));
    for (i, f) in [1318.5, 1760.0].into_iter().enumerate() {
        let hit = placed(&inst::anvil(RATE, f, 0.5), 0.0, 0.6, 0.4);
        all.push((Voice::Anvil(i as u8), hit));
    }
    let toll = inst::bell(RATE, 110.0, 4.0, Tierce::Minor, 0.45);
    all.push((Voice::Toll, placed(&toll, 0.0, 0.5, 0.6)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: Scene = Scene {
        workers: 1,
        warden: false,
        standing: 1,
        she_is_down: false,
    };
    const NOBODY: Scene = Scene {
        workers: 0,
        warden: false,
        standing: 1,
        she_is_down: false,
    };

    //? Run the score over some 16ths; the notes of each, with its step.
    fn run(score: &mut Score, beat: &mut Beat, scene: Scene, steps: u64) -> Vec<(u64, Note)> {
        let mut log = Vec::new();
        for _ in 0..steps * u64::from(beat.ticks_per_step()) {
            let mut out = Vec::new();
            score.tick(beat, scene, &mut out);
            assert!(out.is_empty() || beat.on_step());
            log.extend(out.into_iter().map(|n| (beat.step(), n)));
            beat.advance();
        }
        log
    }

    #[test]
    fn a_fight_is_heard_at_once_and_everything_has_a_sound() {
        let (mut score, mut beat) = (Score::default(), Beat::new(100));
        let quiet = run(&mut score, &mut beat, NOBODY, 400);
        assert!(quiet.len() <= 40, "{} notes out of a fight", quiet.len());
        assert!(
            quiet
                .iter()
                .any(|(_, n)| matches!(n.voice, Voice::Tune(..)))
        );
        for (_, n) in quiet {
            assert!(matches!(
                n.voice,
                Voice::Tune(..) | Voice::Far(_) | Voice::Bow(_)
            ));
        }
        let first = run(&mut score, &mut beat, ONE, 1);
        assert!(first.iter().any(|(_, n)| n.voice == Voice::Bow(0)));

        let known: Vec<Voice> = instruments().into_iter().map(|(v, _)| v).collect();
        let warden = Scene {
            workers: 3,
            warden: true,
            ..ONE
        };
        for _ in 0..16 {
            score.parried(&beat, 7);
            for (_, n) in run(&mut score, &mut beat, warden, 16) {
                assert!(known.contains(&n.voice), "{:?}", n.voice);
                assert!(n.gain > 0.0 && n.gain <= 1.0);
            }
        }
    }

    #[test]
    fn the_tune_stops_for_a_fight_and_comes_back() {
        let (mut score, mut beat) = (Score::default(), Beat::new(100));
        let tune = |log: &[(u64, Note)]| {
            log.iter()
                .filter(|(_, n)| matches!(n.voice, Voice::Tune(..)))
                .count()
        };
        assert!(tune(&run(&mut score, &mut beat, NOBODY, 64)) > 0);
        assert_eq!(tune(&run(&mut score, &mut beat, ONE, 64)), 0);
        assert!(tune(&run(&mut score, &mut beat, NOBODY, 100)) > 0);
    }

    //? He turned down a thump on every beat: no drum may mark them all, at any heat.
    #[test]
    fn the_drums_are_not_a_metronome() {
        for scene in [
            ONE,
            Scene {
                workers: 3,
                warden: true,
                ..ONE
            },
        ] {
            let (mut score, mut beat) = (Score::default(), Beat::new(100));
            run(&mut score, &mut beat, scene, 8);
            let notes = run(&mut score, &mut beat, scene, 64);
            for voice in [Voice::LowDrum, Voice::HighDrum] {
                let on = (0..16)
                    .filter(|b| {
                        notes
                            .iter()
                            .any(|(s, n)| n.voice == voice && *s == 8 + b * 4)
                    })
                    .count();
                assert!(on <= 6, "{voice:?} marks {on} of 16 beats");
            }
        }
    }

    #[test]
    fn it_grows_with_workers_and_parries_and_closes_when_they_fall() {
        let (mut score, mut beat) = (Score::default(), Beat::new(100));
        run(&mut score, &mut beat, ONE, 8);
        let alone = run(&mut score, &mut beat, ONE, 32).len();
        for _ in 0..3 {
            score.parried(&beat, 4);
        }
        let hot = run(&mut score, &mut beat, ONE, 32).len();
        assert!(hot > alone, "{hot} notes after parries, {alone} before");

        let cleared = Scene {
            standing: 0,
            ..NOBODY
        };
        let end = run(&mut score, &mut beat, cleared, 24);
        assert_eq!(score.intensity(), 0.0);
        assert!(end.iter().any(|(_, n)| n.voice == Voice::Bar(7)));
    }

    #[test]
    fn parry_echoes_land_in_time_and_her_death_silences_it() {
        let (mut score, mut beat) = (Score::default(), Beat::new(100));
        run(&mut score, &mut beat, NOBODY, 2);
        score.parried(&beat, 3);
        let now = beat.step();
        let notes = run(&mut score, &mut beat, NOBODY, 8);
        let at: Vec<u64> = notes.iter().map(|(s, _)| s - now).collect();
        assert_eq!(at, [3, 6]);

        run(&mut score, &mut beat, ONE, 20);
        score.parried(&beat, 3);
        let down = Scene {
            she_is_down: true,
            ..NOBODY
        };
        assert!(run(&mut score, &mut beat, down, 8).is_empty());
    }
}
