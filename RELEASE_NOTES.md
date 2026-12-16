## Journey Engine v1.5.1 - Release Notes

Sound made from modelled bells, bars and strings, sprites turned without leaving the pixel grid, gamepads that read right on Linux, and every frame of a run recorded exactly. Strike A Note, the game built on the engine, now comes as a download for Windows, Linux and macOS.

### Added

- `journey-sound` has an `instruments` feature (off by default, needs `std`): bells with their partials, bronze bars, drums, an anvil, bowed strings, a drone, and a hall to put them in.
- `AudioManager::play_oneshot_at` plays a sound at its own loudness and place from left to right. `sound_data_from_stereo_frames` makes sound data from stereo samples.
- `Context::draw_sprite_turned_layer` turns a sprite by any angle about a point. It is sampled once for every whole pixel, so it stays on the same grid as everything else.
- `Context::camera_zoom` zooms about the middle of the view.
- `RenderLayer::Overlay`, between `Effects` and `Debug`: the painted backs of menus, over the world and under the words.
- `GameApp::app_id` names the window for Linux desktops, which is where Wayland finds its icon.
- `JOURNEY_RECORD=file` writes every frame of a run to a file, one tick to a frame, with the time each was drawn beside it (native, `image` feature).
- `Key` has `Tab`, `Q` and `E`.

### Fixed

- Gamepads are read from their state and not from events alone. Analog triggers work on Linux's Xbox drivers, X and Y are no longer swapped there, and a worn stick no longer drifts (dead zone 0.25).
- A swept box leaving the surface it rests on no longer counts as hitting it.

### What you may have to change

- A `match` over `Key` or `RenderLayer` without a wildcard arm needs the new variants.
- If you build a `sprite::Sprite` field by field, it has a new field, `turn`. `None` is what it was before.

### The game

Downloads are named after the game now: `strike-a-note-windows-x86_64.zip`, `strike-a-note-linux-x86_64.tar.gz` and `strike-a-note-macos.zip`.

- **Windows:** unpack and run `Strike A Note.exe`.
- **Linux:** run `journey`, or `./install.sh` to put it in your menu. `./install.sh --remove` takes it out.
- **macOS:** one app for Apple and Intel Macs. It is not signed by Apple, so macOS blocks it the first time: allow it under System Settings, Privacy & Security.

Six floors and six bosses, from the first shrine to the credits, with the skill tree, the Listener's book and the small animals.
