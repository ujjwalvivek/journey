<!-- markdownlint-disable MD013 -->

# Journey MVP1 → MVP2 Report

Baseline: `dc7d07c` (`v1.4.1`, Nov 19 2026). MVP2 tip: `07618ed` (64 commits, `dc7d07c..07618ed`).

## Code and repo growth

| Metric                |        MVP1 |                         MVP2 |             Change |
| --------------------- | ----------: | ---------------------------: | -----------------: |
| Tracked files         |         179 |                          474 |               +295 |
| Tracked tree size     |   26.38 MiB |                   516.77 MiB | +490.4 MiB (19.6×) |
| Media directory       |           — |        128 files, 479.63 MiB | 92.8% of MVP2 tree |
| Docs                  |    5.59 MiB |                    13.53 MiB |              +142% |
| Game assets (tracked) |   19.67 MiB |                    20.99 MiB |              +6.7% |
| Rust lines (files)    | 20,107 (59) |                 60,348 (129) |            +200.1% |
| `game/src`            |      10,369 |                       48,870 |              +371% |
| `engine/src`          |       5,827 |                        6,658 |             +14.3% |
| `resonance`           |       1,632 |                        2,126 |             +30.3% |
| `cadence`             |         943 |                          943 |                  0 |
| `#[test]` in `src/`   |          84 |                          259 |               3.1× |
| `#[test]` everywhere  |         127 |                          302 |               2.4× |
| Cargo tests passing   |         125 |                          300 |     2.4×, 0 failed |
| Entire git diff       |           — | 349 files, +186,166 / −1,744 |                  — |

Notes:

- The JSON line total is 141,187, dominated by LDtk levels: `dev.ldtk` 51,030 lines and `foundry.ldtk` 87,849 lines (+138,879 added lines in those two files).
- Per area: `game/src` 79 files +39,771/−1,270; tools 24 files +2,289; docs 66 files +2,401; engine 12 files +979; examples +398; web +39/−89.
- Largest tracked files are teaser media: `media/teaser/takes/fw.mkv` 75.5 MB, `media/teaser/teaser.mp4` 59.5 MB.

## Native builds

Same toolchain: rustc/cargo 1.100.0, 24 cores, fresh release target directories.

| Metric                      |                     MVP1 |                     MVP2 | Change |
| --------------------------- | -----------------------: | -----------------------: | -----: |
| Native build (fresh target) |                  27.69 s |                  31.58 s |   +14% |
| Release binary              | 22,671,120 B (21.62 MiB) | 25,521,568 B (24.34 MiB) | +12.6% |
| text (`size`)               |             15,945,261 B |             18,513,989 B | +16.1% |
| `.data`                     |              1,054,912 B |              1,084,208 B |  +2.8% |
| `.bss`                      |                  9,404 B |                  8,316 B | −11.6% |
| Clippy `-D warnings`        |                    clean |                    clean |      — |
| Tests                       |               125 passed |               300 passed |   2.4× |

The text row is the text column of `size`, which counts code and read-only data together.

## Web payload

Fresh target builds, pinned `wasm-pack 0.15.1`.

| Metric                    |                 MVP1 shipped |          MVP1 + WebGL¹ |                          MVP2 |
| ------------------------- | ---------------------------: | ---------------------: | ----------------------------: |
| Web build (fresh target)  |                      29.07 s |                      — |                       55.66 s |
| game wasm-pack step       |                      24.14 s |                      — |                       50.75 s |
| `game_bg.wasm` raw        |       4,440,324 B (4.23 MiB) | 7,107,881 B (6.78 MiB) |        9,065,987 B (8.65 MiB) |
| `game_bg.wasm` gzip -9    |                  2,188,688 B |            3,118,847 B |                   3,507,303 B |
| `game_bg.wasm` brotli -11 |                  1,774,309 B |            2,418,848 B |                   2,689,161 B |
| `game.js` glue            | 95,822 B pkg / 58,501 B dist |      — / 92,867 B dist | 145,346 B pkg / 92,867 B dist |
| `resonance_wasm_bg.wasm`  |                     98,677 B |               98,677 B |                      98,677 B |
| Full `dist/` raw          |       4,693,558 B (4.48 MiB) | 7,395,481 B (7.05 MiB) |        9,306,178 B (8.88 MiB) |
| Full `dist/` gzip -9      |                  2,333,945 B |            3,267,927 B |                   3,606,323 B |
| Full `dist/` brotli -11   |                  1,904,805 B |            2,553,884 B |                   2,774,429 B |

¹ MVP1 with the wasm `webgl` feature added, built from a temporary copy. It was never released.

Notes:

- As shipped, MVP1's wasm is half the size of MVP2's (+104%), but it cannot start on WebGL2-only browsers.
- Compared on the same WebGL backend: wasm +27.6% raw / +12.5% gzip for `game_bg.wasm`; full dist gzip +10.4%; brotli +8.6%.
- MVP2 also adds icon files (12 dist files vs 9).

## Web performance

Cold fresh Zen 1.25.1b profile, headless, viewport 1172×752, WebGL2; 3 runs each, medians. `wasm` instantiate is measured through wrapped `WebAssembly.instantiateStreaming`.

| Metric                              |                                     MVP1 shipped |             MVP1 + WebGL |                        MVP2 |
| ----------------------------------- | -----------------------------------------------: | -----------------------: | --------------------------: |
| Result                              |                                **Fails at init** |                    Ready |                       Ready |
| Console error                       | `Failed to create surface. WebGPU not available` |                     none |                        none |
| Canvas present                      |                               86 ms (then panic) |                   497 ms |                    6,104 ms |
| First frame (`journey:first-frame`) |                                            never |                   568 ms |                    6,162 ms |
| Ready (`body.ready`)                |                                            never |                   980 ms |                    6,582 ms |
| WASM instantiate                    |                                            22 ms |                    24 ms |                       29 ms |
| WASM linear memory                  |                              3.8 MB before panic | 32,768,000 B (31.25 MiB) |   411,893,760 B (392.8 MiB) |
| rAF avg frame                       |                      — (16.6 ms on stuck canvas) |                 20.20 ms |                    21.51 ms |
| rAF p50 / p95                       |                                                — |         17.06 / 33.16 ms |            17.06 / 34.10 ms |
| Frames >33 ms / 6 s                 |                                                — |                       13 |                          17 |
| Zen process tree PSS                |                                                — |  743,071 KiB (725.7 MiB) | 1,097,740 KiB (1,071.9 MiB) |
| Zen process tree RSS                |                                                — |            1,701,104 KiB |               2,058,516 KiB |

Key observation: MVP2 takes ~6.0 s between “Initializing Engine” and “Preparing world” (MVP1: ~0.45 s). `AudioAssets::load()` in `game/src/audio.rs` renders the menu loop, gameplay loop, foley, parry bells, drones, all score instruments and bell samples during `init`. `score::together` parallelizes this on native but is serial on `wasm32`; wasm memory grows from 31 MiB to 393 MiB. This matches the timing plateau and memory jump; I did not isolate it with a profiler build.

## Native performance

Headless gamescope 1080p60 + null Pulse sink, release binaries, 3 runs each.

| Metric                         |                    MVP1 |                    MVP2 |  Change |
| ------------------------------ | ----------------------: | ----------------------: | ------: |
| Launch → first presented frame |                  0.87 s |                  2.11 s | +1.24 s |
| Idle CPU, % of one core        |                   4.05% |                  13.63% |    3.4× |
| CPU seconds / 10 s             |                  0.41 s |                  1.36 s |    3.4× |
| Approx CPU per 60 Hz frame     |                 0.68 ms |                 2.27 ms |    3.4× |
| Avg PSS                        | 220,419 KiB (215.3 MiB) | 577,036 KiB (563.5 MiB) | +161.8% |
| Avg RSS                        | 301,365 KiB (294.3 MiB) | 624,039 KiB (609.4 MiB) | +107.1% |

Key observation: The native PSS jump (+348 MiB) mirrors the web WASM memory jump (+362 MiB), pointing at retained synthesized audio buffers. Startup difference includes MVP2's larger foundry level plus audio synthesis; native parallelization keeps it at ~2.1 s rather than web's ~6 s.

## Findings and takeaways

1. **Web startup and memory are the real regression** (startup fixed by #6, see below). 0.57 s → 6.16 s to first frame and 31 MiB → 393 MiB WASM memory, with Zen PSS up ~346 MiB. The cause is almost certainly the synchronous single-threaded `AudioAssets::load()` synthesis on wasm. Deferring audio, chunking/slicing it across tasks, pre-rendering assets at build time, or lazily rendering address this directly.
2. **Holding every rendered sound resident is costly on both targets.** Native idle PSS is +348 MiB even though rendering is parallelized there. Rendering on demand or caching fewer full-length buffers would improve both web and native footprint.
3. **Payload:** as-shipped MVP1→MVP2 is a 2× web bundle (+104% wasm) but that overstates regression because shipped MVP1 lacked WebGL. Same-backend comparison is +27.6% wasm raw, +10.4% full dist gzip, +8.6% brotli.
4. **Native binary grew modestly:** +12.6% file, +16.1% text. CPU per frame is 3.4× higher (4.05% → 13.63% of one core) though still far below one core at 60 fps; the bigger concern is low-end/web CPU.
5. **Repo weight is media.** 479.63 MiB of media is 92.8% of the MVP2 tree; game assets and source are comparatively small. If clone size matters, teaser media belongs outside the main tree or in LFS.
6. **Code and tests scaled healthily:** Rust lines 3×, `game/src` 4.7×, tests 2.4× (125→300 passing), clippy clean, no build warnings. JSON line count is mostly the two large LDtk levels.
7. **MVP1's shipped web build was broken on WebGL2-only browsers**; `07618ed` already fixes that and is included in the MVP2 tip.

## After the fixes (#5 and #6)

Measured on Dec 17 2026: `main` at `d084a46`, #5 at `00126d3`, #6 at `fe50e2d`. This is another machine from the tables above: Linux, 4 cores, no GPU (Mesa llvmpipe in Firefox, SwiftShader in Chromium), Firefox 162 and Chromium 158, viewport 1172×752. Times run from the key press at the boot gate; 3 runs each, medians. Compare the columns with each other, not with the Zen table.

- **#5:** `[profile.release]` with full LTO and one codegen unit; kira decodes Ogg Vorbis only.
- **#6:** boot makes only the splash's sounds. The rest are made a few milliseconds of each frame, and floors are painted a piece at a time between frames. Native builds are unchanged: they still make everything at load, on threads.

| Metric                              |        main |          #5 |          #6 |
| ----------------------------------- | ----------: | ----------: | ----------: |
| First frame, Firefox                |    8,913 ms |    9,302 ms |      821 ms |
| First frame, Chromium               |    9,024 ms |    8,906 ms |    1,054 ms |
| Ready (`body.ready`), Firefox       |    9,316 ms |    9,706 ms |    1,223 ms |
| `game_bg.wasm` raw                  | 9,057,149 B | 8,223,574 B | 8,262,194 B |
| `game_bg.wasm` brotli -11           | 2,689,171 B | 2,537,607 B | 2,548,416 B |
| WASM memory at first frame, Firefox |    411.9 MB |    411.6 MB |    281.6 MB |
| WASM memory 45 s in, Firefox        |    411.9 MB |    411.6 MB |    353.0 MB |
| Splash frames p50 / p95, Firefox    |  34 / 51 ms |  34 / 51 ms |  51 / 68 ms |

On the same machine, MVP1 + WebGL (which has no boot gate) reaches its first frame 0.87 s (Firefox) and 1.13 s (Chromium) after page load, so #6 brings startup back to about MVP1's.

Notes:

- Begin and Continue no longer stop to paint a floor; #6 measured 465 to 813 ms stops before it.
- While the splash and title play, frames carry the background work (at least 12 ms a frame on the splash, 8 ms on the title). Here that makes splash frames about 50% slower. Check it on a GPU and on 120 Hz screens.
- #5's change to startup is within noise; its gain is the smaller download.
- Memory once every sound is made is still about 353 MB on the web, and native memory is unchanged. Going lower means a lower sample rate or making only the sounds of nearby floors.
- Chromium renders at about 4 frames a second here, so its frame times are left out; by 45 s, #6 in Chromium had made sounds up to 332 MB of the 353.
- From #5 on, the silent placeholder sounds (WAV data in `.ogg` files) fail to decode and log `probe reach EOF`. Nothing audible is lost.
