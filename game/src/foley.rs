/**--------------------------------------------------------------------------------
 *!  The sounds of her moving and striking, made from the score's own instruments:
 *?  bronze, chain, hide and stone, in the same hall. Anything with a pitch is in
 *?  the floor's key, so it never argues with the music.
 *--------------------------------------------------------------------------------**/
use crate::score::RATE;
use resonance::instruments::{self as inst, Filter, Frame, Hall, noise};

//? Closer walls than the score's: these happen next to her.
const NEAR: Hall = Hall {
    seconds: 0.9,
    damping: 0.45,
    predelay: 0.008,
};

fn placed(dry: &[f32], wet: f32, peak: f32) -> Vec<Frame> {
    let mut out = NEAR.place(RATE, dry, 0.0, wet);
    inst::normalize(&mut out, peak);
    out
}

fn silence(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * RATE as f32) as usize]
}

//? Lay a sound into another, `at` seconds in.
fn lay(into: &mut [f32], at: f32, sound: &[f32], gain: f32) {
    let from = (at * RATE as f32) as usize;
    for (o, s) in into.iter_mut().skip(from).zip(sound) {
        *o += s * gain;
    }
}

//? Grit and air: noise under a moving low pass, fading over `decay` seconds.
fn grit(seconds: f32, from_hz: f32, to_hz: f32, decay: f32, seed: u32) -> Vec<f32> {
    let mut seed = seed;
    let mut filter = Filter::default();
    let mut out = silence(seconds);
    let n = out.len() as f32;
    for (i, s) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let cutoff = from_hz + (to_hz - from_hz) * i as f32 / n;
        let attack = (t / 0.004).min(1.0);
        *s = filter.low(noise(&mut seed), cutoff, 0.2, RATE) * attack * (-t / decay).exp();
    }
    out
}

//? Links of a chain running out, quick at first and slowing.
fn chain(into: &mut [f32], from: f32, links: u32, gain: f32) {
    let mut seed = 0xc4a1;
    let mut at = from;
    for i in 0..links {
        let part = i as f32 / links as f32;
        let freq = 1480.0 * (1.0 + 0.28 * noise(&mut seed));
        lay(
            into,
            at,
            &inst::anvil(RATE, freq, 0.06),
            gain * (1.0 - 0.7 * part),
        );
        at += 0.016 + 0.018 * part + 0.005 * noise(&mut seed);
    }
}

//? The hook leaves her hand, bites bronze, and the chain runs taut.
pub fn grapple_anchor() -> Vec<Frame> {
    let mut out = silence(0.7);
    lay(&mut out, 0.0, &grit(0.1, 500.0, 2400.0, 0.05, 0x9a11), 0.5);
    lay(&mut out, 0.05, &inst::anvil(RATE, 659.26, 0.4), 0.55);
    lay(&mut out, 0.05, &inst::bar(RATE, 440.0, 0.6), 0.5);
    chain(&mut out, 0.08, 11, 0.16);
    placed(&out, 0.35, 0.36)
}

//? The same hook in a worker's armour: lower, duller, with weight on the end.
pub fn grapple_worker() -> Vec<Frame> {
    let mut out = silence(0.7);
    lay(&mut out, 0.0, &grit(0.1, 500.0, 2000.0, 0.05, 0x9a12), 0.5);
    lay(&mut out, 0.05, &inst::anvil(RATE, 440.0, 0.4), 0.5);
    lay(&mut out, 0.05, &inst::bar(RATE, 220.0, 0.6), 0.45);
    lay(&mut out, 0.05, &inst::drum(RATE, 98.0, 0.3, 0.6), 0.45);
    chain(&mut out, 0.09, 8, 0.14);
    placed(&out, 0.3, 0.38)
}

//? Her hand and boot find the wall.
pub fn wall_grab() -> Vec<Frame> {
    let mut out = silence(0.3);
    lay(&mut out, 0.0, &inst::drum(RATE, 130.0, 0.2, 0.9), 0.35);
    lay(&mut out, 0.0, &grit(0.2, 2600.0, 900.0, 0.04, 0x3a11), 0.8);
    placed(&out, 0.2, 0.26)
}

//? Sliding down stone: a low scrape with loose grains in it. Loops; the last part is
//? faded over the first so the seam can't be heard.
pub fn wall_slide() -> Vec<Frame> {
    const SECONDS: f32 = 1.6;
    const FADE: f32 = 0.3;
    let mut long = silence(SECONDS + FADE);
    let mut seed = 0x51de;
    let (mut body, mut grain_tone) = (Filter::default(), Filter::default());
    let mut drag = 0.5f32;
    let mut grain = 0.0f32;
    for s in &mut long {
        //* The pressure of her hand wanders slowly.
        drag += (0.5 + 0.5 * noise(&mut seed) - drag) * 0.0012;
        if noise(&mut seed) > 0.9985 {
            grain = 0.4 + 0.6 * noise(&mut seed).abs();
        }
        grain *= 0.996;
        let scrape = body.low(noise(&mut seed), 420.0 + 300.0 * drag, 0.35, RATE);
        let grains = grain_tone.low(noise(&mut seed) * grain, 2300.0, 0.3, RATE);
        *s = scrape * (0.5 + drag) + grains * 0.5;
    }
    let fade = (FADE * RATE as f32) as usize;
    let n = long.len() - fade;
    let mut out: Vec<Frame> = (0..n)
        .map(|i| {
            let s = if i < fade {
                //* Equal power: two unrelated stretches of noise keep their loudness.
                let t = i as f32 / fade as f32 * std::f32::consts::FRAC_PI_2;
                long[i] * t.sin() + long[n + i] * t.cos()
            } else {
                long[i]
            };
            [s, s]
        })
        .collect();
    inst::normalize(&mut out, 0.2);
    out
}

//? A handful of pigeons going up: claps of stiff feathers, quick and then further apart.
pub fn wings() -> Vec<Frame> {
    beats(0x3196, 17, 0.052, 1500.0, 0.030, 0.16)
}

//? Bats: the same thing in leather, smaller and faster, and hardly there.
pub fn leather() -> Vec<Frame> {
    beats(0xba75, 26, 0.034, 620.0, 0.022, 0.11)
}

fn beats(
    mut seed: u32,
    count: usize,
    apart: f32,
    bright: f32,
    short: f32,
    peak: f32,
) -> Vec<Frame> {
    let mut out = silence(count as f32 * apart * 1.5 + 0.3);
    let mut at = 0.01;
    for k in 0..count {
        let done = k as f32 / count as f32;
        let mut tone = Filter::default();
        let loud = (1.0 - done).powf(1.3) * (0.6 + 0.4 * noise(&mut seed).abs());
        let from = (at * RATE as f32) as usize;
        for (i, s) in out
            .iter_mut()
            .skip(from)
            .take(RATE as usize / 8)
            .enumerate()
        {
            let t = i as f32 / RATE as f32;
            let env = (t / 0.006).min(1.0) * (-t / short).exp();
            *s += tone.low(noise(&mut seed), bright, 0.4, RATE) * env * loud;
        }
        at += apart * (1.0 + 0.5 * done) * (1.0 + 0.35 * noise(&mut seed));
    }
    placed(&out, 0.45, peak)
}

//? A rat, twice, small and high.
pub fn squeak() -> Vec<Frame> {
    let mut out = silence(0.4);
    for (at, from, to, long) in [(0.0, 2500.0, 3300.0, 0.05), (0.09, 3000.0, 2300.0, 0.07)] {
        let mut phase = 0.0f32;
        let n = (long * RATE as f32) as usize;
        for (i, s) in out
            .iter_mut()
            .skip((at * RATE as f32) as usize)
            .take(n)
            .enumerate()
        {
            let t = i as f32 / n as f32;
            phase = (phase + (from + (to - from) * t) / RATE as f32).fract();
            *s += (phase * std::f32::consts::TAU).sin() * (t * std::f32::consts::PI).sin();
        }
    }
    placed(&out, 0.5, 0.06)
}

//? Boots on the floor: soft, because it happens all the time.
pub fn land() -> Vec<Frame> {
    let mut out = silence(0.35);
    lay(&mut out, 0.0, &inst::drum(RATE, 78.0, 0.3, 0.35), 0.6);
    lay(
        &mut out,
        0.004,
        &grit(0.15, 1500.0, 400.0, 0.035, 0x1a2d),
        0.5,
    );
    placed(&out, 0.15, 0.3)
}

//? Her strike going home: the plate gives, the weight of it, and shards ringing away.
pub fn hit() -> Vec<Frame> {
    let mut out = silence(1.1);
    lay(&mut out, 0.0, &inst::drum(RATE, 73.42, 0.6, 1.0), 0.7);
    lay(&mut out, 0.0, &inst::anvil(RATE, 329.63, 0.5), 0.7);
    lay(&mut out, 0.0, &grit(0.2, 5000.0, 700.0, 0.045, 0x4177), 0.9);
    for (at, freq, gain) in [
        (0.045, 1760.0, 0.20),
        (0.085, 1318.5, 0.17),
        (0.14, 2093.0, 0.12),
        (0.21, 1567.98, 0.09),
        (0.30, 2637.0, 0.06),
    ] {
        lay(&mut out, at, &inst::anvil(RATE, freq, 0.4), gain);
    }
    placed(&out, 0.4, 0.5)
}

//? A ladle flung: iron on the pot's rim and the hot metal leaving it.
pub fn fling() -> Vec<Frame> {
    let mut out = silence(0.7);
    lay(&mut out, 0.0, &inst::anvil(RATE, 587.33, 0.3), 0.3);
    lay(
        &mut out,
        0.02,
        &grit(0.45, 900.0, 3600.0, 0.16, 0x71a3),
        0.9,
    );
    placed(&out, 0.3, 0.26)
}

//? Molten metal on stone: a wet slap, then it spits and cools.
pub fn splash() -> Vec<Frame> {
    let mut out = silence(1.0);
    lay(&mut out, 0.0, &inst::drum(RATE, 110.0, 0.2, 0.7), 0.35);
    lay(&mut out, 0.0, &grit(0.1, 1800.0, 600.0, 0.03, 0x5b1a), 0.8);
    lay(
        &mut out,
        0.02,
        &grit(0.9, 7000.0, 3000.0, 0.22, 0x5b1b),
        0.45,
    );
    placed(&out, 0.25, 0.24)
}

//? A bell cast for a shield turning a blade: the dull clank of one held by the arm.
pub fn turned() -> Vec<Frame> {
    let mut out = silence(0.8);
    lay(&mut out, 0.0, &inst::anvil(RATE, 246.94, 0.35), 0.6);
    lay(&mut out, 0.0, &inst::bar(RATE, 164.81, 0.6), 0.6);
    lay(&mut out, 0.0, &inst::drum(RATE, 98.0, 0.2, 0.9), 0.4);
    placed(&out, 0.3, 0.4)
}

//? A drop hammer landing: the ground takes it first, then the plate rings under it.
pub fn hammer() -> Vec<Frame> {
    let mut out = silence(1.4);
    lay(&mut out, 0.0, &inst::drum(RATE, 41.2, 1.1, 0.9), 0.9);
    lay(&mut out, 0.0, &inst::drum(RATE, 82.41, 0.5, 1.0), 0.5);
    lay(&mut out, 0.005, &inst::anvil(RATE, 164.81, 0.8), 0.35);
    lay(&mut out, 0.0, &grit(0.35, 2600.0, 300.0, 0.08, 0x6a3e), 0.7);
    placed(&out, 0.45, 0.42)
}

//? The founder strikes the great bell under their feet: felt more than heard.
pub fn toll() -> Vec<Frame> {
    let mut out = silence(3.2);
    lay(&mut out, 0.0, &inst::drum(RATE, 36.7, 1.4, 0.8), 0.8);
    lay(
        &mut out,
        0.0,
        &inst::bell(RATE, 65.41, 3.0, inst::Tierce::Minor, 0.6),
        0.7,
    );
    lay(&mut out, 0.0, &inst::anvil(RATE, 130.81, 0.5), 0.25);
    placed(&out, 0.5, 0.42)
}

//? A sound laid up a part at a time, then the near walls put round it a slice at a time,
//? so the web build can spread the longest foley over frames. Made whole it is the same.
//* One layer, laid into the whole.
type Part = Box<dyn FnOnce(&mut [f32])>;

pub struct Layers {
    out: Vec<f32>,
    parts: std::collections::VecDeque<Part>,
    wet: f32,
    peak: f32,
    placing: Option<inst::Placing<Vec<f32>>>,
}

impl Layers {
    fn new(seconds: f32, wet: f32, peak: f32) -> Self {
        Self {
            out: silence(seconds),
            parts: Default::default(),
            wet,
            peak,
            placing: None,
        }
    }

    fn then(&mut self, part: impl FnOnce(&mut [f32]) + 'static) {
        self.parts.push_back(Box::new(part));
    }

    //? Lay `sound()` in at `at` seconds, when its turn comes.
    fn lay(&mut self, at: f32, sound: impl FnOnce() -> Vec<f32> + 'static, gain: f32) {
        self.then(move |out| lay(out, at, &sound(), gain));
    }

    //? Make the next part, or slice of the hall. True once the sound is made.
    pub fn step(&mut self) -> bool {
        if let Some(part) = self.parts.pop_front() {
            part(&mut self.out);
            return false;
        }
        match &mut self.placing {
            None => {
                let dry = std::mem::take(&mut self.out);
                self.placing = Some(inst::Placing::new(NEAR, RATE, dry, 0.0, self.wet));
                false
            }
            Some(placing) => placing.step(),
        }
    }

    pub fn finish(mut self) -> Vec<Frame> {
        while !self.step() {}
        let mut out = self
            .placing
            .take()
            .map(inst::Placing::finish)
            .unwrap_or_default();
        inst::normalize(&mut out, self.peak);
        out
    }
}

//? Its one note, when it lands: every octave of it at once, and the ground giving way.
pub fn great_bell() -> Vec<Frame> {
    great_bell_layers().finish()
}

pub fn great_bell_layers() -> Layers {
    let mut out = Layers::new(9.0, 0.6, 0.85);
    out.lay(0.0, || inst::drum(RATE, 32.7, 2.4, 0.9), 0.9);
    out.lay(0.0, || grit(0.8, 1800.0, 120.0, 0.25, 0x3e11), 0.6);
    for (hz, gain) in [(65.41, 0.9), (130.81, 0.55), (196.0, 0.22), (261.63, 0.2)] {
        out.lay(
            0.0,
            move || inst::bell(RATE, hz, 8.6, inst::Tierce::Minor, 0.7),
            gain,
        );
        //* A hair off itself, so that it beats as it dies.
        let two = move || inst::bell(RATE, hz * 1.0035, 8.6, inst::Tierce::Minor, 0.4);
        out.lay(0.0, two, gain * 0.5);
    }
    out
}

//? The long note let go: the floor drops out from under it, then bronze, then the room.
pub fn boom() -> Vec<Frame> {
    boom_layers().finish()
}

pub fn boom_layers() -> Layers {
    let mut out = Layers::new(3.6, 0.55, 0.92);
    out.then(|out| {
        let mut phase = 0.0f32;
        for (i, s) in out.iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            //* A low tone falling as it goes.
            let hz = 30.0 + 96.0 * (-t * 9.0).exp();
            phase += std::f32::consts::TAU * hz / RATE as f32;
            *s += (phase.sin() * 1.6).tanh() * (-t * 2.1).exp() * 0.9;
        }
    });
    out.lay(0.0, || inst::drum(RATE, 41.2, 1.8, 1.0), 0.9);
    out.lay(0.0, || grit(1.1, 5200.0, 90.0, 0.30, 0x7b21), 0.75);
    out.lay(0.02, || inst::anvil(RATE, 98.0, 0.9), 0.45);
    for (hz, gain) in [(98.0, 0.5), (196.0, 0.34), (293.7, 0.20), (392.0, 0.16)] {
        out.lay(
            0.01,
            move || inst::bell(RATE, hz, 3.3, inst::Tierce::Minor, 0.8),
            gain,
        );
    }
    out
}

//? And the crack going through it.
pub fn crack() -> Vec<Frame> {
    let mut out = silence(1.6);
    for (at, hz) in [(0.0, 246.9), (0.07, 311.1), (0.19, 185.0), (0.42, 146.8)] {
        lay(&mut out, at, &inst::anvil(RATE, hz, 0.3), 0.5);
        lay(
            &mut out,
            at,
            &grit(0.2, 3200.0, 500.0, 0.05, 0x77 + at.to_bits()),
            0.6,
        );
    }
    placed(&out, 0.5, 0.4)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(s: &[Frame]) -> f32 {
        (s.iter().map(|f| f[0] * f[0]).sum::<f32>() / s.len() as f32).sqrt()
    }

    #[test]
    fn none_of_them_is_silent_and_the_hit_is_the_loudest() {
        let start = |s: Vec<Frame>| rms(&s[..RATE as usize / 5]);
        let hit = start(hit());
        for (name, s) in [
            ("anchor", grapple_anchor()),
            ("worker", grapple_worker()),
            ("grab", wall_grab()),
            ("slide", wall_slide()),
            ("land", land()),
            ("fling", fling()),
            ("splash", splash()),
            ("turned", turned()),
            ("hammer", hammer()),
            ("toll", toll()),
            ("crack", crack()),
            ("wings", wings()),
            ("leather", leather()),
        ] {
            let level = start(s);
            assert!(level > 0.01, "{name} is silent");
            assert!(level < hit, "{name} {level} is louder than a hit, {hit}");
        }
    }

    #[test]
    fn the_slide_keeps_its_level_across_the_seam() {
        let s = wall_slide();
        let part = RATE as usize / 5;
        let seam = rms(&s[..part]).max(rms(&s[s.len() - part..]));
        let middle = rms(&s[s.len() / 2..s.len() / 2 + part]);
        assert!((0.5..2.0).contains(&(seam / middle)), "{seam} {middle}");
        let step = |a: Frame, b: Frame| (a[0] - b[0]).abs();
        let biggest = s.windows(2).map(|w| step(w[0], w[1])).fold(0.0, f32::max);
        assert!(step(s[0], s[s.len() - 1]) <= biggest);
    }
}
