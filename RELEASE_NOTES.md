## Journey Engine v1.6.0 - Release Notes

Gamepads in the browser, a pixel dissolve between scenes, long sounds made a slice at a time, and smaller builds. Strike A Note starts faster on the web, climbs walls more fairly, and has a workshop where a bot plays the benchmark.

### Added

- Gamepads work in the browser, through the Web Gamepad API, with the same bindings as on the desktop.
- `GamepadButton`, the engine's own names for gamepad buttons. `InputState::is_button_pressed` and `is_button_just_pressed` read any of them, bound or not. `set_gamepad_xy_swap` forces X and Y the other way round, or leaves it to the engine.
- `Context::dissolve(seconds)` keeps the last frame and lets the next ones through it pixel by pixel: for a change of level or scene.
- `Context::vsync` turns off waiting for the screen, to measure. A browser always waits.
- `FrameStats` has `update_ms`, `draw_ms` and `sprites`, and `Context::sprites_queued` counts the sprites of the frame so far.
- `journey-sound`: `Mono`, `Drone` and `Placing` make the sounds of `instruments` a slice at a time, so a long one can be made between frames. The functions that make them whole are still there.
- An example that fills the screen with particles: `cargo run -p journey-engine --example stress --release`.

### Fixed

- Web builds fall back to WebGL2 where the browser has no WebGPU.

### What you may have to change

- `InputMap::bind_button` takes `GamepadButton` and no longer gilrs's `Button`. The buttons of a standard pad have the same names.
- `is_gamepad_start_just_pressed()` is gone: use `is_button_just_pressed(GamepadButton::Start)`.
- Only Ogg Vorbis sounds are decoded by default. For others, turn on the engine's `mp3`, `flac` or `wav` feature.
- If you build a `FrameStats` field by field, it has the three new fields above.

### The game

- **Web:** it starts on a click, a key or a gamepad button, and starts sooner: most sounds are made and the floors painted while it already runs.
- **Wall jumps:** a jump pressed just before she catches a wall, or just after she lets go, now counts, and a tap goes as high as a hold.
- **Small bells** sway on the game's clock, so their timing is the same at any frame rate.
- **Settings:** an FPS counter, and gamepad X/Y on every platform.
- **The workshop** (F1 on the title): a bot plays a stretch of each floor as the benchmark, and a room of its own to try how she moves, with a panel for every value.

Downloads: `strike-a-note-windows-x86_64.zip`, `strike-a-note-linux-x86_64.tar.gz` and `strike-a-note-macos.zip`.

- **Windows:** unpack and run `Strike A Note.exe`.
- **Linux:** run `journey`, or `./install.sh` to put it in your menu. `./install.sh --remove` takes it out.
- **macOS:** one app for Apple and Intel Macs. It is not signed by Apple, so macOS blocks it the first time: allow it under System Settings, Privacy & Security.
