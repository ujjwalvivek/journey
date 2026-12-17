/**--------------------------------------------------------------------------------
 *!  The score: each floor's music, written note by note as the floor is played.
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

//? One floor's music: its tempo and key, the round of chords it fights to, the tune she
//? walks to. Pitches are MIDI numbers (69 is the A at 440 Hz), so floors that share a
//? note share its sound.
#[derive(Debug)]
pub struct Piece {
    pub bpm: u32,
    //? Two octaves of pentatonic: what parries and far bells ring. Every one of these sits
    //? well over every chord, so a parry is never a wrong note. With each, whether the
    //? bell's third is major: a minor one would clash with the key.
    pub bells: [(u8, bool); 8],
    //? The natural minor over two octaves: what the bars and the strings play.
    bars: [u8; 15],
    //? The eight bars of a fight, one chord each: bass note, and the root's place in `bars`.
    chords: [(u8, usize); 8],
    //? Two phrases of eight bars: (16th, place in `bars`, held long). The second comes home.
    tune: [&'static [(u64, u8, bool)]; 2],
    //? The bass under it: (16th, place in `chords`).
    under: [&'static [(u64, usize)]; 2],
    //? How the bars spread a chord, in places above its root.
    spread: [usize; 8],
    //? Drums over two bars that answer each other, as 16ths.
    low: [[usize; 4]; 2],
    high: [[usize; 4]; 2],
    //? What the far bells ring over a hot fight, four bars round: (16th, place in `bells`).
    peal: &'static [(u64, u8)],
    toll: u8,
    //? What the drone holds: pitch and weight.
    drone: [(u8, f32); 3],
}

const PHRASE: u64 = BAR * 8;
const REST: u64 = BAR * 4;

//? Floor 1, the bell tower: A minor. The tune climbs a little and always sinks back.
static TOWER: Piece = Piece {
    bpm: 100,
    bells: [
        (57, false),
        (60, true),
        (62, false),
        (64, false),
        (67, true),
        (69, false),
        (72, true),
        (74, false),
    ],
    bars: [45, 47, 48, 50, 52, 53, 55, 57, 59, 60, 62, 64, 65, 67, 69],
    chords: [
        (33, 0), //* A minor
        (33, 0), //* A minor
        (41, 5), //* F
        (43, 6), //* G
        (33, 0), //* A minor
        (36, 2), //* C
        (38, 3), //* D minor
        (40, 4), //* E minor
    ],
    tune: [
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
    ],
    under: [
        &[(0, 0), (32, 2), (64, 6), (96, 7)],
        &[(0, 0), (32, 2), (64, 6), (80, 7), (96, 0)],
    ],
    spread: [0, 4, 7, 2, 4, 9, 7, 4],
    low: [[0, 3, 6, 11], [3, 6, 10, 14]],
    high: [[5, 9, 13, 14], [1, 7, 12, 15]],
    peal: &[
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
    ],
    toll: 45,
    drone: [(33, 1.0), (40, 0.55), (45, 0.35)],
};

//? Floor 2, the tuning hall: slower, E minor, everything a fourth lower. The tune sighs,
//? three notes at a time. Its peal is a set of five bells rung in changes, each row the
//? one before with neighbours swapped, as sets are rung to hear whether they are in tune.
static HALL: Piece = Piece {
    bpm: 90,
    bells: [
        (52, false),
        (55, true),
        (57, false),
        (59, false),
        (62, true),
        (64, false),
        (67, true),
        (69, false),
    ],
    bars: [40, 42, 43, 45, 47, 48, 50, 52, 54, 55, 57, 59, 60, 62, 64],
    chords: [
        (40, 0), //* E minor
        (36, 5), //* C
        (43, 2), //* G
        (38, 6), //* D
        (40, 0), //* E minor
        (36, 5), //* C
        (33, 3), //* A minor
        (35, 4), //* B minor
    ],
    tune: [
        &[
            (0, 11, true),
            (12, 12, false),
            (16, 11, false),
            (20, 9, true),
            (32, 9, false),
            (40, 11, false),
            (44, 10, false),
            (48, 7, true),
            (64, 9, false),
            (72, 10, false),
            (76, 11, false),
            (80, 13, true),
            (96, 13, false),
            (104, 11, false),
            (108, 10, false),
            (112, 8, true),
        ],
        &[
            (0, 14, true),
            (12, 13, false),
            (16, 11, true),
            (32, 12, false),
            (40, 11, false),
            (44, 9, true),
            (64, 10, false),
            (72, 12, false),
            (76, 11, false),
            (80, 10, true),
            (96, 11, false),
            (100, 10, false),
            (104, 8, false),
            (112, 7, true),
        ],
    ],
    under: [
        &[(0, 0), (32, 1), (64, 2), (96, 3)],
        &[(0, 0), (32, 1), (64, 6), (96, 7), (112, 0)],
    ],
    spread: [0, 7, 4, 9, 7, 11, 9, 4],
    low: [[0, 3, 7, 10], [2, 5, 8, 13]],
    high: [[6, 9, 12, 15], [3, 7, 10, 14]],
    peal: &[
        (0, 5),
        (3, 4),
        (6, 3),
        (9, 2),
        (12, 1),
        (16, 4),
        (19, 5),
        (22, 2),
        (25, 3),
        (28, 1),
        (32, 4),
        (35, 2),
        (38, 5),
        (41, 1),
        (44, 3),
        (48, 2),
        (51, 4),
        (54, 1),
        (57, 5),
        (60, 3),
    ],
    toll: 40,
    drone: [(28, 0.8), (35, 0.5), (40, 0.6)],
};

//? Floor 3, the chain shafts: 75 to the minute, D minor, long held notes with wide steps
//? down between them. The drums lie where the hammers do not.
static SHAFTS: Piece = Piece {
    bpm: 75,
    bells: [
        (50, false),
        (53, true),
        (55, false),
        (57, false),
        (60, true),
        (62, false),
        (65, true),
        (67, false),
    ],
    bars: [38, 40, 41, 43, 45, 46, 48, 50, 52, 53, 55, 57, 58, 60, 62],
    chords: [
        (38, 0), //* D minor
        (34, 5), //* B flat
        (41, 2), //* F
        (36, 6), //* C
        (38, 0), //* D minor
        (43, 3), //* G minor
        (33, 4), //* A minor
        (38, 0), //* D minor
    ],
    tune: [
        &[
            (0, 11, true),
            (20, 9, false),
            (28, 10, false),
            (32, 9, true),
            (48, 7, true),
            (64, 9, false),
            (72, 11, false),
            (80, 13, true),
            (96, 12, false),
            (104, 10, false),
            (112, 11, true),
        ],
        &[
            (0, 14, true),
            (20, 13, false),
            (28, 11, false),
            (32, 12, true),
            (52, 10, false),
            (64, 11, true),
            (84, 9, false),
            (92, 8, false),
            (96, 7, true),
        ],
    ],
    under: [
        &[(0, 0), (32, 1), (64, 2), (96, 3)],
        &[(0, 0), (32, 5), (64, 6), (96, 7)],
    ],
    spread: [0, 2, 4, 7, 9, 7, 4, 2],
    low: [[0, 6, 9, 14], [2, 7, 10, 13]],
    high: [[3, 7, 11, 15], [5, 9, 13, 14]],
    peal: &[
        (0, 5),
        (6, 3),
        (12, 2),
        (18, 0),
        (32, 4),
        (38, 3),
        (44, 1),
        (50, 0),
    ],
    toll: 38,
    drone: [(26, 0.9), (33, 0.5), (38, 0.5)],
};

//? Floor 4, the furnaces: back to 100, F minor, low and pressing. The tune is short cries
//? on the same few notes over bars that never rest, like something being beaten flat.
static FURNACES: Piece = Piece {
    bpm: 100,
    bells: [
        (53, false),
        (56, true),
        (58, false),
        (60, false),
        (63, true),
        (65, false),
        (68, true),
        (70, false),
    ],
    bars: [41, 43, 44, 46, 48, 49, 51, 53, 55, 56, 58, 60, 61, 63, 65],
    chords: [
        (41, 0), //* F minor
        (37, 5), //* D flat
        (41, 0), //* F minor
        (39, 6), //* E flat
        (34, 3), //* B flat minor
        (37, 5), //* D flat
        (36, 4), //* C minor
        (41, 0), //* F minor
    ],
    tune: [
        &[
            (0, 11, true),
            (4, 12, false),
            (8, 11, true),
            (24, 9, false),
            (28, 10, false),
            (32, 12, true),
            (48, 11, false),
            (56, 9, true),
            (64, 13, true),
            (68, 12, false),
            (72, 10, true),
            (88, 9, false),
            (96, 11, false),
            (104, 8, false),
            (112, 7, true),
        ],
        &[
            (0, 14, true),
            (8, 13, false),
            (12, 12, false),
            (16, 11, true),
            (32, 12, false),
            (36, 13, false),
            (40, 12, true),
            (64, 10, true),
            (72, 12, false),
            (80, 9, true),
            (96, 11, false),
            (100, 9, false),
            (104, 8, true),
            (116, 7, false),
        ],
    ],
    under: [
        &[(0, 0), (32, 5), (64, 3), (96, 4)],
        &[(0, 0), (32, 5), (64, 3), (80, 5), (96, 4), (112, 0)],
    ],
    spread: [0, 4, 2, 7, 4, 9, 7, 2],
    low: [[0, 3, 6, 10], [3, 7, 10, 14]],
    high: [[2, 7, 11, 14], [5, 9, 13, 15]],
    peal: &[
        (0, 5),
        (4, 5),
        (8, 3),
        (16, 4),
        (20, 4),
        (24, 1),
        (32, 5),
        (36, 3),
        (40, 2),
        (48, 1),
        (56, 0),
    ],
    toll: 41,
    drone: [(29, 1.0), (36, 0.5), (41, 0.45)],
};

//? Floor 5, the casting floor: G minor, and mostly rests. Two notes and a silence; the drums
//? fall where nobody expects them, as the blows here do. Its peal is one bell, then the same
//? bell again a little flat of where it should be.
static CASTING: Piece = Piece {
    bpm: 100,
    bells: [
        (55, false),
        (58, true),
        (60, false),
        (62, false),
        (65, true),
        (67, false),
        (70, true),
        (72, false),
    ],
    bars: [43, 45, 46, 48, 50, 51, 53, 55, 57, 58, 60, 62, 63, 65, 67],
    chords: [
        (43, 0), //* G minor
        (43, 0), //* G minor
        (39, 5), //* E flat
        (39, 5), //* E flat
        (36, 3), //* C minor
        (36, 3), //* C minor
        (38, 4), //* D minor
        (43, 0), //* G minor
    ],
    tune: [
        &[
            (0, 11, true),
            (20, 12, false),
            (24, 11, true),
            (48, 9, true),
            (72, 10, false),
            (76, 9, true),
            (104, 7, true),
        ],
        &[
            (4, 14, true),
            (28, 12, true),
            (52, 11, false),
            (56, 9, true),
            (84, 10, false),
            (92, 8, false),
            (100, 7, true),
        ],
    ],
    under: [
        &[(0, 0), (32, 2), (64, 4), (96, 6)],
        &[(0, 0), (32, 2), (64, 4), (96, 6), (112, 0)],
    ],
    spread: [0, 7, 2, 9, 4, 11, 7, 2],
    low: [[0, 5, 7, 13], [2, 6, 11, 14]],
    high: [[3, 9, 10, 15], [1, 5, 8, 13]],
    peal: &[(0, 5), (14, 5), (20, 3), (34, 4), (48, 2), (58, 2)],
    toll: 43,
    drone: [(31, 1.0), (38, 0.40), (43, 0.45)],
};

//? Floor 6, the pit: C minor, and the tower's own tune again, as far down as she has come,
//? over the heaviest drums in the foundry.
static PIT: Piece = Piece {
    bpm: 100,
    bells: [
        (60, false),
        (63, true),
        (65, false),
        (67, false),
        (70, true),
        (72, false),
        (75, true),
        (77, false),
    ],
    bars: [48, 50, 51, 53, 55, 56, 58, 60, 62, 63, 65, 67, 68, 70, 72],
    chords: [
        (36, 0), //* C minor
        (36, 0), //* C minor
        (44, 5), //* A flat
        (44, 5), //* A flat
        (41, 3), //* F minor
        (34, 6), //* B flat
        (43, 4), //* G minor
        (36, 0), //* C minor
    ],
    tune: TOWER.tune,
    under: [
        &[(0, 0), (32, 2), (64, 4), (96, 6)],
        &[(0, 0), (32, 2), (64, 4), (80, 6), (96, 0)],
    ],
    spread: [0, 4, 7, 9, 2, 7, 4, 11],
    low: [[0, 3, 6, 10], [0, 4, 7, 13]],
    high: [[5, 9, 12, 14], [2, 10, 11, 15]],
    peal: &[
        (0, 7),
        (6, 5),
        (12, 4),
        (20, 5),
        (32, 3),
        (38, 2),
        (48, 1),
        (56, 0),
    ],
    toll: 36,
    drone: [(24, 1.0), (31, 0.5), (36, 0.5)],
};

static PIECES: [&Piece; 6] = [&TOWER, &HALL, &SHAFTS, &FURNACES, &CASTING, &PIT];

//? The music of a floor; test rooms and anything past the last floor with music get floor 1's.
pub fn piece(floor: Option<usize>) -> &'static Piece {
    floor.and_then(|f| PIECES.get(f).copied()).unwrap_or(&TOWER)
}

pub fn pieces() -> &'static [&'static Piece] {
    &PIECES
}

impl Piece {
    fn bell(&self, place: u8) -> Voice {
        let (note, major) = self.bells[usize::from(place).min(self.bells.len() - 1)];
        Voice::Far(note, major)
    }

    fn bar(&self, place: usize) -> Voice {
        Voice::Bar(self.bars[place])
    }

    fn bow(&self, chord: usize) -> Voice {
        Voice::Bow(self.chords[chord].0)
    }
}

pub fn hz(note: u8) -> f32 {
    440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voice {
    //? The tune's muted strings, and whether the note is held long.
    Tune(u8, bool),
    //? A bell across the floor, padded, and whether its third is major.
    Far(u8, bool),
    //? A bronze bar.
    Bar(u8),
    //? The bowed bass.
    Bow(u8),
    LowDrum,
    HighDrum,
    Anvil(u8),
    //? The Warden's bell.
    Toll(u8),
    //? The title's (overture.rs): the great bell struck, a low rod left to ring, and strings
    //? held for so many seconds.
    Knell(u8),
    Rod(u8),
    Held(u8, u8),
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
    piece: &'static Piece,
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
        Self::new(&TOWER)
    }
}

impl Score {
    pub fn new(piece: &'static Piece) -> Self {
        Self {
            piece,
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
        for (after, up, gain, pan) in [(3, 0, 0.34, -0.5), (6, 2, 0.22, 0.5)] {
            self.queued.push((
                now + after,
                Note {
                    voice: self.piece.bell(note + up),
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
            *self = Self::new(self.piece);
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
                let home = self.piece.bow(0);
                self.play(out, home, 0.5, 0.0);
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
                let far = self.piece.bell(pick);
                self.play(out, far, 0.26, 0.7);
                //* Sometimes another answers from the other side.
                if self.roll(3) == 0 {
                    let answer = Note {
                        voice: self.piece.bell((pick + 2) % 6),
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
        if let Some(&(_, note, long)) = self.piece.tune[self.phrase].iter().find(|(x, ..)| *x == at)
        {
            let note = Note {
                voice: Voice::Tune(self.piece.bars[usize::from(note)], long),
                gain: 0.5,
                pan: -0.15,
            };
            self.queued.push((step, note));
        }
        if let Some(&(_, chord)) = self.piece.under[self.phrase].iter().find(|(x, _)| *x == at) {
            let note = Note {
                voice: self.piece.bow(chord),
                gain: 0.22,
                pan: 0.1,
            };
            self.queued.push((step, note));
        }
        if at + 1 == PHRASE {
            self.phrase = (self.phrase + 1) % self.piece.tune.len();
            self.next_far = step + BAR / 2;
            //* A breath between the phrases, a long rest after both.
            self.tune_at = step + 1 + if self.phrase == 0 { REST * 2 } else { BAR };
        }
    }

    fn fight_step(&mut self, at: u64, out: &mut Vec<Note>) {
        let piece = self.piece;
        let level = self.intensity();
        let bar = at / BAR;
        let s = (at % BAR) as usize;
        let chord = (bar % piece.chords.len() as u64) as usize;
        let root = piece.chords[chord].1;

        if s == 0 {
            self.play(out, piece.bow(chord), 0.55 + 0.25 * level, 0.0);
            if self.scene.warden && bar.is_multiple_of(2) {
                self.play(out, Voice::Toll(piece.toll), 0.6, 0.15);
            }
        }

        //? The bars: the chord spread over two octaves, busier as it heats up. The pattern
        //? turns a little every bar, so it keeps moving instead of marching.
        let pulses = 5 + (level * 6.0) as usize;
        let figure = EuclideanPattern::<16>::new(pulses, 16, (bar as usize * 3) % 16);
        if figure.is_active(s) {
            let count = (0..s).filter(|&i| figure.is_active(i)).count();
            let place = root + piece.spread[(count + bar as usize * 2) % piece.spread.len()];
            //* Clear of the bass below, and of the top of the bars above.
            let place = match place {
                0..4 => place + 7,
                15.. => place - 7,
                _ => place,
            };
            let accent = if count.is_multiple_of(3) { 0.5 } else { 0.32 };
            let pan = if count.is_multiple_of(2) { -0.35 } else { 0.35 };
            let gain = accent * (0.75 + 0.4 * level);
            self.play(out, piece.bar(place), gain, pan);
        }

        //? Drums lean on the off-beats: two bars that answer each other.
        let side = (bar % 2) as usize;
        if let Some(i) = piece.low[side].iter().position(|&x| x == s) {
            let gain = [0.75, 0.45, 0.6, 0.4][i] * (0.45 + 0.6 * level);
            self.play(out, Voice::LowDrum, gain, 0.0);
        }
        if level >= 0.45 && piece.high[side].contains(&s) {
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
            let place = at % (BAR * 4);
            if let Some(&(_, n)) = piece.peal.iter().find(|(x, _)| *x == place) {
                self.play(out, piece.bell(n), 0.42, 0.2);
            }
        }
    }

    //? The last worker is down: a short fall home.
    fn close(&mut self, step: u64) {
        let p = self.piece;
        for (after, voice, gain, pan) in [
            (0, p.bow(0), 0.6, 0.0),
            (0, Voice::LowDrum, 0.5, 0.0),
            (0, p.bar(11), 0.45, 0.3),
            (2, p.bar(9), 0.4, -0.3),
            (4, p.bar(7), 0.45, 0.0),
            (6, p.bell(0), 0.45, 0.0),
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
const ECHO: Hall = Hall {
    seconds: 1.9,
    damping: 0.35,
    predelay: 0.018,
};

fn tuned_bell((note, major): (u8, bool), seconds: f32, soft: f32) -> inst::Mono {
    let tierce = if major { Tierce::Major } else { Tierce::Minor };
    inst::Mono::bell(RATE, hz(note), seconds, tierce, soft)
}

//? A sound being made a slice at a time, so the web build, which has one thread, can
//? spread it over frames. Made whole it is the same, sample for sample.
pub struct Making(Stage);

enum Stage {
    //* The dry instrument, then the hall around it, then brought to its peak.
    Dry {
        dry: inst::Mono,
        pan: f32,
        wet: f32,
        peak: f32,
    },
    Hall {
        placing: Box<inst::Placing<Vec<f32>>>,
        peak: f32,
    },
    Drone(inst::Drone),
    Made(Vec<Frame>),
}

impl Making {
    fn placed(dry: inst::Mono, pan: f32, wet: f32, peak: f32) -> Self {
        Self(Stage::Dry {
            dry,
            pan,
            wet,
            peak,
        })
    }

    //? One of the score's notes.
    pub fn voice(voice: Voice) -> Self {
        let placed = Self::placed;
        match voice {
            Voice::Far(note, major) => placed(tuned_bell((note, major), 2.4, 0.75), 0.0, 0.9, 0.5),
            Voice::Bar(note) => placed(inst::Mono::bar(RATE, hz(note), 1.1), 0.0, 0.22, 0.5),
            Voice::Bow(note) => {
                let dry = inst::Mono::bowed(RATE, hz(note), 2.9, 0.12, 0.0);
                placed(dry, 0.0, 0.2, 0.42)
            }
            Voice::Tune(note, long) => {
                let seconds = if long { 3.4 } else { 1.7 };
                let dry = inst::Mono::bowed(RATE, hz(note), seconds, 0.35, 0.8);
                placed(dry, 0.0, 0.7, 0.4)
            }
            Voice::LowDrum => placed(inst::Mono::drum(RATE, 62.0, 1.1, 0.5), 0.0, 0.3, 0.75),
            Voice::HighDrum => placed(inst::Mono::drum(RATE, 147.0, 0.6, 0.8), 0.0, 0.35, 0.5),
            Voice::Anvil(i) => {
                let f = if i == 0 { 1318.5 } else { 1760.0 };
                placed(inst::Mono::anvil(RATE, f, 0.5), 0.0, 0.6, 0.4)
            }
            Voice::Toll(note) => {
                let dry = inst::Mono::bell(RATE, hz(note), 4.0, Tierce::Minor, 0.45);
                placed(dry, 0.0, 0.5, 0.6)
            }
            Voice::Knell(note) => {
                let dry = inst::Mono::bell(RATE, hz(note), 8.0, Tierce::Minor, 0.7);
                placed(dry, 0.0, 0.6, 0.6)
            }
            Voice::Rod(note) => {
                let part = |ratio: f32, amp, decay| inst::Partial {
                    freq: hz(note) * ratio,
                    amp,
                    decay,
                };
                let dry = inst::Mono::struck(
                    RATE,
                    4.0,
                    &[
                        part(1.0, 0.8, 1.1),
                        part(1.003, 0.25, 1.5),
                        part(2.0, 0.30, 0.8),
                        part(3.0, 0.12, 0.45),
                        part(4.02, 0.07, 0.25),
                        part(6.1, 0.03, 0.08),
                    ],
                );
                placed(dry, 0.0, 0.5, 0.5)
            }
            Voice::Held(note, seconds) => {
                let dry =
                    inst::Mono::bowed(RATE, hz(note), f32::from(seconds) * 1.35 + 0.8, 0.45, 0.5);
                placed(dry, 0.0, 0.6, 0.42)
            }
        }
    }

    //? A bell a parry rings on a floor: struck hard, close by.
    pub fn parry_bell(bell: (u8, bool)) -> Self {
        Self::placed(tuned_bell(bell, 2.6, 0.1), 0.0, 0.35, 0.55)
    }

    //? A floor's drone.
    pub fn drone(piece: &Piece) -> Self {
        let notes = piece.drone.map(|(n, w)| (hz(n), w));
        Self(Stage::Drone(inst::Drone::new(RATE, &notes, 16)))
    }

    //? Make the next slice. True once the sound is made.
    pub fn step(&mut self) -> bool {
        let next = match &mut self.0 {
            Stage::Dry {
                dry,
                pan,
                wet,
                peak,
            } => {
                if !dry.step() {
                    return false;
                }
                let (pan, wet, peak) = (*pan, *wet, *peak);
                let dry = std::mem::replace(dry, inst::Mono::struck(RATE, 0.0, &[])).finish();
                Stage::Hall {
                    placing: Box::new(inst::Placing::new(ECHO, RATE, dry, pan, wet)),
                    peak,
                }
            }
            Stage::Hall { placing, peak } => {
                if !placing.step() {
                    return false;
                }
                let peak = *peak;
                let empty = inst::Placing::new(ECHO, RATE, Vec::new(), 0.0, 0.0);
                let mut out = (*std::mem::replace(placing, Box::new(empty))).finish();
                inst::normalize(&mut out, peak);
                Stage::Made(out)
            }
            Stage::Drone(drone) => {
                if !drone.step() {
                    return false;
                }
                let made = std::mem::replace(drone, inst::Drone::new(RATE, &[], 0));
                let mut out = made.finish();
                inst::normalize(&mut out, 0.3);
                Stage::Made(out)
            }
            Stage::Made(_) => return true,
        };
        let made = matches!(next, Stage::Made(_));
        self.0 = next;
        made
    }

    pub fn finish(mut self) -> Vec<Frame> {
        while !self.step() {}
        match self.0 {
            Stage::Made(out) => out,
            _ => unreachable!("a finished sound is made"),
        }
    }
}

//? The bells parries ring on a floor: struck hard, close by.
pub fn parry_bells(piece: &Piece) -> Vec<Vec<Frame>> {
    together(&piece.bells, |&b| Making::parry_bell(b).finish())
}

pub fn drone(piece: &Piece) -> Vec<Frame> {
    Making::drone(piece).finish()
}

fn render(voice: Voice) -> Vec<Frame> {
    Making::voice(voice).finish()
}

//? Work out many sounds at once, as many as there are cores, in the order given.
#[cfg(not(target_arch = "wasm32"))]
pub fn together<T: Sync, R: Send>(of: &[T], make: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut made: Vec<(usize, R)> = std::thread::scope(|s| {
        let work = || {
            let mut mine = Vec::new();
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(one) = of.get(i) else {
                    return mine;
                };
                mine.push((i, make(one)));
            }
        };
        let hands: Vec<_> = (0..cores.min(of.len())).map(|_| s.spawn(work)).collect();
        hands
            .into_iter()
            .flat_map(|h| h.join().expect("a sound could not be made"))
            .collect()
    });
    made.sort_by_key(|(i, _)| *i);
    made.into_iter().map(|(_, r)| r).collect()
}

#[cfg(target_arch = "wasm32")]
pub fn together<T, R>(of: &[T], make: impl Fn(&T) -> R) -> Vec<R> {
    of.iter().map(make).collect()
}

//? The sounds a piece can ask for, many of them shared with other pieces.
pub fn voices_of(p: &Piece) -> Vec<Voice> {
    let mut voices: Vec<Voice> = (0..8).map(|i| p.bell(i)).collect();
    voices.extend(p.bars.map(Voice::Bar));
    voices.extend(p.chords.map(|(bass, _)| Voice::Bow(bass)));
    let tune = p.tune.into_iter().flatten();
    voices.extend(tune.map(|&(_, n, long)| Voice::Tune(p.bars[usize::from(n)], long)));
    voices.push(Voice::Toll(p.toll));
    voices
}

//? Every sound the pieces and the overture can ask for, each once.
pub fn voices() -> Vec<Voice> {
    let mut voices = vec![
        Voice::LowDrum,
        Voice::HighDrum,
        Voice::Anvil(0),
        Voice::Anvil(1),
    ];
    for p in PIECES {
        voices.extend(voices_of(p));
    }
    voices.extend(crate::overture::voices());
    let mut seen = std::collections::HashSet::new();
    voices.retain(|v| seen.insert(*v));
    voices
}

//? Every sound the pieces can ask for, made.
pub fn instruments() -> Vec<(Voice, Vec<Frame>)> {
    together(&voices(), |v| (*v, render(*v)))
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
                Voice::Tune(..) | Voice::Far(..) | Voice::Bow(_)
            ));
        }
        let first = run(&mut score, &mut beat, ONE, 1);
        assert!(first.iter().any(|(_, n)| n.voice == TOWER.bow(0)));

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
        let crowd = Scene {
            workers: 3,
            warden: true,
            ..ONE
        };
        let all = PIECES.iter().flat_map(|p| [(ONE, p), (crowd, p)]);
        for (scene, piece) in all {
            let (mut score, mut beat) = (Score::new(piece), Beat::new(piece.bpm));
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
        assert!(end.iter().any(|(_, n)| n.voice == TOWER.bar(7)));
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

    //? A parry's bell rings over whatever chord is sounding: never a semitone over
    //? its bass. Everything played is in the floor's own scale.
    #[test]
    fn every_piece_keeps_to_its_key() {
        for p in PIECES {
            assert!(crate::beat::ticks_per_step(p.bpm).is_some());
            let scale: Vec<u8> = p.bars.iter().map(|n| n % 12).collect();
            for (bell, _) in p.bells {
                assert!(scale.contains(&(bell % 12)));
            }
            for (bass, root) in p.chords {
                assert_eq!(bass % 12, p.bars[root] % 12, "bass and root differ");
                for (bell, _) in p.bells {
                    let gap = (12 + bell % 12 - bass % 12) % 12;
                    assert!(gap != 1, "{bell} grinds on {bass}");
                }
            }
            for phrase in p.tune {
                assert!(phrase.windows(2).all(|w| w[0].0 < w[1].0));
                assert!(phrase.iter().all(|n| n.0 < PHRASE));
            }
        }
    }

    #[test]
    fn the_hall_has_its_own_sounds_for_everything() {
        let known: Vec<Voice> = instruments().into_iter().map(|(v, _)| v).collect();
        let (mut score, mut beat) = (Score::new(&HALL), Beat::new(HALL.bpm));
        let mut notes = run(&mut score, &mut beat, NOBODY, 600);
        let warden = Scene {
            workers: 3,
            warden: true,
            ..ONE
        };
        for _ in 0..16 {
            score.parried(&beat, 7);
            notes.extend(run(&mut score, &mut beat, warden, 16));
        }
        assert!(notes.iter().all(|(_, n)| known.contains(&n.voice)));
        assert!(notes.iter().any(|(_, n)| n.voice == Voice::Toll(HALL.toll)));
    }
}
