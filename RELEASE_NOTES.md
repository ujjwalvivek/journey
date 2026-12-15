## Journey Engine v1.5.0 - Release Notes

Hit freezes that last the same on every screen, textures made at run time, and the pieces needed to drive and record a game from a script.

### Changed

- `trigger_freeze(n)` now freezes for `n` fixed ticks, not `n` rendered frames. A 5-frame freeze used to last 83 ms at 60 Hz and 35 ms at 144 Hz; it now lasts 5 ticks of the fixed step everywhere. If you tuned freezes on a 60 Hz screen with a 60 Hz tick, nothing changes for you; on faster screens freezes get longer, as they were meant to be.
- Native builds try Vulkan, Metal or DX12 first and fall back to OpenGL, and log the backend they picked. Set `WGPU_BACKEND` (for example `gl` or `vulkan`) to choose one.
- `Key` has two new keys, `Enter` and `F1`. A `match` over `Key` without a wildcard arm needs them added.

### Added

- `Context::create_texture_rgba` and `Context::replace_texture_rgba` make or update a texture from raw RGBA pixels at any time, not only PNGs at startup. `Texture::from_rgba` underneath.
- `Context::request_capture(path)` saves the next presented frame, UI included, as a PNG (native, `image` feature).
- `InputState::set_virtual_action` and `set_virtual_key` press and release actions and keys from code, for scripted play and tests.
- Mouse in game space: `cursor()` gives the cursor in internal-resolution pixels (letterbox removed), `cursor_moved()` and `is_mouse_just_pressed(button)`.

### Fixed

- Closing the window on Wayland no longer segfaults: the app state is dropped while the display connection is still open.
