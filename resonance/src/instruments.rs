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

    fn next(&mut self) -> f32 {
        let now = self.y as f32;
        (self.x, self.y) = (
            self.x * self.c - self.y * self.s,
            self.x * self.s + self.y * self.c,
        );
        now
    }
}

//? Add a decaying sine to `out`. Runs a rotating vector instead of calling sin per sample.
fn ring(out: &mut [f32], rate: u32, p: Partial) {
    if p.freq >= rate as f32 * 0.45 {
        return;
    }
    let w = f64::from(p.freq) * std::f64::consts::TAU / f64::from(rate);
    let k = (-1.0 / (f64::from(p.decay) * f64::from(rate))).exp();
    let (s, c) = w.sin_cos();
    let (mut x, mut y) = (f64::from(p.amp), 0.0f64);
    for o in out.iter_mut() {
        *o += y as f32;
        (x, y) = ((x * c - y * s) * k, (x * s + y * c) * k);
    }
}

//? A struck body from its partials.
pub fn struck(rate: u32, seconds: f32, partials: &[Partial]) -> Vec<f32> {
    let mut out = vec![0.0; frames(seconds, rate)];
    for &p in partials {
        ring(&mut out, rate, p);
    }
    out
}

//? A tuned bell: hum, prime, tierce, quint, nominal and two uppers, each a pair a fraction
//? of a hertz apart so it beats as it rings. `soft` 0 is a hammer, 1 a padded beater.
pub fn bell(rate: u32, freq: f32, seconds: f32, tierce: Tierce, soft: f32) -> Vec<f32> {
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
    let mut out = vec![0.0; frames(seconds, rate)];
    for (ratio, amp, decay) in table {
        for (detune, share) in [(0.0, 0.74), (0.7, 0.26)] {
            ring(
                &mut out,
                rate,
                Partial {
                    freq: freq * ratio + detune,
                    amp: amp * share,
                    decay: decay * long,
                },
            );
        }
    }
    let mut seed = 0x5eed;
    let tick = frames(0.006, rate);
    for (i, s) in out.iter_mut().take(tick).enumerate() {
        *s += noise(&mut seed) * 0.25 * bright * (1.0 - i as f32 / tick as f32);
    }
    out
}

//? A bronze bar under a wrapped mallet: the note, its double octave, and a short knock.
pub fn bar(rate: u32, freq: f32, seconds: f32) -> Vec<f32> {
    let long = (220.0 / freq).powf(0.5);
    let mut out = struck(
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
    let mut seed = 0xba55;
    let mut low = 0.0;
    let knock = frames(0.02, rate);
    for (i, s) in out.iter_mut().take(knock).enumerate() {
        low += (noise(&mut seed) - low) * 0.2;
        *s += low * 0.5 * (1.0 - i as f32 / knock as f32);
    }
    out
}

//? A hide drum: the skin's modes falling a little in pitch, and the slap of the beater.
pub fn drum(rate: u32, freq: f32, seconds: f32, slap: f32) -> Vec<f32> {
    let n = frames(seconds, rate);
    let mut out = vec![0.0; n];
    for (ratio, amp, decay) in [
        (1.0, 1.0, 0.34),
        (1.59, 0.45, 0.16),
        (2.14, 0.25, 0.10),
        (2.65, 0.16, 0.07),
    ] {
        let mut phase = 0.0f32;
        for (i, s) in out.iter_mut().enumerate() {
            let t = i as f32 / rate as f32;
            let f = freq * ratio * (1.0 + 0.35 * (-t / 0.03).exp());
            phase = (phase + f / rate as f32).fract();
            *s += amp * (phase * TAU).sin() * (-t / decay).exp();
        }
    }
    let mut seed = 0xd2a3;
    let mut hit = Filter::default();
    for (i, s) in out.iter_mut().take(frames(0.09, rate)).enumerate() {
        let t = i as f32 / rate as f32;
        *s += hit.low(noise(&mut seed), 900.0, 0.8, rate) * slap * (-t / 0.018).exp();
    }
    out
}

//? A hammer on an anvil, small and tuned: inharmonic, short.
pub fn anvil(rate: u32, freq: f32, seconds: f32) -> Vec<f32> {
    let mut out = struck(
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
    let mut seed = 0xa211;
    let tick = frames(0.004, rate);
    for (i, s) in out.iter_mut().take(tick).enumerate() {
        *s += noise(&mut seed) * 0.3 * (1.0 - i as f32 / tick as f32);
    }
    out
}

//? Bowed strings: harmonics that open as the bow bites, over `attack` seconds, and close as
//? it lifts. `dark` 0 is full, towards 1 muted and far off.
pub fn bowed(rate: u32, freq: f32, seconds: f32, attack: f32, dark: f32) -> Vec<f32> {
    let n = frames(seconds, rate);
    let mut out = vec![0.0; n];
    let release = seconds * 0.45;
    for (voice, detune) in [0.9975f32, 1.0, 1.003].into_iter().enumerate() {
        for h in 1..=14u32 {
            let f = freq * detune * h as f32;
            if f > 2400.0 {
                break;
            }
            let phase = voice as f64 * 0.37 + f64::from(h) * 0.19;
            let mut sine = Spin::new(f64::from(f) / f64::from(rate), phase);
            //* The bow moves slowly: its envelope is worked out every 64 samples and
            //* drawn straight between.
            let bite = |i: usize| {
                let t = i as f32 / rate as f32;
                let env = (t / attack).min(1.0) * ((seconds - t) / release).clamp(0.0, 1.0);
                //* Upper harmonics fade first: the bow easing off.
                env.powf(1.0 + h as f32 * 0.25) / ((h as f32).powf(1.0 + dark) * 3.0)
            };
            for (b, block) in out.chunks_mut(64).enumerate() {
                let (from, to) = (bite(b * 64), bite((b + 1) * 64));
                for (i, s) in block.iter_mut().enumerate() {
                    *s += (from + (to - from) * i as f32 / 64.0) * sine.next();
                }
            }
        }
    }
    out
}

//? An endless bowed drone on the given notes, `seconds` long. Every partial and every swell
//? fits the loop a whole number of times, so the end meets the start exactly.
pub fn drone(rate: u32, notes: &[(f32, f32)], seconds: u32) -> Vec<Frame> {
    let n = (rate * seconds) as usize;
    let mut out = vec![[0.0; 2]; n];
    let mut seed = 0xd20e;
    let fit = |f: f32| f64::from((f * seconds as f32).round().max(1.0)) / n as f64;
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
                let mut sine = Spin::new(step, f64::from(noise(&mut seed)));
                let mut tide = Spin::new(swell, f64::from(noise(&mut seed)));
                let amp = loud / (h as f32).powf(1.35);
                for s in &mut out {
                    s[side] += amp * (0.55 + 0.45 * tide.next()) * sine.next();
                }
            }
        }
    }
    out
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
        const LINES: [f32; 8] = [
            0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.0683, 0.0797,
        ];
        let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let (right, left) = angle.sin_cos();
        let pre = frames(self.predelay, rate);
        let n = dry.len() + pre + frames(self.seconds, rate);

        let mut lines: [Vec<f32>; 8] = LINES.map(|s| vec![0.0; frames(s, rate).max(1)]);
        let keep = LINES.map(|s| 10f32.powf(-3.0 * s / self.seconds));
        let mut at = [0usize; 8];
        let mut dull = [0.0f32; 8];
        //* Lows stay out of the walls, or every drum would turn the room to mud.
        let mut rumble = 0.0f32;
        let lows = (TAU * 220.0 / rate as f32).min(1.0);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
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
                dull[l] += (raw - dull[l]) * (1.0 - self.damping);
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
        trim(&mut out, rate);
        out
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
