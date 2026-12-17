# Journey Engine

[![journey-engine](https://echopoint.ujjwalvivek.com/svg/badges/cargo?crate=journey-engine&leftText=journey-engine&logo=rust&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://crates.io/crates/journey-engine) [![docs](https://echopoint.ujjwalvivek.com/svg/badges/docs?logo=docs&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://docs.journey.ujjwalvivek.com) [![release](https://echopoint.ujjwalvivek.com/svg/badges/release?repo=journey&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/releases) [![license](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=license&rightText=MIT&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/blob/main/LICENSE)

A 2D game engine written from scratch in Rust on wgpu. One codebase runs natively on Windows, Linux and macOS, and in the browser as WebAssembly. It is made for precise, fast action games: a fixed 60 Hz simulation, a small pixel-perfect picture scaled up whole, and sound that can be worked out note by note while the game runs.

[![Play it in the browser](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=play&rightText=in%20the%20browser&logo=game&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://journey.ujjwalvivek.com) [![Watch the teaser](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=watch&rightText=the%20teaser&logo=star&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/blob/main/media/teaser/teaser.mp4) [![source](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=source&rightText=github&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey)

<a href="https://github.com/ujjwalvivek/journey/blob/main/media/teaser/teaser.mp4"><img src="https://raw.githubusercontent.com/ujjwalvivek/journey/main/docs/assets/teaser.gif" width="100%" alt="Strike A Note, the game built on the engine"></a>

*Strike A Note, the game the engine is built for and tested by. The picture links to the whole teaser, 75 seconds, with sound.*

## What it does

<img src="https://raw.githubusercontent.com/ujjwalvivek/journey/main/docs/assets/features.png" width="100%" alt="Timing: 60 ticks a second at any frame rate. Rendering: layers and light, hard pixels scaled whole. Textures: from PNGs, or made of raw pixels while it runs. Collision: swept boxes on a grid. Input: keys, mouse, pads, and bots that play. Audio: four tracks, through Kira. Recording: every frame, just as it was drawn. Web: the same game, as WebAssembly.">

Beside what the picture shows:

- Input is mapped to your own action enum, so one action can take a key, a mouse button and a gamepad button.
- Sprites can be turned about a pivot and still land on whole pixels.
- The camera zooms and shakes, and the sky and fog are drawn from a few numbers you set each frame.
- The picture is 640 by 360 unless you say otherwise, scaled up with nearest-neighbour.
- `egui` debug panels, `audio` (Kira) and `image` (PNG loading) are features, all on by default. A web scene that needs none of them builds with `default-features = false`, at less than half the size.
- `engine::set_paused` stops a hidden web scene from asking for frames.

## The crates

<img src="https://raw.githubusercontent.com/ujjwalvivek/journey/main/docs/assets/architecture.png" width="100%" alt="The crates as a stack. The game stands on the engine, resonance and cadence. The engine stands on wgpu, winit, gilrs, kira and egui. Resonance and cadence have no dependencies.">

*Each block stands on what it uses.* The engine knows nothing about any game. Sound is made by [journey-sound](https://crates.io/crates/journey-sound) and sequenced by [journey-sequencer](https://crates.io/crates/journey-sequencer), which work beside it or on their own.

## Make something with it

```toml
[dependencies]
journey-engine = "1.5"
```

A game is a struct that implements `GameApp`. This is a whole one, a square you can move with A and D:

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

Each frame runs `fixed_update` as many times as the clock asks, then `update` and `render`, and `ui` when `egui` is on. Everything the engine holds reaches you through one `Context<A>`, where `A` is your action enum.

To see how many sprites the renderer draws on your machine, run the stress test in its own window: `cargo run -p journey-engine --example stress --release`.

## Learn more

- [Engine API](https://docs.journey.ujjwalvivek.com/ENGINE_API.html): every public part, with examples
- [Technical documentation](https://docs.journey.ujjwalvivek.com/TECHNICAL_DOCUMENTATION.html): how it works inside
- [Procedural audio](https://docs.journey.ujjwalvivek.com/AUDIO.html): journey-sound and journey-sequencer
- [Release notes](https://github.com/ujjwalvivek/journey/blob/main/RELEASE_NOTES.md)

Licensed under [MIT](https://github.com/ujjwalvivek/journey/blob/main/LICENSE).
