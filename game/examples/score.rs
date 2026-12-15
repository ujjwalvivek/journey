//! Writes the score to a WAV file without running the game:
//! `cargo run --release --example score -- out.wav`
//! `... -- out.wav 2` writes floor 2's.
//! A made-up visit to a floor: quiet, one Ringer, three Ringers, then the Warden.
use game::beat::Beat;
use game::score::{self, Frame, RATE, Scene, Score};
use std::collections::HashMap;

//? Seconds, workers in the fight, Warden there, seconds between parries (0: none).
const VISIT: [(u64, u8, bool, u64); 7] = [
    (46, 0, false, 0),
    (14, 1, false, 2),
    (10, 0, false, 0),
    (20, 3, false, 2),
    (8, 1, false, 3),
    (8, 0, false, 0),
    (24, 1, true, 3),
];

fn mix(into: &mut [Frame], at: usize, sound: &[Frame], gain: f32, pan: f32) {
    //* kira's panning law.
    let left = gain * (1.0 - pan).sqrt();
    let right = gain * (1.0 + pan).sqrt();
    for (o, s) in into.iter_mut().skip(at).zip(sound) {
        o[0] += s[0] * left;
        o[1] += s[1] * right;
    }
}

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("score.wav".into());
    let started = std::time::Instant::now();
    let voices: HashMap<_, _> = score::instruments().into_iter().collect();
    let floor = std::env::args()
        .nth(2)
        .and_then(|f| f.parse::<usize>().ok());
    let piece = score::piece(floor.map(|f| f.saturating_sub(1)));
    let bells = score::parry_bells(piece);
    let drone = score::drone(piece);
    let held: usize = voices.values().map(Vec::len).sum::<usize>() * size_of::<Frame>();
    println!(
        "{} sounds, {} MB, {:?}",
        voices.len(),
        held >> 20,
        started.elapsed()
    );

    let per_tick = RATE as usize / 60;
    let total: u64 = VISIT.iter().map(|v| v.0).sum::<u64>() + 5;
    let mut out = vec![[0.0; 2]; total as usize * RATE as usize];
    let (mut beat, mut score) = (Beat::new(piece.bpm), Score::new(piece));
    let (mut notes, mut drone_gain) = (Vec::new(), 0.4f32);
    let step = u64::from(beat.ticks_per_step());
    let mut tick = 0;
    for (n, (seconds, workers, warden, parries)) in VISIT.into_iter().enumerate() {
        for t in 0..seconds * 60 {
            let scene = Scene {
                workers,
                warden,
                //* Each part ends with someone falling.
                standing: 20 - n as u16,
                she_is_down: false,
            };
            let at = tick * per_tick;
            if parries > 0 && beat.on_step() && t / step % (parries * 60 / step) == 12 {
                let note = [4, 3, 1][(t / step / (parries * 60 / step)) as usize % 3];
                score.parried(&beat, note);
                mix(&mut out, at, &bells[note as usize], 0.9, 0.0);
            }
            score.tick(&beat, scene, &mut notes);
            for note in notes.drain(..) {
                mix(&mut out, at, &voices[&note.voice], note.gain, note.pan);
            }
            drone_gain += (score.drone() - drone_gain) * 0.02;
            for (i, o) in out[at..at + per_tick].iter_mut().enumerate() {
                let d = drone[(at + i) % drone.len()];
                o[0] += d[0] * drone_gain;
                o[1] += d[1] * drone_gain;
            }
            beat.advance();
            tick += 1;
        }
    }

    let peak = out.iter().flatten().fold(0.0f32, |m, s| m.max(s.abs()));
    println!("{} s, peak {peak:.2}", out.len() / RATE as usize);
    let mut bytes = Vec::with_capacity(44 + out.len() * 4);
    let data = out.len() as u32 * 4;
    bytes.extend(b"RIFF");
    bytes.extend((36 + data).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(RATE.to_le_bytes());
    bytes.extend((RATE * 4).to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data.to_le_bytes());
    for s in out.iter().flatten() {
        bytes.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, bytes)
}
