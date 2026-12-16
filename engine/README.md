# Journey Engine: Crates.io README (@ujjwalvivek/journey-engine)

A cross-platform 2D game engine built with Rust and wGPU.

[![Crates.io](https://img.shields.io/crates/v/journey-engine.svg?style=for-the-badge&logo=rust&logoColor=white&label=crate)](https://crates.io/crates/journey-engine)
[![Docs](https://img.shields.io/badge/docs-journey.ujjwalvivek.com-blue?style=for-the-badge&logo=rust&logoColor=white&label=docs)](https://docs.journey.ujjwalvivek.com)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=for-the-badge&logo=github&logoColor=white&label=license)](LICENSE)

## Features

- **Cross-platform rendering** with wGPU
- **WebAssembly support** with zero dependencies on the game code
- **Generic action-based input** mapping for keyboard, mouse, and gamepad
- **Fixed-timestep physics** with swept AABB collision detection and collision layers
- **Instanced sprite rendering** with spritesheet support and blend modes
- **Atmosphere rendering** with linear sky gradients and chunky Perlin fog
- **Asset-agnostic animation** state machine with frame timing and looping
- **Cross-platform audio** via Kira with music, ambience, SFX, and UI sub-tracks
- **Orthographic camera** with zoom and screen shake
- **Turned sprites** that stay on the pixel grid
- **Frame capture**: one frame as a PNG, or every frame of a run
- **egui integration** for debug UI overlays
- **Optional features** `egui`, `audio` and `image` (all on by default): a web scene that needs none of them builds with `default-features = false`, at less than half the size
- **Web pause** with `engine::set_paused`, so a hidden scene requests no frames
- **Configurable internal resolution** (default 640×360, nearest-neighbor upscale)

## Quick Start

Add `journey-engine` to your `Cargo.toml`:

```toml
[dependencies]
journey-engine = "1.5"
journey-sound = "1.5"
journey-sequencer = "1.5"
```

Implement the `GameApp` trait. This is a whole game, a square you can move with A and D:

```rust
use engine::{Context, FixedTime, GameAction, GameApp, Key, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Left,
    Right,
}

impl GameAction for Action {
    fn count() -> usize {
        2
    }
    fn index(&self) -> usize {
        *self as usize
    }
    fn from_index(i: usize) -> Option<Self> {
        [Self::Left, Self::Right].get(i).copied()
    }
}

struct Square {
    at: Vec2,
}

impl GameApp for Square {
    type Action = Action;

    fn init(ctx: &mut Context<Action>) -> Self {
        let keys = ctx.input.input_map_mut();
        keys.bind_key(Key::A, Action::Left);
        keys.bind_key(Key::D, Action::Right);
        Self { at: Vec2::new(320.0, 180.0) }
    }

    // Sixty times a second, whatever the screen does.
    fn fixed_update(&mut self, ctx: &mut Context<Action>, time: &FixedTime) {
        let held = |a| f32::from(u8::from(ctx.input.is_action_pressed(a)));
        self.at.x += (held(Action::Right) - held(Action::Left)) * 120.0 * time.fixed_dt;
    }

    fn update(&mut self, _ctx: &mut Context<Action>) {}

    fn render(&mut self, ctx: &mut Context<Action>) {
        ctx.draw_rect(self.at, Vec2::splat(16.0), [0.62, 0.80, 1.0, 1.0]);
    }
}

fn main() {
    engine::run::<Square>();
}
```

## Architecture

Games implement the `GameApp` trait to hook into the engine lifecycle:

```bash
init → fixed_update → update → render → ui
```

All mutable state flows through a single `Context<A>` struct where `A` is your game-specific action enum.

## Documentation

- [API Reference](https://docs.journey.ujjwalvivek.com)
- [Engine API Guide](https://github.com/ujjwalvivek/journey/blob/main/docs/src/ENGINE_API.md)
- [Technical Documentation](https://github.com/ujjwalvivek/journey/blob/main/docs/src/TECHNICAL_DOCUMENTATION.md)

## License

MIT License. See [LICENSE](LICENSE) for details.
