# Step 8: the score

First pass 2026-12-15. Goal: you play floor 1 with sound on and the fight sounds like a piece of music, not a click track. Checked by tests, measurements and recordings of scripted play; how it sounds is for Vivek to judge, Claude cannot listen.

## What you hear

| When | What |
| ---- | ---- |
| Walking the floor | A low drone on A, and a slow tune on muted strings, quiet and far off: two phrases of eight bars, then a rest where only a far bell sounds |
| A fight starts | The tune stops. It comes back three bars after the fight is over |
| A worker notices her | The bowed bass swells in on the next 16th, with one drum. The first bar starts within two beats |
| One worker | Bass (one chord a bar, eight bars round), bronze bars, a low drum |
| More workers, or clean parries | The bars get busier; a high drum, then anvils |
| Three clean parries in a row | Far bells take up a tune over the top |
| Each parry | Its bell at once, then two echoes in time from either side |
| The Warden | Everything above, and its own bell every second bar |
| The last worker falls | A short phrase falling home to A |
| She dies | The music stops; the drone stays |
| Pause and menus | No notes, the drone sinks |

100 BPM, A minor. Parries ring A, C, D, E and G, which fit every chord in the round, so a parry is never a wrong note.

The drums play around the beat and never mark every one (a test holds them to that), and no enemy waits for the music.

## Changes

| Where | Change |
| ----- | ------ |
| resonance/src/instruments.rs (new) | Bell with a minor or major third, bronze bar, hide drum, anvil, bowed bass, seamless drone, resonant filter, hall reverb. Feature `instruments` |
| game/src/score.rs (new) | The composition: takes the beat and who is fighting, returns notes |
| engine/src/audio.rs | `play_oneshot_at` (loudness and pan), `sound_data_from_stereo_frames` |
| game/src/lib.rs | The score runs on every tick, through hitstop too |
| game/src/screens.rs, save.rs | MUSIC in the settings, 0 to 10, saved |

Parry and menu bells use the new bell and ring in the same hall; menu bells are quieter. C and G bells have a major third, because a minor one clashes with A minor.

Cost: 48 sounds in the score, about 48 MB in memory, about 0.5 s of work at launch on marchy.

To hear it without playing: `cargo run --release -p journey-game --example score -- score.wav`

## Her own sounds

Second pass, after Vivek heard the first: grapple and wall sounds were still the old synth ones, and hit, landing and wall grab were silent files. game/src/foley.rs makes them all from the score's instruments, in the floor's key where they have a pitch.

| Sound | What |
| ----- | ---- |
| Grapple, anchor | The hook bites bronze (A and E), chain runs out |
| Grapple, worker | The same an octave lower, with a thud |
| Wall grab | A knock and grit |
| Wall slide | A scrape on stone that lasts as long as the slide (it used to be one fixed sound) |
| Landing | A soft thud |
| Hit | Drum, struck plate, shards ringing away. The loudest of them |

## Known gaps

- ambient_audio.ogg is still 0.1 s of silence; the drone does its job now. The old files for grapple, wall grab, hit and landing are still in game/assets/audio, unused.
- Load time on the web build has not been measured.
- Tempo and key are floor 1's only; the other floors get theirs when they are built.
