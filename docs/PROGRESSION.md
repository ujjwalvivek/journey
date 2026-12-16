# Progression: tuning her kit

Agreed 2026-12-16 (ADR D-014). Tuning the four needed moves is built (steps/19-tuning.md); the optional skills and the hidden bells are not. Vivek's idea: the moves become a skill tree, and the player buys them in the order the game needs without ever feeling held back.

## What has to hold

- The levels need four moves: the hook, the dash, the swing and the down strike. Nobody may end up at a pit they cannot cross with a save they cannot mend.
- Harder than Sekiro. Nothing in the tree makes a blow easier to survive: no health, no longer parry, no damage. It gives more to do, not more room for mistakes.
- Killing or sparing decides the ending, and the game never says so. So no point may come from either, or the tree would pick the ending for the player.
- No loot, no numbers over heads, no hand holding.
- No floor is rebuilt for it.

## How it holds them back without saying so

The only gate is the price. Nothing is marked locked, and the whole tree can be seen from the start.

- **Everything costs 3.**
- **The four needed moves each have a point of their own,** and once she has picked it up that move costs 1. It lies exactly where the move used to be handed out, right before it is needed, and once it is picked up she can tune on the spot. A needed move costing 1 from the start would have let her buy the dash on floor 1 in place of the hook; this way the first two purchases really are certain. She can still buy one early for 3, and gets the difference back when she finds its point.
- **Other points:** one for each of the five Wardens, killed or spared alike, and one hidden bell on each of floors 2 to 5. The founder gives none; there is nothing after him.

| Where | Most points she can hold | What she can buy |
| ----- | ------------------------ | ---------------- |
| Floor 1, the hook | 1 | Only the hook |
| Floor 2, the dash | 2 (the tower Warden's and this one) | Only the dash |
| Floor 3, the swing | 4 (two Wardens, floor 2's hidden bell, this one) | The swing, or something else instead |
| Floor 4 on | More | The same choice, with more to choose from |

So the first two purchases are certain. From floor 3 on she can spend the swing's point on something else, and that is her own doing. There are 9 points for the optional skills in one descent, enough for three of the six.

## Getting it wrong

Any shrine lets her undo what she has tuned and spend it again, free, as often as she likes. Dying brings her back to a shrine, so a wrong choice costs a walk and some thought, never a save. The game does not explain this when it happens.

Every place on every floor has to lead to a shrine or a death with nothing but running, jumping and jumping off walls, since any move can be undone. A test plays this out from every spot on the maps (tuning.rs, nowhere_to_be_stuck) and fails if a map change makes a trap. There is none now.

## The tree is a bell

A bell sounds five notes at once, and a tuner brings each to pitch: the hum, the prime, the tierce, the quint and the nominal. The screen is a bell in section with five rings round it; a tuned ring lights. What she cannot afford yet is drawn cold, with its price.

| Ring | What it tunes | Needed |
| ---- | ------------- | ---------------- |
| Tierce | The hook | The hook (floor 1), the swing (floor 3) |
| Quint | The body | The dash (floor 2) |
| Prime | The blade | The down strike (floor 4) |
| Nominal | The parry | |
| Hum | The bells | |

The gear that shows on her comes with the needed moves, as now (CAST.md).

### The six optional skills

Each is a new thing to do with a move she already has. First list, not settled; each has to be tried in a test room before it counts.

| Skill | Ring | What it does |
| ----- | ---- | ------------ |
| Sling | Tierce | Hook a lava ball out of the air and throw it back |
| Reel in | Tierce | Pull a light worker to her instead of going to them |
| Through | Quint | A dash through a blow at the last moment gives itself back |
| Deep strike | Prime | A down strike bounces higher the longer the fall |
| Lift | Nominal | A parry in the air throws her up |
| Return | Hum | A struck bell gives back a throw of the hook |

## Settled

- All three throws of the hook are there from the start. Fewer would mean rebuilding floor 1's crossing.
- Parrying and striking from the rope stay free.
- Old saves: whoever already has a move keeps it as bought.
