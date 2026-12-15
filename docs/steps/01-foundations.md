# Step 1: foundations

Done 2026-12-15. Goal: the simulation, hitstop and the beat behave the same on every platform and display (ADR D-004).

## What changed

| Where | Change |
| ----- | ------ |
| game/src/config.rs | `SIM_HZ = 60`, the one simulation rate, and `DEFAULT_BPM = 100` until floors set their own |
| game/src/lib.rs, scene.rs | The 30/60 Hz tick-rate option in the debug panel is gone; the game always runs at `SIM_HZ` |
| game/src/beat.rs (new) | `Beat`: steps (16th notes) and beats counted in whole ticks. `GameClock`: the beat plus hitstop |
| game/src/lib.rs | Hitstop goes through `GameClock::hitstop` instead of the engine freeze. Every tick the beat advances; during hitstop gameplay is skipped |
| game/src/lib.rs | The player's timers (jump buffer, coyote time) count gameplay ticks (`play_tick`), so a press during hitstop isn't cut short |
| game/src/player.rs | A jump press is latched until a fixed tick reads it. Before, on a high refresh display, a press on a frame with no fixed step could be dropped for the drop-through check |
| engine/src/time.rs | Engine freeze counts fixed ticks of elapsed time instead of render frames |

## Why the engine changed too

`FixedTime::accumulate` used to count a freeze once per render frame: `trigger_freeze(5)` lasted 83 ms at 60 Hz and 35 ms at 144 Hz. The game no longer uses the engine freeze, but other users of journey-engine do (the portfolio header game, Strata). Now a freeze of N lasts N fixed ticks of wall time on any display. At 60 Hz nothing changes.

This is a behaviour change in a published crate: the next journey-engine release should be 1.5.0 and its notes should say so. Not released yet.

## Tempos

A 16th note is a whole number of ticks only at some tempos. At 60 Hz: 75 BPM (12 ticks), 90 (10), 100 (9), 150 (6), 180 (5). `Beat::new` refuses others in debug builds. Floors pick from these.

## Checks

- `beat::tests::same_ticks_and_beat_at_60_and_144_hz`: three seconds of play with scripted hitstops, driven by the engine's real `FixedTime` at 60 and 144 Hz frames. The sequence of ticks, beat steps and held ticks is identical; only when each tick lands in wall time differs.
- `beat::tests::hitstop_holds_gameplay_not_the_beat`: 5 ticks of hitstop hold gameplay for 5 ticks while the beat keeps counting.
- `time::tests::freeze_lasts_the_same_at_60_and_144_hz` (engine): the engine freeze now lasts the same wall time on both.
- Full workspace: fmt, clippy with warnings as errors, all tests (engine 29, game 62, sequencer 14, sound 27), wasm check. The release build starts and runs.

Not checked by hand: playing on a 144 Hz display. Vivek's screen runs at 60 Hz, where hitstop length is unchanged.

## Left for later

- The move database and enemies still carry tick-rate scaling code from when the rate could change. It is now always 60 and does nothing; it goes when the player and enemies are rebuilt (steps 4 and 5).
- `GameClock` does not reset when a run restarts. It will once floors set their tempo (step 5).
