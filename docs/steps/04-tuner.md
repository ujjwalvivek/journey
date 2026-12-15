# Step 4: the tuner drawn in code

First and second pass done 2026-12-15. Goal: the old sprite is gone and every move reads clearly. During the pass Vivek asked for better holding and moving stances and for the tuner to be a woman; both are in.

## How it works

game/src/art/tuner.rs. Every frame:

1. A pose is chosen from the player's state: angles for lean, crouch, both arms (shoulder, elbow), both legs (hip, knee) and the rod. Strikes interpolate through their swing using the move's frame progress.
2. The coat hem and the braid are short verlet chains hanging from the hip and the back of the head. Movement pushes them back, falling lifts them, turning mirrors them so they swing round.
3. The figure is rasterised into a 64 × 64 canvas back to front: back arm and leg, coat (filled polygon with light and shade), belt and hook, front leg, braid, head, front arm, rod with its fork. Then a one-pixel dark outline.
4. The canvas is drawn as merged one-pixel-high rects (about a hundred per frame). No textures change per frame.

| State | Pose |
| ----- | ---- |
| Idle | Ready: feet apart, weight back, arm relaxed with the rod carried low and forward, breathing |
| Run | Low and long stride, rod arm trailing, braid and hem streaming |
| Jump, slingshot | Knees tucked, arms out |
| Fall | Legs loose, arms wide, coat lifting |
| Wall grab, slide | Hand up on the wall, knees pressed in |
| Dash | Hard lean, legs stretched, two faint afterimages in the tuner's blue |
| Strikes | Forward, up and down swings, with a pale arc along the rod tip in the active frames |
| Parry | Rod upright in front, body braced; rings spread from the rod: the strike note |
| Grapple | Arm reaching for the anchor; a thin steel chain from the belt hook |
| Death | Collapse, white flash, fade |

Colours: steel-blue coat (the one cool colour), dark slate hair, pale wraps, dark trousers and boots, pale steel rod. sRGB colours are converted to the renderer's linear colour, so the figure matches the painted world.

## Removed

The sprite sheet is no longer loaded or drawn. game/assets/player/player.png and the sprite animation state (game/src/anim.rs, game/src/assets.rs) are still in the tree but unused for drawing; they go when the player code is rebuilt in step 5.

## Checks

- Tests: every state draws a figure of plausible height; the standing figure stands on its feet.
- Scripted play through idle, run, turn, jump, fall, three strikes, parry, dash, wall and grapple, read as contact sheets cropped around her.

## Second pass (Vivek's notes)

- Forward strike: winds up overhead and behind and sweeps down through the front inside the active frames; the smear fills the sector the rod swept over the last frames, brightest at the edge.
- Wall cling checked in a capture: hand up on the wall, knees in.
- Weight: landing squash scaled by fall speed with dust both ways; a skid (lean back, front foot planted, dust) when she turns at speed.
- Main-character look: deep blue half-cape with a bright edge and its own flutter, high collar, pale trim on the coat, bronze bracer, silver belt forks, brass ear piece, and the rod's fork humming blue at all times.
- Relaxed hold: no right-angle elbow; arm hangs with a slight bend, rod carried low and forward.
- The braid no longer flips upward like an antenna when falling fast.

## Next passes

- Gear that appears with each move unlock (CAST.md).
- The smear is wide; a lighter one may read better at speed.
