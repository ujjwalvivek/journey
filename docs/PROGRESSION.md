# Progression: tuning her kit

Agreed 2026-12-16 (ADR D-014). Tuning the four needed moves is built (steps/19-tuning.md); the three others are in steps/20-skills.md. Vivek's idea: the moves become a skill tree, and the player buys them in the order the game needs without ever feeling held back.

## What has to hold

- The levels need four moves: the hook, the dash, the swing and the down strike. Nobody may end up at a pit they cannot cross with a save they cannot mend.
- Harder than Sekiro. Nothing in the tree makes a blow easier to survive: no health, no longer parry, no damage. It gives more to do, not more room for mistakes.
- Killing or sparing decides the ending, and the game never says so. So no point may come from either, or the tree would pick the ending for the player.
- No loot, no numbers over heads, no hand holding.
- No floor is rebuilt for it.

## How it holds them back without saying so

The only gate is the price. Nothing is marked locked, and the whole tree can be seen from the start.

- **The four needed moves cost 3.**
- **Each of them has a point of its own,** and once she has picked it up that move costs 1. It lies exactly where the move used to be handed out, right before it is needed, and once it is picked up she can tune on the spot. A needed move costing 1 from the start would have let her buy the dash on floor 1 in place of the hook; this way the first purchase is certain. She can still buy one early for 3, and gets the difference back when she finds its point.
- **Other points:** one for each of the five Wardens, killed or spared alike. The founder gives none; there is nothing after him. Hidden bells were planned for more and dropped with the longer list of skills.

| Where | Points so far | What she can buy |
| ----- | ------------- | ---------------- |
| Floor 1, the hook | 1 | Only the hook |
| Floor 2, before the dash | 2 | The sling |
| Floor 2, the dash | 3 | The dash, the sling or the long note |
| Floor 3, the swing | 5 | Any of them |
| Into the pit | 9 | All seven |

The page opens on the move whose point she has just found.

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

### The three skills she does not need

Vivek's choice, 2026-12-16, in place of a first list of six: enough to take the five points the Wardens give, and no more.

| Skill | Ring | Cost | What it does |
| ----- | ---- | ---- | ------------ |
| Through | Quint | 2 | A blow that comes down while she dashes past it gives the dash straight back, and she spins out behind whoever struck it. A strike then cuts back through them, and counts as the answer to that blow |
| The sling | Tierce | 1 | The hook takes flung metal out of the air, whirls it round her head and throws it at whoever flung it. It costs a throw |
| The long note | Hum | 2 | Her only blow from afar, and meant to be too strong. She plants the rod and stands still for a little over a second; let go, a ring of sound runs out in front of her through walls and all. Everyone it passes reels, a Warden as if his whole phrase had been answered, and metal and fire in its way go out. One, and only a shrine gives it back, not during a fight |

- The sling and the swing are nothing without the hook, nor Through without the dash, and the page says so. Undoing the hook or the dash undoes them too.
- The sling is the cheap one because of that: a skill for 1 point that needs nothing could be bought on floor 1 in place of the hook.
- All seven cost 9, which is every point there is, the last of them from the Listener. She goes into the pit with everything or having kept something back.
- Nobody the long note reaches is hurt by it, and it counts as being answered, so whoever is then left alone is spared.

## Settled

- All three throws of the hook are there from the start. Fewer would mean rebuilding floor 1's crossing.
- Parrying and striking from the rope stay free.
- Old saves: whoever already has a move keeps it as bought.
