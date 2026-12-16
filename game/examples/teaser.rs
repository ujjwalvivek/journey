//! The teaser's music (tools/teaser): the title's tune, the tower's fight, a silence for
//! the long note, and the title again. One piece, so that the film is cut to it.
//! `cargo run --release --example teaser -- out.wav`
use game::beat::Beat;
use game::overture::Overture;
use game::score::{self, Frame, RATE, Scene, Score};
use std::collections::HashMap;

//? Seconds. The fight's first bar is at FIGHT, and a bar of it is 2.4.
const FIGHT: f64 = 12.0;
const HUSH: f64 = 57.6;
const ASK: f64 = 64.0;
const TITLE: f64 = 67.0;
const END: f64 = 75.0;
//? Parries that are seen, for the score to answer: when, and which bell.
const PARRIES: [(f64, u8); 12] = [
    (12.0, 4),
    (14.1, 4),
    (14.5, 3),
    (15.2, 2),
    (15.7, 0),
    (20.1, 4),
    (28.9, 3),
    (29.5, 2),
    (30.0, 0),
    (45.7, 2),
    (46.2, 0),
    (52.0, 4),
];

fn mix(into: &mut [Frame], at: f64, sound: &[Frame], gain: f32, pan: f32) {
    let (left, right) = (gain * (1.0 - pan).sqrt(), gain * (1.0 + pan).sqrt());
    let at = (at * f64::from(RATE)) as usize;
    for (o, s) in into.iter_mut().skip(at).zip(sound) {
        o[0] += s[0] * left;
        o[1] += s[1] * right;
    }
}

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("teaser.wav".into());
    let voices: HashMap<_, _> = score::instruments().into_iter().collect();
    let piece = score::piece(None);
    let mut out = vec![[0.0; 2]; (END * f64::from(RATE)) as usize];
    let mut notes = Vec::new();

    //* From the first splash to the first blow, and from the second one on.
    for (from, to, mut tune) in [
        (0.0, FIGHT - 0.7, Overture::default()),
        (TITLE, END, Overture::struck()),
    ] {
        for tick in 0..((to - from) * 60.0) as u32 {
            tune.tick(&mut notes);
            for n in notes.drain(..) {
                let at = from + f64::from(tick) / 60.0;
                mix(&mut out, at, &voices[&n.voice], n.gain, n.pan);
            }
        }
    }
    mix(&mut out, ASK, &voices[&score::Voice::Rod(52)], 0.5, 0.0);

    //* The score takes a beat to come in.
    let start = FIGHT - 0.6;
    let (mut beat, mut fight) = (Beat::new(piece.bpm), Score::new(piece));
    for tick in 0..((HUSH - start) * 60.0) as u32 {
        let at = start + f64::from(tick) / 60.0;
        for (when, bell) in PARRIES {
            if (at - when).abs() < 0.5 / 60.0 {
                fight.parried(&beat, bell);
            }
        }
        let scene = Scene {
            workers: if at < 21.6 { 1 } else { 3 },
            warden: at > 31.2,
            standing: 9,
            she_is_down: false,
        };
        fight.tick(&beat, scene, &mut notes);
        for n in notes.drain(..) {
            mix(&mut out, at, &voices[&n.voice], n.gain * 1.25, n.pan);
        }
        beat.advance();
    }

    //* The drone under all of it, but for the long note and what follows.
    let drone = score::drone(piece);
    let held = [
        (0.0, 0.0),
        (2.0, 0.35),
        (FIGHT, 0.6),
        (HUSH - 0.1, 0.7),
        (HUSH + 0.4, 0.0),
        (ASK, 0.0),
        (TITLE, 0.35),
        (END - 2.5, 0.35),
        (END - 0.2, 0.0),
    ];
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f64 / f64::from(RATE);
        let k = held.windows(2).find(|w| t < w[1].0);
        let gain = k.map_or(0.0, |w| {
            w[0].1 + (w[1].1 - w[0].1) * ((t - w[0].0) / (w[1].0 - w[0].0)) as f32
        });
        let d = drone[i % drone.len()];
        let end = ((END - t) / 1.6).clamp(0.0, 1.0) as f32;
        *o = [(o[0] + d[0] * gain) * end, (o[1] + d[1] * gain) * end];
    }

    let mut bytes = Vec::with_capacity(44 + out.len() * 8);
    let data = out.len() as u32 * 8;
    bytes.extend(b"RIFF");
    bytes.extend((36 + data).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(3u16.to_le_bytes()); //* floats: the edit sets the loudness
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(RATE.to_le_bytes());
    bytes.extend((RATE * 8).to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(32u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data.to_le_bytes());
    out.iter()
        .flatten()
        .for_each(|s| bytes.extend(s.to_le_bytes()));
    std::fs::write(path, bytes)
}
