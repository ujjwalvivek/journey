# Step 9: floor to floor

First pass 2026-12-15. Goal: finish floor 1, land in floor 2's blockout, quit, continue where you were.

## The way down

Floors are places in one LDtk world, one under the other, joined by a shaft. Floor 2 lies 28 cells below floor 1, and its roof has the same opening at the same x.

1. A bronze hatch covers the shaft in floor 1's last hall. It holds her weight. When the Warden falls, its leaves drop open.
2. She jumps in (or slides down the wall). The dark in the shaft is fixed in the world, so she falls into it; it is not a fade.
3. Once the whole view is in the dark, floor 2 takes floor 1's place. Nothing moves: she, the camera, the shaft walls and the embers are all placed by world position.
4. She lands in the tuning hall, and its name is stamped.

The next floor is painted on a background thread while she is still on the floor above (about 0.7 s of work on marchy), so there is no loading screen and no hitch. The web build has no threads: it paints the next floor when a run starts, which holds the title still for a moment.

## Saving and CONTINUE

- Saved whenever she rings a shrine, picks up a move or enters a floor: the floor, the shrines rung, the moves taken on it. Moves from the floors above come with the floor.
- The title offers CONTINUE first while a descent is under way. It puts her beside the last shrine she rang.
- BEGIN starts from the top. The saved descent is only replaced once she rings floor 1's first shrine.
- FLOORS lists the floors finished and the next one.
- Finishing the last floor there is ends the descent: credits, and CONTINUE goes away.

## Floor 2, the blockout

Replaced in step 11 ([steps/11](11-tuning-hall.md)).

112 x 72 cells, built by tools/ldtk/floor2_blockout.py; the .ldtk file is the source now.

| Part | What |
| ---- | ---- |
| Landing | Under the shaft, with a shrine. Left over the edge |
| Upper gallery | Smooth bronze, one Ringer; off the far end and down the wall |
| Lower gallery | A shrine, the dash, a gap of ten cells to dash over, two Ringers. Missing the gap is the long way |
| Hall floor | Two Ringers among the columns; both ways meet |
| The Warden's ground | A shrine, the Warden, the exit (no shaft yet: it ends the descent) |

It borrows floor 1's enemies, paint and music. Casters, Bearers, the tuning hall's own look and its tempo and key are step 11.

## From the playtest (2026-12-15)

- The dash pickup is drawn as a pair of greaves, steel with bronze knees, with motes rising off it and a glint crossing it now and then. The hook gets the same light.
- The greaves give the dash on the ground and once in the air, until she lands or touches a wall. Floor 3 needs a new move.
- A jump still counts 150 ms after she leaves an edge (it was 100). Two cases used to lose it: leaving slowly, when she caught the side of the ledge as a wall, and dashing off, when the dash used up the time.
- A dash goes through workers and their blows. One that ends inside a body carries on out the far side, or back if a wall is in the way.
- The dash recharges in one second. The hook holds three throws, and each takes two seconds to come back, one at a time. Dying fills both. Their icons sit at the bottom left (UI.md).
- The dash pickup moves with floor 2 as it takes floor 1's place, and the columns reach the stone above them.

## Changes

| Where | Change |
| ----- | ------ |
| game/src/level.rs | `FLOORS`, the hatch, the shaft openings (found from the cells under the exit and in the roof), `dark`, `shift` |
| game/src/art/shaft.rs (new) | The dark, the shaft walls, the hatch |
| game/src/art/world.rs | Painting a floor split from uploading it |
| game/src/lib.rs | `start_run`, `load_floor`, `paint_next`, `descend`, `record_run` |
| game/src/save.rs, screens.rs | The saved descent, CONTINUE, floors list |

`JOURNEY_EMPTY=1` leaves a floor without enemies, for looking around or testing the way down.

## Checks

- Tests: the shafts line up and the dark between two floors is taller than the view; the hatch holds until it opens; a descent survives saving.
- Played by script: the hatch under her weight with the Warden alive, the whole fall with no enemies, the dash gap, floor 2's exit, CONTINUE at floor 2's second shrine.

## Not checked

- The web build in a browser: it compiles, but how long BEGIN holds still there is not measured.
- Floor 2's fights by hand.
