# Step 3: the world drawn in code

First pass done 2026-12-15, waiting for Vivek's eye. Goal: one floor 1 screenshot he accepts (ADR D-006). He called it one pass to shape over time; the glaring parts he pointed out (bells, chains, the checkpoint, windows and the city) got a second pass the same day.

## How it works

When a floor loads, game/src/art/world.rs paints it once into pixel layers on the CPU, uploads them in 512 px chunks, and draws them each frame with parallax. Nothing comes from a sprite sheet.

| Layer | Parallax | What |
| ----- | -------- | ---- |
| Far | 0.3 | Dusk sky in dithered bands, clouds lit from below, the city in two depths: hazy roofs, then dark houses and bell towers with lit windows and belfries. Seen only through windows |
| Back | 0.82 | The tower's inner wall: big dark blocks, pillars every 200 px, string courses, twin-arched windows (arch stones with a keystone, jambs, centre column, the wall's thickness inside, a sill), great bells on beams, a few chains |
| Light | 0.82, additive | Dusk light falling through each window, dusty and soft; a faint warm glow from the foundry at the bottom |
| Play | 1.0 | The LDtk materials: stone blocks, brick, bronze plates with rivets and patina, timber planks with iron brackets, molten metal. Chipped sides and undersides, tops lit by the sky, deeper rock darker, contact shadows on the wall around every ledge, the whole floor cooler at the top and warmer at the bottom |
| Props | per frame | A bell on a wooden yoke and real chain at every grapple anchor (the targeted one glows in the tuner's blue); a shrine at every checkpoint (bell frame on a plinth, hand bell, blue pull cord, warm light at its foot, motes rising); a warm glow at the exit |
| Particles | per frame | Faint dust, and embers rising from below, more of them deeper down |

Rules the art keeps:
- Background is always darker and flatter than anything you can stand on. A back-wall beam that looked like a floor was the first bug found.
- Pixel art throughout: limited ramps, ordered dithering between steps, dark outlines on objects.
- Every random choice comes from a hash of position and seed, so a floor always looks the same.
- The tuner's blue (CAST.md) is reserved for what the player can use: the grapple highlight, the shrine's cord.

## Engine changes

| Where | Change |
| ----- | ------ |
| engine/src/context.rs | `create_texture_rgba` and `replace_texture_rgba`: textures from raw pixels, any time, not only PNGs at startup. Works without the image feature |
| engine/src/texture.rs | `Texture::from_rgba`; `from_image` uses it |
| engine/src/runtime.rs | Uploads queued textures before each frame |
| engine/src/runtime.rs | Fix: the engine segfaulted on every exit on Wayland (egui's clipboard thread outlived the display connection). The engine state is now dropped in winit's `exiting` hook. Found by scripted play; every exit now returns 0 |

## Game changes

- game/src/art/canvas.rs: pixel canvas, hashing, value noise.
- game/src/art/world.rs: the painter and the per-frame drawing.
- The old boxes-and-lines drawing stays for ASCII levels.
- The camera stops at an LDtk level's left and right edges, not only at 0.
- Scripted play hides the debug panels and the perf HUD, so captures show the game.

## Cost

Painting floor 1 (64 × 112 cells) adds about 0.17 s to a release launch (0.75 s against 0.58 s for the old level). The web build passes; the wasm painting time is not measured yet.

## Not done here

- The tuner, enemies and the grapple line are still the old sprite, blue bars and a cyan dotted line (steps 4 and 5).
- Checkpoints are drawn but do nothing yet (step 7).
- Long empty drops in the blockout show a lot of plain wall (level design, step 7).
- Other floors need their own palettes; the painter has floor 1's built in.
