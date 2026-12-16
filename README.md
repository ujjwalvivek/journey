# Journey Engine

[![npm](https://echopoint.ujjwalvivek.com/svg/badges/npm?package=journey-engine&leftText=npm&logo=npm&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://www.npmjs.com/package/@ujjwalvivek/journey-engine) [![journey-engine](https://echopoint.ujjwalvivek.com/svg/badges/cargo?crate=journey-engine&leftText=journey-engine&logo=rust&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://crates.io/crates/journey-engine) [![journey-sound](https://echopoint.ujjwalvivek.com/svg/badges/cargo?crate=journey-sound&leftText=journey-sound&logo=rust&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://crates.io/crates/journey-sound) [![journey-sequencer](https://echopoint.ujjwalvivek.com/svg/badges/cargo?crate=journey-sequencer&leftText=journey-sequencer&logo=rust&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://crates.io/crates/journey-sequencer) [![license](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=license&rightText=MIT&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](LICENSE)

A 2D game engine written from scratch in Rust on wgpu. One codebase runs natively on Windows, Linux and macOS, and in the browser as WebAssembly. It is made for precise, fast action games: a fixed 60 Hz simulation, a small pixel-perfect picture scaled up whole, and sound that can be worked out note by note while the game runs.

[![Play it in the browser](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=play&rightText=in%20the%20browser&logo=game&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://journey.ujjwalvivek.com) [![Watch the teaser](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=watch&rightText=the%20teaser&logo=star&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](media/teaser/teaser.mp4) [![docs](https://echopoint.ujjwalvivek.com/svg/badges/docs?logo=docs&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://docs.journey.ujjwalvivek.com) [![release](https://echopoint.ujjwalvivek.com/svg/badges/release?repo=journey&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/releases)

<a href="media/teaser/teaser.mp4"><img src="docs/assets/teaser.gif" width="100%" alt="Strike A Note, the game built on the engine"></a>

*Strike A Note, the game the engine is built for and tested by. The picture links to the whole teaser, 75 seconds, with sound.*

## What it does

| | |
| --- | --- |
| **Timing** | Fixed 60 Hz ticks with interpolation for drawing, so the game plays the same at any frame rate. Freezes for hits are counted in ticks, not frames. |
| **Rendering** | Instanced sprites and rectangles in layers, normal and additive. A fixed internal resolution (640 x 360 unless you say otherwise), letterboxed and scaled with hard pixels. Camera zoom and shake. Skies and fog. |
| **Textures** | From PNGs, or from raw pixels made or changed at any time, which is how a game can draw all its art in code. |
| **Physics** | Boxes with swept collision, collision layers and a spatial grid. No rigid bodies: it is for platformers that have to feel exact. |
| **Input** | Your own actions, bound to keys, mouse buttons and gamepads. Virtual input, so scripts and bots can play. |
| **Audio** | Music, ambience, effects and interface on their own tracks, through Kira. Two crates of our own for making the sound itself (below). |
| **Tools** | egui for debug panels. Any frame saved as a PNG, or every frame of a run recorded exactly, one tick to a frame. |
| **Web** | The same game as WebAssembly. Without egui, audio and image the build is less than half the size. |

## The crates

| Crate | Folder | What it is |
| --- | --- | --- |
| [`journey-engine`](https://crates.io/crates/journey-engine) | `engine/` | The engine. Knows nothing about any game. |
| [`journey-sound`](https://crates.io/crates/journey-sound) | `resonance/` | Sound synthesis: a `no_std` core with no dependencies and no allocation, and modelled bells, bars, drums, strings and halls on top of it. |
| [`journey-sequencer`](https://crates.io/crates/journey-sequencer) | `cadence/` | When notes fall: a sample-accurate clock, Euclidean rhythms, Markov chains. The same seed gives the same music everywhere. |
| `journey-game` | `game/` | Strike A Note. Not published as a crate. |

<img src="docs/assets/architecture.png" width="100%" alt="The crates as a stack. The game stands on the engine, resonance and cadence. The engine stands on wgpu, winit, gilrs, kira and egui. Resonance and cadence have no dependencies.">

*Each block stands on what it uses.*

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

A web scene that needs no panels, sound or PNGs can leave them out with `default-features = false`. The rest is in the [Engine API guide](docs/src/ENGINE_API.md).

## Build this repo

You need [Rust](https://rustup.rs). For the web version also Node.js and [wasm-pack](https://rustwasm.github.io/wasm-pack/); for the release tools, Go and `gh`. On Linux the build needs the ALSA and udev headers (`libasound2-dev libudev-dev` on Debian and Ubuntu).

```bash
git clone --filter=blob:none https://github.com/ujjwalvivek/journey.git
cd journey
cargo run --release -p journey-game
```

The repo holds about 500 MB of film footage. `--filter=blob:none` leaves out its older versions; add `--sparse` and then `git sparse-checkout set --no-cone '/*' '!/media/'` to leave it out altogether.

| To | Run |
| --- | --- |
| Play it, or with debug checks | `make run`, `make run-debug` |
| Run every test | `cargo test --workspace` |
| Serve the web version at localhost:5173 | `npm install` once, then `npm run dev`, in `web/` |
| The same without building the Rust again | `npm run dev:quick` in `web/` |
| See what a release would do | `make release-dry` |

- Use a release build to judge how fast it is; debug builds are much slower.
- The engine prefers Vulkan, Metal or DX12 and falls back to OpenGL. `RUST_LOG=engine=info` says which it took, `WGPU_BACKEND=gl` or `vulkan` picks one.

### Where things are

```text
engine/      the engine
resonance/   sound synthesis
cadence/     sequencing
game/        Strike A Note
web/         the page the web version runs in
packaging/   icons, and what makes a Linux, macOS or Windows download
media/       the teaser: the film, its stills, its music and every take
tools/       releases, levels, bots that play, recording and cutting films
docs/        engine documentation (src/) and the game's design, step by step
```

## Strike A Note

A foundry has cast bells for its city for longer than anyone remembers, and everyone in it has gone deaf. Now it is melting every bell it ever made into one. You are the tuner from the top of the tower, and you go down.

It is a hard action platformer about parrying. A parry rings an enemy's armour and leaves them open, and somebody who is open is also something to swing from. Six floors, six bosses, start to credits. All of its art is drawn in code and its score is played note by note as you fight; there are no sprite sheets.

| | Keyboard and mouse | Gamepad |
| --- | --- | --- |
| Move | A, D or the arrows | D-pad or left stick |
| Jump | Space | A |
| Strike | Left mouse | X |
| Parry | Right mouse | LB |
| Dash | Shift | RT |
| Hook, held to swing | Alt | RB |
| The long note | E | Y |
| Skills, book, floors, settings | Tab | View |

Dash, hook and the long note come on the way down. Gamepads work in the downloaded version, not yet in the browser.

**Download:** [the latest release](https://github.com/ujjwalvivek/journey/releases/latest). From the next release on there is a macOS app too, and an `install.sh` in the Linux archive that puts the game in your menu. The app is not signed by Apple, so macOS will ask you to allow it the first time, under Privacy & Security. Until then the browser has the newest version.

The design is written down as it was made: [the plan](docs/VISION.md), [the decisions](docs/ADR.md), [the levels](docs/LEVELS.md), [the cast](docs/CAST.md) and [every step](docs/steps/).

## Documentation

- [Engine API](docs/src/ENGINE_API.md): every public part, with examples
- [Technical documentation](docs/src/TECHNICAL_DOCUMENTATION.md): how it works inside
- [Procedural audio](docs/src/AUDIO.md): Resonance and Cadence
- [Release notes](RELEASE_NOTES.md)
- [Tools](tools/README.md) and [the teaser's footage](media/README.md)
- [Blog](https://ujjwalvivek.com/blog/)

## Why

To find out what it takes to make the whole thing, from the GPU to the last boss, and to show the work. It is also a living proof of work for a technical program manager. The games that shaped it are Sekiro, Nine Sols, Hollow Knight, Katana Zero and Ghostrunner.

[MIT](LICENSE)
