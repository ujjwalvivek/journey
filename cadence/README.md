# Cadence

[![journey-sequencer](https://echopoint.ujjwalvivek.com/svg/badges/cargo?crate=journey-sequencer&leftText=journey-sequencer&logo=rust&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://crates.io/crates/journey-sequencer) [![docs](https://echopoint.ujjwalvivek.com/svg/badges/docs?logo=docs&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://docs.journey.ujjwalvivek.com/AUDIO.html) [![license](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=license&rightText=MIT&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/blob/main/LICENSE)

A mathematically driven, zero-allocation procedural sequencing primitive in Rust.

Cadence does not synthesize audio or parse MIDI files. It is a `no_std` state machine that counts audio samples and executes deterministic algorithms (Euclidean rhythms, Markov chains, LFSRs) to trigger events in real-time.

It is designed to sit directly on top of audio synthesis primitives like [Resonance](https://crates.io/crates/journey-sound).

## Architecture

- **Zero Allocation**: No `Vec`, no heap usage. All sequences, transition matrices, and state tracking use `const` generics and fixed-size stack arrays.
- **Sample-Accurate Time**: Time is tracked by counting discrete audio samples (`Transport`), ensuring mathematically zero drift indefinitely.
- **Deterministic Output**: Given the same seed, the LFSR and Markov chains generate the exact same sequences on every platform.
- **Rhythm & Melody**: Implements Bjorklund's algorithm (`EuclideanPattern`) for rhythms and weighted `MarkovChain` states for melodies.

## Integration

Cadence exposes a state machine polled by your audio thread.

```rust
use cadence::{Transport, EuclideanPattern};

let mut transport = Transport::new(44_100, 120.0);
let kick_rhythm = EuclideanPattern::<16>::new(4, 16, 0); // 4-on-the-floor

// Inside your core audio rendering loop
for i in 0..BUFFER_SIZE {
    // Tick the sequencer clock
    if transport.tick() {
        let step = transport.current_step();
        
        // Query the mathematical rulesets
        if kick_rhythm.is_active(step) {
            // Trigger audio patch here
        }
    }
}
```

Deployed alongside Resonance in the Journey Engine Web Build and TUI environments.
