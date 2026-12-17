# Journey Tools

The tools that build, test, record and ship Journey and Strike A Note. Each folder stands on its own, and everything runs from the repo root.

| Folder | What it is | Language |
| ------ | ---------- | -------- |
| [`release`](#release) | The release pipeline, as a terminal UI or headless | Go |
| [`versioning`](#versioning) | Bumps the workspace version in `Cargo.toml` | Go |
| [`audio`](#audio) | The sound engine for the web build, and a terminal synth | Rust |
| [`play`](#play) | Plays the game headless with a script or a bot, and keeps captures | Bash, Python |
| [`teaser`](#teaser) | Records, cuts and exports the teaser | Bash, Python |
| [`ldtk`](#ldtk) | Writes and edits the LDtk levels without the LDtk app | Python |
| [`icon`](#icon) | Draws the game's icon at every size | Python |

## Make targets

```sh
make run               # the game, native, release build
make run-debug         # the game, native, debug build
make release           # release pipeline, terminal UI
make release-dry       # show the plan, run nothing
make release-dirty     # allow a dirty working tree
make release-skip-ci   # don't wait for CI at the end
make release-headless  # no UI, for CI and scripts
make version           # bump the workspace version
make build             # release and version binaries into tools/builds/
make build-all         # the same for Windows, Linux and macOS, x64 and arm64
make clean             # remove tools/builds/
```

## release

The whole release: preflight checks, picking the version, approval mode, the git steps, watching CI, and a summary at the end.

```sh
go -C tools/release run . [flags]
```

| Flag           | Default | What it does                                               |
| -------------- | ------- | ---------------------------------------------------------- |
| `--headless`   | `false` | Run without the terminal UI                                |
| `--version`    | patch   | Version to publish (headless only)                         |
| `--mode`       | `zen`   | `zen` approves every step, `prompt` asks at each one       |
| `--ci-timeout` | `45m`   | How long to wait for the GitHub Actions run                |
| `--dry-run`    | `false` | Show the plan without running anything                     |
| `--skip-ci`    | `false` | Don't watch CI after the pipeline                          |
| `--dirty`      | `false` | Allow a release from a working tree with changes           |

Tests stub every shell command (`stubExecutor` in `testutil_test.go`), so they need no network, git repo or files:

```sh
go -C tools/release test ./... -count=1
```

## versioning

Reads `[workspace.package] version` from the root `Cargo.toml`, asks for major, minor or patch, and writes the new version back.

```sh
go -C tools/versioning run .
go -C tools/versioning test ./... -count=1
```

## audio

A standalone crate on top of [journey-sound](https://crates.io/crates/journey-sound) and [journey-sequencer](https://crates.io/crates/journey-sequencer), with two builds:

- **`resonance-wasm`** (`src/web.rs`): the WebAssembly the web build loads into an `AudioWorkletNode`. `npm run build:resonance` in `web/` builds it into `tools/audio/pkg`.
- **`resonance-cli`** (`src/cli.rs`): a terminal synth and sequencer on `ratatui` and `cpal`.

```sh
cargo run --release --manifest-path tools/audio/Cargo.toml   # the terminal synth
```

## play

Plays the game headless and silent, with a script, a bot or both, for testing levels and fights. Linux only, needs `gamescope`, `bwrap` and `pactl`.

```sh
tools/play/build.sh                             # the game with its bots, in target/play/build
tools/play/script.sh 600 120 300 | tools/play/play.sh NAME 12 JOURNEY_LEVEL_ID=Floor1_BellTower
python3 tools/play/look.py NAME out.png 2 1 120 300   # captures side by side
tools/play/entrances.sh [FLOOR ...]             # the boss entrances, one window each
```

Script lines are those of `game/src/autoplay.rs` (`60 hold MoveRight`, `300 capture c0300`, `600 quit`). Each run writes its log, captures and save to `target/play/NAME`.

## teaser

How the [teaser](https://github.com/ujjwalvivek/journey/blob/main/media/teaser/teaser.mp4) is made, from the game playing itself to the GIF. Same needs as `play`, plus `ffmpeg` and `numpy`.

```sh
tools/teaser/takes.sh            # records every take, about six minutes (play/build.sh first)
python3 tools/teaser/edit.py     # cuts media/teaser/teaser.mp4 to the music
tools/teaser/stills.sh           # the stills in media/teaser/stills and docs/assets/teaser.gif
```

`record.sh` records one take, frame by frame at 640x360, and `fit.py` lines its sound up with its frames.

## ldtk

`ldtk.py` reads, builds and edits LDtk 1.5.3 projects with the standard library alone (Pillow only for previews), and the files still open in LDtk. The other scripts use it:

- `floor*_*.py` build each floor of `game/assets/levels/foundry.ldtk`. The `.ldtk` file is the source after that, so running one again needs `--force` and drops edits to that floor.
- `animals.py` places the small animals on every floor, and can run again any time.
- `test_*.py` build the test rooms in `game/assets/levels/dev.ldtk`.

```sh
python3 tools/ldtk/animals.py
```

## icon

Draws Strike A Note's icon, each size on its own pixel grid, into `web/public` and `packaging/icon`. Needs Pillow.

```sh
python3 tools/icon/make_icon.py
```

## License

MIT. See [LICENSE](LICENSE).
