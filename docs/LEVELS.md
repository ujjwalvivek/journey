# Levels

Accepted 2026-12-15 (ADR D-011). How a level flows and what the five floors are. Builds on D-002 (five continuous levels), D-009 (bell foundry) and D-010 (cast).

## How a floor flows

A floor is one continuous place, about 10 to 15 minutes, made of three kinds of stretch that repeat:

1. **Passage:** movement only, no enemies. Shows the place, ambient sound only (wind, machinery, distant bells). You often see the next fight ahead or below before you reach it.
2. **Fight:** enemies on the floor's beat, 20 to 60 seconds. Crossing it needs the enemies as anchors. The music builds from your parries.
3. **Landing:** a small bell you ring as you pass. That is the checkpoint; no UI. Death puts you back at the last bell at once.

Rules:
- No doors, walls or fades between stretches. They overlap; the camera widens, narrows and leans with the space.
- The game goes down. The camera often looks below you, so the next fight is visible early.
- Floors connect by a fall down a shaft. The next floor loads during the fall; no loading screen.
- Each floor ends with its Warden.
- Each floor has its own tempo and key.

## The five floors

| Floor | Place | Teaches | Enemies | You gain |
| ----- | ----- | ------- | ------- | -------- |
| 1. Bell tower | Open arches, wind, the great bells hanging over the drop | Run, jump, strike, parry; grapple to bells | Ringers | Grapple to staggered enemies (midway) |
| 2. Tuning hall | Rows of bells on lathes, galleries above | Deflecting drops; breaking a Bearer | Ringers, Casters, Bearers | Dash |
| 3. Chain shafts | Deep vertical shafts, chains, drop hammers | Swinging anchors; falling while fighting | Riggers, Ringers | Air dash |
| 4. Furnaces | Molten channels, steam vents, heat haze | Everything at once; two beats layered | All | Down strike off enemies |
| 5. Casting floor | The great bell hanging over the pit | Everything, at the hardest | All, then the floor's Warden | The way down |
| 6. The pit | Under the great bell | The founder | The founder | The end |

The starting move set is smaller than today's; moves unlock as above.

## Open: how levels are made

The art is drawn by code (D-006), so a level source needs to say what is where, not how it looks:

- A grid of materials per cell (bronze plate, brick, timber, stone, chain, molten, empty). The renderer draws each material from rules, its neighbours and a seed, so edges are never straight boxes.
- Entities with properties (an enemy's pattern, a bell's pitch, a landing).
- Decor entities, painted with the level and never solid: GreatBell (a great bell on chains from the ceiling) and Column (a column standing back from the play plane).
- Stretches with camera bounds and the beat.

Two ways to author it:
- **LDtk.** A free level editor: IntGrid layers hold the materials, entity layers hold enemies with fields, and a world holds the floors. It saves as JSON, readable from Rust. No editor to build.
- **Our own text format and the in-game editor.** Extend the ASCII grid with materials and a sidecar file for entities. More work, but all in-house.

Chosen: LDtk (D-011). Claude writes the .ldtk JSON; Vivek can open it in LDtk.

## The founder (sixth fight)

A fight on its own after floor 5, under the great bell. Sketch, to be designed in detail later:

1. **The rim.** The founder fights with a bell on a chain, in long phrases on the foundry's beat. The drop hammers around the pit keep the beat.
2. **The bell.** He climbs onto the great bell and it swings over the pit. The arena moves; you grapple to the bell and to him as it swings.
3. **The rope.** Beaten, he holds on. You cut the rope. The bell falls and rings once (LORE.md).
