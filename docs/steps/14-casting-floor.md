# Step 14: the casting floor

Started and built 2026-12-16. Vivek: "take the wheel. you need to top all the levels here."

## Agreed

- "Everything, at the hardest" was dropped as the plan: it makes a longer floor 4. This floor is shorter and has its own ideas.
- The Listener can hear, as a twist in the lore ([LORE](../LORE.md)).
- Whether a feint is hard or only annoying has to be tested by playing. If it annoys, the Moulder goes and something else takes its place.
- No lava: Claude's call. Falls end on iron rods.
- The founder's pit is an area of its own, step 15. Its moving bell gets a test room before his fight is designed.

## First playtest (2026-12-16)

- The bell was "very washed away and in background", like an afterthought. It is now what it would be: new. Bright gold at the crown, hotter all the way down, the letters lit from inside, the lip nearly running, and it is the only light on the floor: stone near it is warm, stone away from it is cold. In the Listener's dark it goes out with everything else.
- "The ash looks like sand." It was sand. Now it is grey ash with live specks in it, and flakes of it come down everywhere.
- Colour from the other floors was tried as wreckage and dyed rags. Second playtest: "very very bad remove them". Gone. In their place, at his suggestion, piles of tools and scrap iron in the corners, in dull colours. The bell was brought down a little more.
- The floor has to ask for everything she can do at once. Rebuilt, see below.
- The Moulder behaved "like any other normal enemy from floor 1", and looked like one. Its false drops came from a list that began again at every death, with an ordinary blow first whenever she was near. Made again: [CAST](../CAST.md).
- The dark was called fair. By the log the Listener was never struck or parried in that run, so their last part, in the dark, had not been reached; he most likely meant the floor.
- The Listener swung at her from 250 px away. They begin nothing now from further than a lunge carries.

Second playtest, same day: the first wall could not be got up by holding the hook. The bell hung two cells from it with a pillar behind, so there was no room to swing; the bot had only tapped. Bell and pillar are gone: there are plain stone steps up. The hook is asked for in galleries 2 and 3.

Third playtest, same day: passed ("this floor is green", "game balancing is fine for now. Let it be hard"). He got from the first shrine to the Listener, 20 deaths, 11 of them theirs; by the log their blade caught his 12 times and he answered four times, and they had not been opened yet. Ash no longer ends in a hard edge at a ledge: it thins out in a slope, and banks up only against walls.

Found on the way, and older than this floor: a jump pressed while running into a wall could go nowhere. The step sideways put her a couple of pixels into the wall, or flush against it, and the step up then took that for a hit and stopped her. Fixed in entity.rs for every floor, with a test.

## The floor

124 x 140 cells, built by tools/ldtk/floor5_casting.py; the .ldtk file is the source now. 11 workers and the Listener, 6 shrines, 4 drop hammers. Floor 4 got its shaft, under the exit.

The great bell is painted in the plane she walks in: 100 cells from crown to lip, up to 86 wide, behind all four galleries. She goes down its face and back and forth across it.

| Gallery | Behind it | What | Asks for |
| ------- | --------- | ---- | -------- |
| 1 | The crown, and the one rope | A Moulder; a pit; stone steps, a Moulder and a Ringer on top; two hammers | Dash, then a fight on top |
| 2 | SO THAT I MAY | A Stoker and a Moulder; a trench of 40 cells with five bells, a Caster throwing from the far side; a Moulder; a hammer | Three throws for five bells: hook and down strike in one crossing, answering drops on the way |
| 3 | HEAR IT | A Rigger over a trench, an island under a hammer, a second trench; a Bearer and a Moulder under a Caster | Swing or hook, dash, down strike; then a group |
| 4 | Its mouth | A post with a pair of wraps, and the Listener | Attack as well as parry |

## Music

100 BPM, G minor, mostly rests. The tempo is shared with floors 1 and 4, for the reason given in [step 13](13-furnaces.md).

## Bots

They live in the repo now, in game/src/bot, behind the `bot` feature, so no ordinary build has them. tools/play builds and runs them headless: furnace (step 13's Warden), duel (whoever is nearest on flat ground), cross (goes one way over whatever is in it).

    tools/play/build.sh
    tools/play/script.sh 3000 | tools/play/play.sh boss 60 JOURNEY_LEVEL_ID=Floor5_CastingFloor JOURNEY_CHECKPOINT=5 JOURNEY_BOT=duel

## Checked

- Tests: a parry before the glint is always punished and one after it always works, near and far, in the mould and out of it; the first attack of every life has a false drop; only an answer or a blow from above breaks the mould. Waiting never opens the Listener, strike and answer does at every stage, no two of their blows closer than 27 ticks.
- In the game: the duel bot beat a Moulder by waiting for the glint and died to it four times out of four flinching 20 ticks early; it beat the Listener. The cross bot got across every gallery with nobody home: the five bells on its third try, with one bounce. She falls from floor 4 into floor 5.

## Not checked

- The Listener beaten by hand, and so their last part, in the dark. Only the bot has seen it.
- The groups with the new Moulder in them.
- How the music sounds.
- The web build in a browser; it paints a fifth floor now, and the biggest yet.

## Test room

Test_Listener in dev.ldtk (tools/ldtk/test_listener.py): a Moulder alone; with a Ringer; two with a Caster; the Listener.
