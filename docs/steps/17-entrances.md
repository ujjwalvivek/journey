# Step 17: entrances

The first time she comes to the last fight of a floor, the view leaves her, goes to whoever is waiting, and comes back as the fight starts. Agreed in [LEVELS](../LEVELS.md).

## What plays

| Floor | What he does |
| ----- | ------------ |
| 1 | His bell hangs on an iron stand. He reaches up, takes it down, and turns to her |
| 2 | He walks in from the far end of the hall |
| 3 | An empty shaft; he drops into it on his chain and stops short |
| 4 | Bare metal; it brightens, and he comes up out of it |
| 5 | The Listener has a fork at one ear, hangs it in its gap on the rack, and goes along the row with a hand on every fork, each ringing lower. Quiet. Then the row begins to hum by itself, from the middle out, and the Listener turns to her |
| 6 | The crank wheel goes round a notch with nobody there. The view comes down to him, levering it round with an iron bar, tooth by tooth. He is winding the great bell up: a chain runs over the wheel, and every heave hauls the rope in and lifts the bell. The view draws back for the third, the bell comes up into its place, and the machine takes the wheel and tears the bar out of his hand into the pit. The bell swings and tolls. His back stays turned |

- About four seconds, with the name stamped in bronze near the end. No other words. The Listener's is about seven and the founder's eight, and the music stops for them: they are the main ones (Vivek, after the first showing).
- Once per descent and floor, kept in the save (`entered=`). Dying goes straight to the fight.
- Jump, strike, parry, dash, hook, back or Enter skips it. The first third of a second does not listen, so the press that brought her there does not skip it. Moving never skips it.
- Until it has played he waits where it finds him, and nothing wakes him. While it plays only what keeps the floor's time moves: hammers, ladles, chains.
- It begins once she stands on the ground. On floor 4 that is on the bank, so that it never leaves her on a plate with the metal coming up.
- The stand and the rack are still there afterwards. The tower's great bell flattens the stand if it lands on it.
- The hall Warden used to fade in beside a pillar: "just appears out of thin air" (Vivek). Nobody fades in where he could be seen to have come from somewhere.
- At first the founder's wheel went round and nothing else moved, "a bit unrealistic" (Vivek). The chains painted on the pit's back wall are gone; the one over the wheel moves with it, then and in the fight.
- Once the founder has got the machine going it keeps the bell swinging a little through the first part of the fight.

## The view

The first version only moved the view, and everyone was too small for it to be a scene. The engine's camera now has a zoom about its middle (`camera_zoom`). It goes to twice the size, three times for the Listener, always a whole number, so a pixel stays square while the view holds. The founder's starts and ends at the usual size, or the wheel and the bell would not be big.

## Where

- entrance.rs: the timing, and where each one is at each tick. lib.rs: `begin_entrance`, `play_entrance`, `draw_entrance`, `draw_stage`.
- JOURNEY_ENTRANCES=0 does without them.
- tools/play/entrances.sh plays them on the screen, with sound; with numbers after it, only those floors.

## Checked

Every scene captured from start to fight; skipping; dying and coming back; the save. The furnace, duel and founder bots go through theirs and on into the fight.

## Open

- Nobody has heard the sounds. They are ones the game already had.
- Not seen in a browser.
