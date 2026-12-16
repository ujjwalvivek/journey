# Levels

Accepted 2026-12-15 (ADR D-011). How a level flows and what the five floors are. Builds on D-002 (five continuous levels), D-009 (bell foundry) and D-010 (cast).

## How a floor flows

A floor is one continuous place, about 10 to 15 minutes, made of three kinds of stretch that repeat:

1. **Passage:** movement only, no enemies. Shows the place, ambient sound only (wind, machinery, distant bells). You often see the next fight ahead or below before you reach it.
2. **Fight:** enemies on the floor's beat, 20 to 60 seconds. Crossing it needs the enemies as anchors. The music builds from your parries.
3. **Landing:** a small bell you ring as you pass. That is the checkpoint; no UI. Death puts you back at the last bell at once. Workers come back when she dies or rings a new one; beaten Wardens don't (steps/10).

Rules:
- No doors, walls or fades between stretches. They overlap; the camera widens, narrows and leans with the space.
- The game goes down. The camera often looks below you, so the next fight is visible early.
- Floors connect by a fall down a shaft. The next floor is painted while you play the one above and takes its place in the dark of the shaft; no loading screen (steps/09).
- Each floor ends with its Warden.
- Each floor has its own tempo and key.

## The five floors

| Floor | Place | Teaches | Enemies | You gain |
| ----- | ----- | ------- | ------- | -------- |
| 1. Bell tower | Open arches, wind, the great bells hanging over the drop | Run, jump, strike, parry; grapple to bells | Ringers | Grapple to staggered enemies (midway) |
| 2. Tuning hall | Rows of bells on lathes, galleries above | Deflecting drops; breaking a Bearer | Ringers, Casters, Bearers | Dash |
| 3. Chain shafts | Deep vertical shafts, chains, drop hammers | Swinging anchors; falling while fighting | Riggers, Ringers | Swing |
| 4. Furnaces | Ladles that fill the pits, steam vents, heat haze | Bouncing off what is below her; crossing between pours; mixed groups | All, and the Stoker | Down strike |
| 5. Casting floor | Four galleries down the face of the great bell; ash and sand, no fire | Reading a feint; attacking to open a fight | All, the Moulder, then the Listener | The way down |
| 6. The pit | Under the great bell | The founder | The founder | The end |

The starting move set is smaller than today's; moves unlock as above.

Wardens differ by floor: the tower's plays phrases of three blows, the hall's of four, the shafts' Warden swings on a chain, in runs that grow from three passes to five, and the furnaces' stands in the metal and can only be cracked from above.

## Open: how levels are made

The art is drawn by code (D-006), so a level source needs to say what is where, not how it looks:

- A grid of materials per cell (bronze plate, brick, timber, stone, chain, molten, empty). The renderer draws each material from rules, its neighbours and a seed, so edges are never straight boxes.
- Entities with properties (an enemy's pattern, a bell's pitch, a landing).
- Decor entities, painted with the level and never solid: GreatBell (a great bell on chains from the ceiling) and Column (a column standing back from the play plane), Lathe (a bell on a stopped tuning lathe) and Cart (a bell on a cart, with its rails).
- Stretches with camera bounds and the beat.

Two ways to author it:
- **LDtk.** A free level editor: IntGrid layers hold the materials, entity layers hold enemies with fields, and a world holds the floors. It saves as JSON, readable from Rust. No editor to build.
- **Our own text format and the in-game editor.** Extend the ASCII grid with materials and a sidecar file for entities. More work, but all in-house.

Chosen: LDtk (D-011). Claude writes the .ldtk JSON; Vivek can open it in LDtk.

## The founder (sixth fight)

A fight on its own after floor 5. Built 2026-12-16: [steps/15](steps/15-founder.md).

1. **The rim.** A bell on a long chain, in phrases of three to five, with slams to jump between them.
2. **The bell.** He leaps to the crown and the foundry's machine swings it. The ground tilts, his tolls throw her off, and she hooks her way back up.
3. **The rope.** Beaten, he holds on. She cuts the rope. The bell falls and rings once (LORE.md).

## Entrances: a scene for every boss (agreed and built 2026-12-16, first pass, [steps/17](steps/17-entrances.md))

Vivek: every boss gets a cinematic intro scene. All five Wardens and the founder. How:

- Drawn and played in the game itself, with the same figures, by moving the camera: bars slide in, the view leaves her and goes to him, and comes back as the fight starts. Three to five seconds, seven or eight for the Listener and the founder. His name is stamped in bronze at the end of it. No other words.
- The first time only. Dying and coming back goes straight to the fight; any button skips it.
- Each shows what is his and nothing about how to beat him: the tower's lifts his bell off its hook; the hall's walks in from the far end; the shafts' comes down out of the dark on his chain; the furnaces' rises out of the metal under an empty surface; the Listener plays along a row of forks and turns her way when it hums by itself, before she has made a sound; the founder is winding the great bell up, levering the machine's wheel round until it runs by itself and the bell tolls; he has his back to her and does not turn, because he cannot hear her.
- Her face is not shown in them either.

## Small animals

Built ([steps/22](steps/22-animals.md)). Vivek: small, unintrusive animals around. They make the foundry a place somebody else lives in too.

- They never hurt, block, carry or distract, and nothing is gained from them. They cannot be killed.
- They answer to where she is and to what rings or falls, and go back to what they were at.
- They are dull and small, a third of her height at most, away from where workers stand guard. None of them is blue, and none glows like a tell or a drop of metal.
- Boss rooms have none, but for the pit's moth and the Listener's rats.

| Floor | Animal | Left alone | She comes near | Something rings or falls |
| ----- | ------ | ---------- | -------------- | ------------------------ |
| 1. Bell tower | Pigeons, in threes and fives | Walk, peck | Go up together and land on another beam | The same; a great bell falling clears the whole tower |
| 2. Tuning hall | A mouse by its heap of shavings | Sits, washes, runs a little way | Into the heap | Stops dead, then runs |
| 2. Tuning hall | Moths round a lamp on a post | Circle it | Nothing | Shaken off, and drift back |
| 3. Chain shafts | Bats in a row under the stone | One stretches a wing | Nothing until she is right under them, then down and away | Down and away |
| 4. Furnaces | A cat, soot-coloured, on the ledge where the tower's dented bell is melted | Asleep | Opens one eye, and sleeps on | Nothing |
| 5. Casting floor | Rats and shards of broken moulds | About the place, in and out from under the shards | Run ahead of her and under one | Under the shards |
| 6. The pit | One moth round a lamp | Circles it | Nothing | Leaves when the fight starts |

The rats bolt from her but sit at the Listener's feet. The cat turns up once more in the tower during the credits, whoever was spared. Nothing explains either.

Flies over the slag were dropped: dark specks over metal that kills are noise where the player has to read it.

Each kind gets a page in the book.

## The great bell (floor 1, the Warden's hall)

The bell over the Warden's ground hangs from the vault on two chains, and the chains are grapple points. They can be reached from the floor below, glow when in reach like any anchor. No button prompt is shown: finding out that the bell can be cut down is left to the player. She catches hold of the chain and stands on the yoke until she strikes (cuts it), jumps or drops off. Cut one: the bell swings over and hangs from the other one. Cut that one too and it falls; anything under it when it lands is crushed, the Warden included. It is the second way to beat the Warden, next to three answered phrases. The bell and its chains are simulated: a rigid body on ropes, swinging under its remaining bolt, then landing on its lip, rocking and settling.

## Hangings

Chains hang in the depth of the tower behind the play space, each with something on its end (a hook, a pulley block, a small bell, a counterweight). They sway in the draught. The anchor bells swing on their chains when she grapples past them.

## Outside the windows

The view goes down with her: the city at dusk from the loft, then its feet lost in mist over wooded ridges, an aqueduct, the foundry's chimneys, and runs of molten metal outside the Warden's hall. The windows are narrow, so it is painted in big plain shapes; detailed buildings read as rubble through them.

## Grapple crossings

The hook holds three throws, so no crossing asks for more than three bells between two places to stand. Floor 1's three-bell crossing uses all of them.
