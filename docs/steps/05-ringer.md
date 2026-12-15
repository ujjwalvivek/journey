# Step 5: the Ringer and the beat

First pass done 2026-12-15. Goal: you play a fight and it feels like a fight. Verified by scripted play; the sound has not been heard by anyone yet.

## The fight, as built

1. The Ringer notices her (in sight, within 96 px), turns, and walks in until she is within its hammer's reach (24 px).
2. It picks its next strike from its rhythm: a tresillo, 3 strikes over 8 beats (3, 3, 2), offset per Ringer by where it stands so neighbours interleave.
3. Its tell starts exactly one beat before the hit (0.6 s at 100 BPM): the hammer climbs overhead, the body arches, it trembles, a glint on the hammer head at the top. It stops turning in the last 8 ticks: it commits.
4. The blow lands on the beat, with a metal clank (the call).
5. A parry from about 7 to 2 ticks before the hit catches it: the Ringer staggers, its armour rings (bronze circles), and a bell note sounds (the answer). Its note comes from where the strike sits in its pattern, so one Ringer answered cleanly plays a falling phrase (G, E, C).
6. Staggered, its outline turns the tuner's blue: she can grapple to it.
   - Arrive without attacking: she is slung past it, forward and up (the enemy is the path).
   - Attack during or just before the pull (a quarter second): she executes it. Its armour shatters (bronze ring and shards). One less anchor.
7. Otherwise it recovers, rests its hammer for half a beat, and comes again.

While any Ringer is in the fight, a distant drop hammer sounds on every beat. Out of a fight the floor is quiet: on LDtk floors the old music loop no longer plays, only the ambient bed.

## Changes

| Where | Change |
| ----- | ------ |
| game/src/enemy.rs | `EnemyType::Ringer` and its AI (`update_ringer`): states Approach and Ready added; strikes timed from the beat clock; `in_fight` |
| game/src/combat/moves.rs | `MoveDatabase::enemies()`: a hammer's reach on the horizontal strike |
| game/src/art/ringer.rs (new) | The Ringer drawn in code: wrapped head, bronze breastplate, apron, hammer; poses for rest, walk, ready, tell, strike, rest, stagger, death; armour rings; blue outline when targeted |
| game/src/audio.rs | Synthesised sounds: bell notes from real bell partials (hum, prime, minor-third tierce, quint, nominal), the hammer strike, the beat thump. Events `ParryNote`, `Strike`, `Beat` |
| game/src/lib.rs | Beat handed to enemies each tick; strike and beat sounds; parry notes; grapple to a staggered enemy carries her forward instead of bouncing her back; execute window; kill burst redrawn as bronze shards |
| game/src/player.rs | `last_anchor` (skip the anchor just used until landing), `slingshot_dir` (held input picks the side), `last_attack_press` |
| game/src/level.rs | LDtk `Ringer` spawns the new Ringer |
| game/assets/levels/dev.ldtk (new) | Test stretches, kept out of the floors: Test_Ringer |

Removed: the old sprite animation (game/src/anim.rs, game/src/assets.rs, game/assets/player/player.png) and its 35 calls.

## Fixed from step 2's playtest

- Bell chaining: the grapple skipped the anchor just used, and the slingshot follows held input. The three-bell crossing on floor 1 now works end to end in a scripted run.

## Checks

- Test: the Ringer's tell starts exactly one beat before its strike, and the strike lands on a beat (caught an off-by-one: it struck a tick early).
- Tests: bells ring and fade; strike and beat sounds are short and loud enough; the tell raises the hammer overhead.
- Scripted play on dev.ldtk: approach, tell, parry on the beat, stagger, grapple through; and the execute.
- Scripted play on floor 1: the bell crossing.

Run the test stretch: `JOURNEY_LEVEL=game/assets/levels/dev.ldtk JOURNEY_LEVEL_ID=Test_Ringer make run`

## Not checked

- How it sounds. Claude cannot listen; the notes, clank and beat need Vivek's ears, especially the mix between them.
- How the parry timing feels by hand.

## Next

- A creak on the handle at the start of the tell (CAST.md), so the tell is heard as well as seen.
- Tempo and key per floor (LEVELS.md); the clock resets per floor.
- Casters, Bearers, Riggers and Wardens.
