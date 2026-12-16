# Step 15: the founder's pit

Floor 6 and the last fight, start to finish, 2026-12-16. Vivek on the first version: "Very nice." He asked for walls that show wear and for everything to be grander: a larger founder, a larger bell, more scale.

## What came first

A bare test room with one huge bell to ride. Vivek's verdict: everything on it felt fair, but she is far too light to swing a bell that size. So a machine swings it, and her weight only makes it lean. He asked for the whole fight instead of a test of each part.

## The fight

1. **The rim.** He stands at the edge with his back to her and does not hear her come. He swings a bell on a long chain: near, he brings it down; far, it flies to where she was 8 ticks before it lands. Slams run along the floor both ways and can only be jumped. Every blow of a phrase parried opens him. Two blows.
2. **The bell.** He leaps to the crown and a crank wheel starts to swing the bell, once every two bars, higher with each blow he takes. His slams toll it: the toll runs out over the top and throws her off if she is standing there. It does not kill. The way back is the hook: the lip throws her up the side, and from there the crown is in reach. Opened, he loses the rope and slides to the low side. Three blows.
3. **The rope.** He holds on and fights no more. Three blows part the rope. Dying here does not bring the fight back.

Then nothing to press: she hangs on what is left, the bell falls with him on it, rings once, cracks, and the credits follow.

False drops never glint and real blows always do, as on floor 5. No gap between blows is shorter than 27 ticks, and none after a slam is shorter than 45.

## Scale

- The founder is 1.6 times the size of the first version, over three times her height, drawn at full resolution and not stretched. His reach, his chain and the rim grew with him.
- The bell is 1.4 times the size. Her throw off the lip is stronger here than off any other hook and always gives its full height, or the crown would be out of reach.
- Rings of small arched galleries run right round the well, some lit: they are what says how big it is. A crank wheel and its pinion, chains with links as tall as she is, and grit shaken out of the vault by every toll.
- The look took three goes. The first worn walls were noise and rust over everything: "too much towards realism, and misses the charm of other 5 levels". Even blocks and flat arches alone were "too plain and basic". Kept, between the two: clean shapes, wine red so that the bell is the only gold, and a surface on them, with wear that is drawn (bricks gone in steps with rock behind, faces broken off along the joints, a fallen gallery, a parted hoop, thin cracks).
- The bell, its rope, crown and wheels are painted like the tower's bells, dithered, on one sheet (art/great_bell.rs) and turned by the engine (`draw_sprite_turned_layer`), which samples once for every whole pixel, so nothing turned ever leaves the pixel grid.
- SO THAT I MAY HEAR IT, and under it in small letters ONE LAST TIME (Vivek's line; floor 5 does not have it), is cast low on the bell, under the fight's view and clear of his health bar. The ending shows it whole, with him above it, before it cracks.

## Where

- founder.rs (rules and phrases), great_swing.rs (bell, machine, tolls, rope), art/founder.rs, art/pit.rs.
- tools/ldtk/floor6_pit.py made the floor and the shaft down from floor 5.
- JOURNEY_FOUNDER=2 starts him on the bell, 5 on the rope. JOURNEY_BOT=founder plays it; with JOURNEY_HOLD=1 it lets the tolls throw it off.

## Checked

The bot wins from rim to credits in one life, and gets back up after being tolled off.

## Open

- Whether parrying on the tilt feels fair to a person.
- Music and the three new sounds have not been heard by anyone.
- His entrance came with the other bosses': [step 17](17-entrances.md).
