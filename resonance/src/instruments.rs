/**--------------------------------------------------------------------------------
 *!  Instruments rendered ahead of time, in stereo floats.
 *?  Struck bells, bars, drums and anvils are sums of decaying partials; the bow and
 *?  the drone are summed harmonics. `Hall` puts them all in one stone room.
 *?  Nothing here runs in an audio callback: render once, play the result.
 *--------------------------------------------------------------------------------**/
use std::f32::consts::TAU;
use std::vec;
use std::vec::Vec;

pub type Frame = [f32; 2];

//? One partial of a struck body: frequency in Hz, loudness, seconds to fall to 1/e.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Partial {
    pub freq: f32,
    pub amp: f32,
    pub decay: f32,
}

//? A bell's third. Church bells carry a minor third above the note, which clashes when the
//? harmony wants a major one; a founder can cast either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tierce {
    Minor,
    Major,
}

//? White noise, -1..=1.
pub fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / 8_388_608.0 - 1.0
}

fn frames(seconds: f32, rate: u32) -> usize {
    (seconds * rate as f32) as usize
}

//? A steady sine that costs four multiplications a sample. f64, so it holds its level and
//? pitch over the seconds a sound lasts.
#[derive(Clone, Copy)]
struct Spin {
    x: f64,
    y: f64,
    s: f64,
    c: f64,
}

impl Spin {
    //? `step` and `phase` in turns.
    fn new(step: f64, phase: f64) -> Self {
        let (s, c) = (step * std::f64::consts::TAU).sin_cos();
        let (y, x) = (phase * std::f64::consts::TAU).sin_cos();
        Self { x, y, s, c }
    }

    #[inline(always)]
    fn next(&mut self) -> f32 {
        let now = self.y as f32;
        (self.x, self.y) = (
            self.x * self.c - self.y * self.s,
            self.x * self.s + self.y * self.c,
        );
        now
    }
}

//? Frames made per slice by the sounds below that can be made a slice at a time, so a
//? caller with no threads can spread one over many frames. A whole number of the bow's
//? 64-sample blocks. A sound made in slices is the same, sample for sample, as one made whole.
pub const SLICE: usize = 4096;

//? One thing a mono sound sums, sample by sample, in the order it was added.
enum Part {
    //? A decaying sine, run as a rotating vector instead of calling sin per sample.
    Ring {
        x: f64,
        y: f64,
        c: f64,
        s: f64,
        k: f64,
    },
    //? One harmonic of a bow: its sine, and the envelope worked out every 64 samples.
    Bow {
        sine: Spin,
        h: u32,
        attack: f32,
        release: f32,
        seconds: f32,
        dark: f32,
    },
    //? One mode of a drum skin, falling a little in pitch.
    Skin {
        phase: f32,
        freq: f32,
        amp: f32,
        decay: f32,
    },
}

//? What goes over the start of a mono sound once its parts are summed.
enum Touch {
    None,
    //? A short burst of noise, fading out: a bell's or an anvil's tick.
    Tick {
        seed: u32,
        len: usize,
        gain: [f32; 2],
    },
    //? Darkened noise: the knock of a mallet on a bar.
    Knock {
        seed: u32,
        low: f32,
        len: usize,
    },
    //? Filtered noise: the slap of a beater on a skin.
    Slap {
        seed: u32,
        filter: Filter,
        len: usize,
        slap: f32,
    },
}

//? A mono sound made a slice at a time: `step` until it says it is done, then `finish`.
pub struct Mono {
    rate: u32,
    out: Vec<f32>,
    at: usize,
    parts: Vec<Part>,
    touch: Touch,
}

impl Mono {
    fn new(rate: u32, len: usize) -> Self {
        Self {
            rate,
            out: vec![0.0; len],
            at: 0,
            parts: Vec::new(),
            touch: Touch::None,
        }
    }

    fn ring(&mut self, p: Partial) {
        let rate = self.rate;
        if p.freq >= rate as f32 * 0.45 {
            return;
        }
        let w = f64::from(p.freq) * std::f64::consts::TAU / f64::from(rate);
        let k = (-1.0 / (f64::from(p.decay) * f64::from(rate))).exp();
        let (s, c) = w.sin_cos();
        self.parts.push(Part::Ring {
            x: f64::from(p.amp),
            y: 0.0,
            c,
            s,
            k,
        });
    }

    //? A struck body from its partials.
    pub fn struck(rate: u32, seconds: f32, partials: &[Partial]) -> Self {
        let mut m = Self::new(rate, frames(seconds, rate));
        for &p in partials {
            m.ring(p);
        }
        m
    }

    //? `bell`, a slice at a time.
    pub fn bell(rate: u32, freq: f32, seconds: f32, tierce: Tierce, soft: f32) -> Self {
        let third = match tierce {
            Tierce::Minor => 1.2,
            Tierce::Major => 1.25,
        };
        let bright = 1.0 - 0.85 * soft.clamp(0.0, 1.0);
        //* Big bells ring longer than small ones.
        let long = (220.0 / freq).powf(0.45);
        let table = [
            (0.5, 0.30, 3.0),
            (1.0, 0.55, 2.0),
            (third, 0.26, 1.5),
            (1.5, 0.16, 1.1),
            (2.0, 0.42 * bright.max(0.35), 0.9),
            (third * 2.0, 0.12 * bright, 0.5),
            (3.0, 0.12 * bright, 0.35),
            (4.0, 0.07 * bright, 0.2),
        ];
        let mut m = Self::new(rate, frames(seconds, rate));
        for (ratio, amp, decay) in table {
            for (detune, share) in [(0.0, 0.74), (0.7, 0.26)] {
                m.ring(Partial {
                    freq: freq * ratio + detune,
                    amp: amp * share,
                    decay: decay * long,
                });
            }
        }
        m.touch = Touch::Tick {
            seed: 0x5eed,
            len: frames(0.006, rate),
            gain: [0.25, bright],
        };
        m
    }

    //? `bar`, a slice at a time.
    pub fn bar(rate: u32, freq: f32, seconds: f32) -> Self {
        let long = (220.0 / freq).powf(0.5);
        let mut m = Self::struck(
            rate,
            seconds,
            &[
                Partial {
                    freq,
                    amp: 0.8,
                    decay: 0.42 * long,
                },
                Partial {
                    freq: freq * 2.0,
                    amp: 0.10,
                    decay: 0.22 * long,
                },
                Partial {
                    freq: freq * 3.98,
                    amp: 0.20,
                    decay: 0.10 * long,
                },
                Partial {
                    freq: freq * 9.1,
                    amp: 0.05,
                    decay: 0.03,
                },
            ],
        );
        m.touch = Touch::Knock {
            seed: 0xba55,
            low: 0.0,
            len: frames(0.02, rate),
        };
        m
    }

    //? `drum`, a slice at a time.
    pub fn drum(rate: u32, freq: f32, seconds: f32, slap: f32) -> Self {
        let mut m = Self::new(rate, frames(seconds, rate));
        for (ratio, amp, decay) in [
            (1.0, 1.0, 0.34),
            (1.59, 0.45, 0.16),
            (2.14, 0.25, 0.10),
            (2.65, 0.16, 0.07),
        ] {
            m.parts.push(Part::Skin {
                phase: 0.0,
                freq: freq * ratio,
                amp,
                decay,
            });
        }
        m.touch = Touch::Slap {
            seed: 0xd2a3,
            filter: Filter::default(),
            len: frames(0.09, rate),
            slap,
        };
        m
    }

    //? `anvil`, a slice at a time.
    pub fn anvil(rate: u32, freq: f32, seconds: f32) -> Self {
        let mut m = Self::struck(
            rate,
            seconds,
            &[
                Partial {
                    freq,
                    amp: 0.5,
                    decay: 0.16,
                },
                Partial {
                    freq: freq * 1.505,
                    amp: 0.22,
                    decay: 0.11,
                },
                Partial {
                    freq: freq * 2.76,
                    amp: 0.30,
                    decay: 0.07,
                },
                Partial {
                    freq: freq * 5.4,
                    amp: 0.12,
                    decay: 0.03,
                },
            ],
        );
        m.touch = Touch::Tick {
            seed: 0xa211,
            len: frames(0.004, rate),
            gain: [0.3, 1.0],
        };
        m
    }

    //? `bowed`, a slice at a time.
    pub fn bowed(rate: u32, freq: f32, seconds: f32, attack: f32, dark: f32) -> Self {
        let mut m = Self::new(rate, frames(seconds, rate));
        let release = seconds * 0.45;
        for (voice, detune) in [0.9975f32, 1.0, 1.003].into_iter().enumerate() {
            for h in 1..=14u32 {
                let f = freq * detune * h as f32;
                if f > 2400.0 {
                    break;
                }
                let phase = voice as f64 * 0.37 + f64::from(h) * 0.19;
                m.parts.push(Part::Bow {
                    sine: Spin::new(f64::from(f) / f64::from(rate), phase),
                    h,
                    attack,
                    release,
                    seconds,
                    dark,
                });
            }
        }
        m
    }

    //? Make the next slice. True once the whole sound is made.
    pub fn step(&mut self) -> bool {
        let (from, to) = (self.at, (self.at + SLICE).min(self.out.len()));
        let rate = self.rate;
        let out = &mut self.out[from..to];
        let mut parts = self.parts.as_mut_slice();
        while let Some((part, rest)) = parts.split_first_mut() {
            parts = rest;
            match part {
                Part::Ring { x, y, c, s, k } => {
                    //* Two rings at once when they come together: twice the work per pass for
                    //* the processor to overlap, and each sample still adds them in order.
                    if let Some(Part::Ring {
                        x: x2,
                        y: y2,
                        c: c2,
                        s: s2,
                        k: k2,
                    }) = parts.first_mut()
                    {
                        let (c1, s1, k1, c2, s2, k2) = (*c, *s, *k, *c2, *s2, *k2);
                        let (mut xa, mut ya, mut xb, mut yb) = (*x, *y, *x2, *y2);
                        for o in out.iter_mut() {
                            *o += ya as f32;
                            *o += yb as f32;
                            (xa, ya) = ((xa * c1 - ya * s1) * k1, (xa * s1 + ya * c1) * k1);
                            (xb, yb) = ((xb * c2 - yb * s2) * k2, (xb * s2 + yb * c2) * k2);
                        }
                        (*x, *y, *x2, *y2) = (xa, ya, xb, yb);
                        parts = &mut parts[1..];
                        continue;
                    }
                    let (c, s, k) = (*c, *s, *k);
                    let (mut x1, mut y1) = (*x, *y);
                    for o in out.iter_mut() {
                        *o += y1 as f32;
                        (x1, y1) = ((x1 * c - y1 * s) * k, (x1 * s + y1 * c) * k);
                    }
                    (*x, *y) = (x1, y1);
                }
                Part::Bow {
                    sine,
                    h,
                    attack,
                    release,
                    seconds,
                    dark,
                } => {
                    //* The bow moves slowly: its envelope is worked out every 64 samples and
                    //* drawn straight between.
                    let one = (*h, *attack, *release, *seconds, *dark);
                    let bite = |(h, attack, release, seconds, dark): (u32, f32, f32, f32, f32),
                                i: usize| {
                        let t = i as f32 / rate as f32;
                        let env = (t / attack).min(1.0) * ((seconds - t) / release).clamp(0.0, 1.0);
                        //* Upper harmonics fade first: the bow easing off.
                        env.powf(1.0 + h as f32 * 0.25) / ((h as f32).powf(1.0 + dark) * 3.0)
                    };
                    let mut spin = *sine;
                    //* Two harmonics at once when they come together, as the rings do.
                    if let Some(Part::Bow {
                        sine: sine2,
                        h,
                        attack,
                        release,
                        seconds,
                        dark,
                    }) = parts.first_mut()
                    {
                        let two = (*h, *attack, *release, *seconds, *dark);
                        let mut spin2 = *sine2;
                        for (b, block) in out.chunks_mut(64).enumerate() {
                            let b = from / 64 + b;
                            let (from, to) = (bite(one, b * 64), bite(one, (b + 1) * 64));
                            let (from2, to2) = (bite(two, b * 64), bite(two, (b + 1) * 64));
                            for (i, s) in block.iter_mut().enumerate() {
                                *s += (from + (to - from) * i as f32 / 64.0) * spin.next();
                                *s += (from2 + (to2 - from2) * i as f32 / 64.0) * spin2.next();
                            }
                        }
                        *sine2 = spin2;
                        *sine = spin;
                        parts = &mut parts[1..];
                        continue;
                    }
                    for (b, block) in out.chunks_mut(64).enumerate() {
                        let b = from / 64 + b;
                        let (from, to) = (bite(one, b * 64), bite(one, (b + 1) * 64));
                        for (i, s) in block.iter_mut().enumerate() {
                            *s += (from + (to - from) * i as f32 / 64.0) * spin.next();
                        }
                    }
                    *sine = spin;
                }
                Part::Skin {
                    phase,
                    freq,
                    amp,
                    decay,
                } => {
                    let (freq, amp, decay) = (*freq, *amp, *decay);
                    let mut ph = *phase;
                    for (i, s) in out.iter_mut().enumerate() {
                        let t = (from + i) as f32 / rate as f32;
                        let f = freq * (1.0 + 0.35 * (-t / 0.03).exp());
                        ph = (ph + f / rate as f32).fract();
                        *s += amp * (ph * TAU).sin() * (-t / decay).exp();
                    }
                    *phase = ph;
                }
            }
        }
        match &mut self.touch {
            Touch::None => {}
            Touch::Tick { seed, len, gain } => {
                for (i, s) in out.iter_mut().enumerate().take(len.saturating_sub(from)) {
                    let i = from + i;
                    *s += noise(seed) * gain[0] * gain[1] * (1.0 - i as f32 / *len as f32);
                }
            }
            Touch::Knock { seed, low, len } => {
                for (i, s) in out.iter_mut().enumerate().take(len.saturating_sub(from)) {
                    let i = from + i;
                    *low += (noise(seed) - *low) * 0.2;
                    *s += *low * 0.5 * (1.0 - i as f32 / *len as f32);
                }
            }
            Touch::Slap {
                seed,
                filter,
                len,
                slap,
            } => {
                for (i, s) in out.iter_mut().enumerate().take(len.saturating_sub(from)) {
                    let t = (from + i) as f32 / rate as f32;
                    *s += filter.low(noise(seed), 900.0, 0.8, rate) * *slap * (-t / 0.018).exp();
                }
            }
        }
        self.at = to;
        self.at >= self.out.len()
    }

    //? Make what is left and hand the sound over.
    pub fn finish(mut self) -> Vec<f32> {
        while !self.step() {}
        self.out
    }
}

//? A struck body from its partials.
pub fn struck(rate: u32, seconds: f32, partials: &[Partial]) -> Vec<f32> {
    Mono::struck(rate, seconds, partials).finish()
}

//? A tuned bell: hum, prime, tierce, quint, nominal and two uppers, each a pair a fraction
//? of a hertz apart so it beats as it rings. `soft` 0 is a hammer, 1 a padded beater.
pub fn bell(rate: u32, freq: f32, seconds: f32, tierce: Tierce, soft: f32) -> Vec<f32> {
    Mono::bell(rate, freq, seconds, tierce, soft).finish()
}

//? A bronze bar under a wrapped mallet: the note, its double octave, and a short knock.
pub fn bar(rate: u32, freq: f32, seconds: f32) -> Vec<f32> {
    Mono::bar(rate, freq, seconds).finish()
}

//? A hide drum: the skin's modes falling a little in pitch, and the slap of the beater.
pub fn drum(rate: u32, freq: f32, seconds: f32, slap: f32) -> Vec<f32> {
    Mono::drum(rate, freq, seconds, slap).finish()
}

//? A hammer on an anvil, small and tuned: inharmonic, short.
pub fn anvil(rate: u32, freq: f32, seconds: f32) -> Vec<f32> {
    Mono::anvil(rate, freq, seconds).finish()
}

//? Bowed strings: harmonics that open as the bow bites, over `attack` seconds, and close as
//? it lifts. `dark` 0 is full, towards 1 muted and far off.
pub fn bowed(rate: u32, freq: f32, seconds: f32, attack: f32, dark: f32) -> Vec<f32> {
    Mono::bowed(rate, freq, seconds, attack, dark).finish()
}

//? An endless drone made a slice at a time: `step` until it says it is done, then `finish`.
pub struct Drone {
    out: Vec<Frame>,
    at: usize,
    //* Which side, how loud, the note's sine and its slow swell.
    parts: Vec<(usize, f32, Spin, Spin)>,
}

impl Drone {
    //? `drone`, a slice at a time.
    pub fn new(rate: u32, notes: &[(f32, f32)], seconds: u32) -> Self {
        let n = (rate * seconds) as usize;
        let mut seed = 0xd20e;
        let fit = |f: f32| f64::from((f * seconds as f32).round().max(1.0)) / n as f64;
        let mut parts = Vec::new();
        for &(freq, loud) in notes {
            for h in 1..=10u32 {
                if freq * h as f32 > 900.0 {
                    break;
                }
                for side in 0..2 {
                    //* A hair apart left and right: wide and slowly beating.
                    let drift = if side == 0 { -0.1 } else { 0.1 };
                    let step = fit(freq * h as f32 + drift);
                    let swell = f64::from(1 + (noise(&mut seed).abs() * 3.0) as u32) / n as f64;
                    let sine = Spin::new(step, f64::from(noise(&mut seed)));
                    let tide = Spin::new(swell, f64::from(noise(&mut seed)));
                    let amp = loud / (h as f32).powf(1.35);
                    parts.push((side, amp, sine, tide));
                }
            }
        }
        Self {
            out: vec![[0.0; 2]; n],
            at: 0,
            parts,
        }
    }

    //? Make the next slice. True once the whole drone is made.
    pub fn step(&mut self) -> bool {
        let to = (self.at + SLICE).min(self.out.len());
        let out = &mut self.out[self.at..to];
        let mut parts = self.parts.as_mut_slice();
        while let Some(((side, amp, sine, tide), rest)) = parts.split_first_mut() {
            parts = rest;
            //* Left and right of one partial come together: one pass makes both.
            if let (0, Some((1, amp2, sine2, tide2))) = (*side, parts.first_mut()) {
                let (a, mut sn, mut td) = (*amp, *sine, *tide);
                let (b, mut sn2, mut td2) = (*amp2, *sine2, *tide2);
                for s in out.iter_mut() {
                    s[0] += a * (0.55 + 0.45 * td.next()) * sn.next();
                    s[1] += b * (0.55 + 0.45 * td2.next()) * sn2.next();
                }
                (*sine, *tide, *sine2, *tide2) = (sn, td, sn2, td2);
                parts = &mut parts[1..];
            } else if *side == 0 {
                swell::<0>(out, *amp, sine, tide);
            } else {
                swell::<1>(out, *amp, sine, tide);
            }
        }
        self.at = to;
        self.at >= self.out.len()
    }

    pub fn finish(mut self) -> Vec<Frame> {
        while !self.step() {}
        self.out
    }
}

//? One side of one drone partial over `out`. The side is fixed at compile time, which
//? makes the loop about a third faster than indexing the frame at run time.
fn swell<const SIDE: usize>(out: &mut [Frame], amp: f32, sine: &mut Spin, tide: &mut Spin) {
    let (mut sn, mut td) = (*sine, *tide);
    for s in out.iter_mut() {
        s[SIDE] += amp * (0.55 + 0.45 * td.next()) * sn.next();
    }
    (*sine, *tide) = (sn, td);
}

//? An endless bowed drone on the given notes, `seconds` long. Every partial and every swell
//? fits the loop a whole number of times, so the end meets the start exactly.
pub fn drone(rate: u32, notes: &[(f32, f32)], seconds: u32) -> Vec<Frame> {
    Drone::new(rate, notes, seconds).finish()
}

//? A state-variable filter: a low pass that can ring at its corner.
#[derive(Debug, Clone, Copy, Default)]
pub struct Filter {
    a: f32,
    b: f32,
}

impl Filter {
    //? `resonance` 0 is flat, towards 1 it rings.
    pub fn low(&mut self, input: f32, cutoff: f32, resonance: f32, rate: u32) -> f32 {
        let g = (std::f32::consts::PI * (cutoff / rate as f32).min(0.45)).tan();
        let k = 2.0 - 1.9 * resonance.clamp(0.0, 1.0);
        let v = (self.a + g * (input - self.b)) / (1.0 + g * (g + k));
        let low = self.b + g * v;
        self.a = 2.0 * v - self.a;
        self.b = 2.0 * low - self.b;
        low
    }
}

//? A stone hall: eight delay lines feeding each other, losing their highs on every pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hall {
    //* Seconds for the tail to fall by 60 dB.
    pub seconds: f32,
    //* 0 keeps the highs, towards 1 the walls swallow them.
    pub damping: f32,
    //* Seconds before the first wall answers.
    pub predelay: f32,
}

impl Hall {
    //? Place a mono sound in the hall: `pan` -1 left to 1 right, `wet` how far away it is.
    //? The result runs on until its tail is inaudible.
    pub fn place(&self, rate: u32, dry: &[f32], pan: f32, wet: f32) -> Vec<Frame> {
        Placing::new(*self, rate, dry, pan, wet).finish()
    }
}

const LINES: [f32; 8] = [
    0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.0683, 0.0797,
];

//? A sound being placed in the hall a slice at a time: `step` until it says it is done,
//? then `finish`. `D` is the dry sound, owned or borrowed.
pub struct Placing<D> {
    dry: D,
    rate: u32,
    damping: f32,
    left: f32,
    right: f32,
    wet: f32,
    pre: usize,
    n: usize,
    lines: [Vec<f32>; 8],
    keep: [f32; 8],
    at: [usize; 8],
    dull: [f32; 8],
    //* Lows stay out of the walls, or every drum would turn the room to mud.
    rumble: f32,
    lows: f32,
    out: Vec<Frame>,
    done: bool,
}

impl<D: AsRef<[f32]>> Placing<D> {
    pub fn new(hall: Hall, rate: u32, dry: D, pan: f32, wet: f32) -> Self {
        let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let (right, left) = angle.sin_cos();
        let pre = frames(hall.predelay, rate);
        let n = dry.as_ref().len() + pre + frames(hall.seconds, rate);
        Self {
            dry,
            rate,
            damping: hall.damping,
            left,
            right,
            wet,
            pre,
            n,
            lines: LINES.map(|s| vec![0.0; frames(s, rate).max(1)]),
            keep: LINES.map(|s| 10f32.powf(-3.0 * s / hall.seconds)),
            at: [0usize; 8],
            dull: [0.0f32; 8],
            rumble: 0.0,
            lows: (TAU * 220.0 / rate as f32).min(1.0),
            out: Vec::with_capacity(n),
            done: false,
        }
    }

    //? Place the next slice. True once the tail has rung out and been trimmed.
    pub fn step(&mut self) -> bool {
        if self.done {
            return true;
        }
        let dry = self.dry.as_ref();
        let (wet, left, right) = (self.wet, self.left, self.right);
        let (pre, lows, damping, keep) = (self.pre, self.lows, self.damping, self.keep);
        //* Worked on as locals, so they stay in registers.
        let mut lines = std::mem::take(&mut self.lines);
        let (mut at, mut dull, mut rumble) = (self.at, self.dull, self.rumble);
        let mut out = std::mem::take(&mut self.out);
        let from = out.len();
        for i in from..(from + SLICE).min(self.n) {
            let direct = dry.get(i).copied().unwrap_or(0.0);
            let input = i
                .checked_sub(pre)
                .and_then(|j| dry.get(j))
                .copied()
                .unwrap_or(0.0);
            rumble += (input - rumble) * lows;
            let input = input - rumble;
            let mut taps = [0.0f32; 8];
            for l in 0..8 {
                let raw = lines[l][at[l]];
                dull[l] += (raw - dull[l]) * (1.0 - damping);
                taps[l] = dull[l] * keep[l];
            }
            //* Householder mix: every line hears all the others, and no energy is made.
            let sum = taps.iter().sum::<f32>() * 0.25;
            for l in 0..8 {
                lines[l][at[l]] = input * 0.35 + taps[l] - sum;
                at[l] = (at[l] + 1) % lines[l].len();
            }
            let echo_l = taps[0] - taps[2] + taps[4] - taps[6];
            let echo_r = taps[1] - taps[3] + taps[5] - taps[7];
            out.push([
                direct * left * (1.0 - wet * 0.5) + echo_l * wet,
                direct * right * (1.0 - wet * 0.5) + echo_r * wet,
            ]);
        }
        (self.lines, self.at, self.dull, self.rumble, self.out) = (lines, at, dull, rumble, out);
        if self.out.len() < self.n {
            return false;
        }
        //* The dry sound and the delay lines are no longer needed.
        self.lines = Default::default();
        trim(&mut self.out, self.rate);
        self.done = true;
        true
    }

    pub fn finish(mut self) -> Vec<Frame> {
        while !self.step() {}
        self.out
    }
}

//? Cut a tail once it is 60 dB under the peak, with a short fade to silence.
fn trim(out: &mut Vec<Frame>, rate: u32) {
    let level = |f: &Frame| f[0].abs().max(f[1].abs());
    let floor = out.iter().map(level).fold(0.0, f32::max) * 0.001;
    let end = out
        .iter()
        .rposition(|f| level(f) > floor)
        .map_or(0, |i| i + 1);
    out.truncate(end);
    let fade = frames(0.05, rate).min(end);
    for (i, f) in out.iter_mut().rev().take(fade).enumerate() {
        let g = i as f32 / fade as f32;
        f[0] *= g;
        f[1] *= g;
    }
}

//? Scale so the loudest sample sits at `peak`.
pub fn normalize(out: &mut [Frame], peak: f32) {
    let max = out
        .iter()
        .fold(0.0f32, |m, f| m.max(f[0].abs()).max(f[1].abs()));
    if max > 1e-6 {
        for f in out {
            f[0] *= peak / max;
            f[1] *= peak / max;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44_100;

    //? How much of `freq` is in the sound (a single-bin Fourier transform).
    fn level_at(s: &[f32], freq: f32) -> f32 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, &v) in s.iter().enumerate() {
            let a = std::f64::consts::TAU * f64::from(freq) * i as f64 / f64::from(RATE);
            re += f64::from(v) * a.cos();
            im += f64::from(v) * a.sin();
        }
        (re.hypot(im) / s.len() as f64) as f32
    }

    #[test]
    fn a_bells_third_is_the_one_asked_for() {
        let minor = bell(RATE, 440.0, 1.0, Tierce::Minor, 0.0);
        let major = bell(RATE, 440.0, 1.0, Tierce::Major, 0.0);
        assert!(level_at(&minor, 528.0) > 5.0 * level_at(&minor, 550.0));
        assert!(level_at(&major, 550.0) > 5.0 * level_at(&major, 528.0));
    }

    #[test]
    fn struck_things_fade() {
        for s in [
            bell(RATE, 220.0, 3.0, Tierce::Minor, 0.5),
            bar(RATE, 220.0, 1.5),
            drum(RATE, 60.0, 1.2, 0.5),
            anvil(RATE, 1760.0, 0.6),
        ] {
            let peak = |r: &[f32]| r.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak(&s[s.len() - 2000..]) < peak(&s[..8000]) * 0.4);
        }
    }

    #[test]
    fn the_drone_loops_without_a_step() {
        let d = drone(RATE, &[(55.0, 1.0), (82.5, 0.5)], 4);
        let biggest = d
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).abs())
            .fold(0.0f32, f32::max);
        let seam = (d[0][0] - d[d.len() - 1][0]).abs();
        assert!(
            seam <= biggest * 1.05,
            "seam {seam}, biggest step {biggest}"
        );
    }

    #[test]
    fn the_hall_rings_on_and_dies_away() {
        let hall = Hall {
            seconds: 2.0,
            damping: 0.3,
            predelay: 0.02,
        };
        let out = hall.place(RATE, &anvil(RATE, 880.0, 0.3), 0.0, 0.6);
        let secs = out.len() as f32 / RATE as f32;
        assert!(secs > 0.8 && secs < 2.4, "{secs} s");
        assert!(out.iter().all(|f| f[0].is_finite() && f[0].abs() < 4.0));
        assert!(out[out.len() - 1][0].abs() < 1e-3);
    }

    #[test]
    fn the_filter_takes_the_highs() {
        let mut f = Filter::default();
        let hi: Vec<f32> = (0..4410)
            .map(|i| {
                f.low(
                    (i as f32 * 6000.0 * TAU / RATE as f32).sin(),
                    300.0,
                    0.0,
                    RATE,
                )
            })
            .collect();
        assert!(hi[1000..].iter().all(|v| v.abs() < 0.02));
    }
}
