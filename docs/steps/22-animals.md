# Step 22: the small animals

As set out in [LEVELS](../LEVELS.md).

## How it works

- **Placing.** An Animal in the level file, with a kind. Perch and Hole are places and not animals: where the floor's pigeons can land (in the air it gets a beam out of the nearest wall), and where what runs can hide. tools/ldtk/animals.py holds the whole list; change it and run it again.
- **Flying.** Pigeons and bats find a way through the open cells before they set off, clear of the stone, and follow it loosely. So they can be placed anywhere and never fly through a floor. Pigeons pick the nearest free perch that is well away from her. Bats go down and off to the side, to a place high over any floor, and circle there until it has been quiet for nine seconds.
- **What they hear.** Parries, shrines, tolls, the long note, the great bell, and hammers where they fall. The shrine she wakes at counts, so what is near it is in hiding when she comes back.
- **Sounds.** Wings, smaller leather wings for the bats, and a squeak. All quiet.

## Where

animals.rs: how they live. art/animals.rs: how they look, with the beams, heaps, shards and lamps. A first shelter for the rats, half a mould as an arch, was "very big and odd on the floor". art/tower.rs: the cat in the credits. foley.rs: `wings`, `leather`, `squeak`.

## Test room

Test_Animals in dev.ldtk has all of them in one walk, with a shrine and a drop hammer to startle them and a Ringer at the end (tools/ldtk/test_animals.py).

## Checked

Tests on the real floors: nothing is placed near a worker, whatever runs has floor all the way to its hole, and for two and a half minutes of being chased about nothing flies through stone, gets stuck or fails to come home. Every kind looked at in the game, the Listener's scene and the credits too.

## Open

- The sounds have only been measured by their loudness against a hit.

## The icon

Done alongside: the page's title is the game's, and the tab has an icon, the tuner from behind before the furnace (tools/icon/make_icon.py, a drawing for each size). Vivek turned down a bell, the title's A and a bell with a fork in it, and chose this from four sketches.
