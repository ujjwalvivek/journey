# Step 11: the tuning hall

First pass 2026-12-16. Goal: floor 2 as its own place, with the Caster, the Bearer, its own look, tempo and music.

## The Caster

- Sees further than anyone (13 cells, up and down as well), never closes in, and backs away when she is near.
- Tell: the ladle dips into the pot it carries and comes up glowing. About two thirds of a second.
- The drop is lobbed at where she stands and comes down on a 16th note. Moving is enough to be missed; a dash goes through it.
- A parry sends the drop back along the same arc, twice as fast. It staggers the Caster it came from, which also counts as having answered that worker.
- A drop stops at stone and bronze and falls through timber walks. The splash hurts nobody.
- Up close it has nothing: one strike.

## The Bearer

- Walks her down behind a bell held as a shield, plants its feet and drives the bell at her three times.
- From the front her strike is turned, with a clank and a push back.
- Two ways in: answer all three blows, which breaks its stance for two seconds; or get behind it. It does not turn during a phrase and takes 0.4 s to turn otherwise, so a dash through it as it strikes leaves its back bare. A strike then carries her to it, as it does to a staggered worker.
- Broken, it is the heavy anchor: the hook throws her straight up, nearly eleven cells.

Striking the back was not in CAST.md. It is there so the dash she gains on this floor has a use in its fights.

## The Hall Warden

Phrases of four blows where the Tower Warden plays three. No two blows in a phrase are closer than three 16ths: at two, her parry and the freeze of meeting the blow last longer than the gap, and the next one cannot be answered. A test holds every phrase to that.

## The floor

112 x 100 cells, built by tools/ldtk/floor2_hall.py; the .ldtk file is the source now. 9 workers, 5 shrines.

| Part | What |
| ---- | ---- |
| Landing and upper gallery | One Caster at the far end, and room to learn its drops. The only way on |
| Lower gallery | A shrine, the greaves, a gap of 15 cells that only a dash clears, a Ringer and a Caster on the far side. Missing the gap lands on the hall floor |
| Hall floor | A shrine, a Bearer alone, a Ringer |
| Lower hall | A shrine on a ledge, then over to the far deck with a Caster on it. Three ways: the three bells, up off the Bearer on the floor, or the timber steps and a dash |
| The deck and the Warden's ground | A shrine, the Warden, the exit (no shaft yet) |

The greaves cannot be missed, and the deck can be reached with everyone on the floor dead.

## The look

Indoors and by lamplight: yellowed limestone, brick piers and wide arches that open on bench after bench of bells. Racks of small bells going up the scale, a line shaft with wheels and belts, lamps, iron handrails along the galleries. On the floors stand stopped lathes, each with a bell half cut, and bells roped to carts on rails. LDtk has two new decor entities for those, Lathe and Cart.

Each floor now has its own set of colours for stone, edges and light (`Tone` in world.rs), so a new floor is a new set plus its own back wall.

## The music

90 BPM, E minor, a fourth below the tower. Its own walking tune, bass line, chord round and drum parts. After three clean parries the bells ring changes on five bells, each row the one before with neighbours swapped. The drone gives way to the hall's as she falls in.

Each floor's music is a `Piece` in score.rs. Pitches two floors share also share their sound, so the second piece added 15 sounds, not 48.

## Changes

| Where | Change |
| ----- | ------ |
| game/src/molten.rs (new) | Drops: flight, going back, splashes |
| game/src/enemy.rs | `Caster`, `Bearer`, phrase length per enemy, `can_be_struck_from`, `is_open_to` |
| game/src/art/workers.rs (new) | Drawing the Caster and the Bearer |
| game/src/art/hall.rs (new) | The hall's walls, lathes, carts, rails |
| game/src/art/world.rs | `Tone` |
| game/src/score.rs, audio.rs, beat.rs | `Piece`, tempo and drone per floor |
| game/src/foley.rs | Ladle, splash, turned blade |
| game/src/player.rs | `launch` |
| game/examples/poses.rs (new) | A sheet of the workers' poses, without playing |
| game/assets/levels/dev.ldtk | Test_Caster, Test_Bearer |

## Checks

- Tests: the drop comes down where it was aimed and retraces its arc; a Caster does not throw through a gallery; a Bearer's front, back and broken stance; phrases of four; every blow can be answered; both pieces keep to their key and have a sound for every note.
- Played by script: a drop killing her and a drop sent back; a Bearer broken and launched off, struck from behind, and struck from the front; the dash gap with and without the dash; all three ways to the deck; the Hall Warden beaten by parries, through to the ending with its 14 bells; the fall from floor 1.

## From the playtest (2026-12-16)

- The parry holds for 8 ticks (133 ms) instead of 6, and recovers in 12 instead of 14.
- With RUST_LOG=game=debug the game logs every press, blow, parry, death and slow frame, to see why she dies.
- Vivek died 277 times to the Tower Warden and got it down to one last blow. Most of that was over a stream that added about 100 ms; on the monitor the same presses come too early. The fight stays as it is: his call.
- Not taken up: a flash as the parry window opens, and letting a parry pressed during another one expire sooner (it is kept for 330 ms, and once it fired in the way of a good press).

## Not checked

- How the hall's music and the three new sounds sound. Claude cannot listen.
- The floor by hand, from landing to Warden.
- The web build in a browser: it compiles, and paints a floor 28 rows taller before play starts.

## Known gaps

- The Hall Warden still looks like the Tower Warden.
- A descent saved in the blockout carries on, but its shrines have moved.
