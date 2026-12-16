# Step 23: the teaser

75 seconds, 1920 x 1080, 60 frames a second. Only the game: its own picture, sounds and music, the bots and scripts playing. No voice.

## What is in it

| Time | |
| ---- | - |
| 0:00 | THE FOUNDRY HAS GONE DEAF. The tower, pigeons, from bell to bell. THEY MELT EVERY BELL |
| 0:12 | The first parry, and the music with it. A Bearer; a Ringer has her, the metal has her; two answered with one parry; across the great bell; the shafts and the bats; under the hammers; the furnaces |
| 0:31 | The four Wardens come in, with their names. Through and back, the sling, the furnaces' Warden, the hall's, three deaths, the Listener in the dark |
| 0:58 | The music stops. The long note |
| 1:04 | WOULD YOU DARE TO. The bell is struck: STRIKE A NOTE |

It never shows the founder, the great bell falling, the ending, or that anyone can be spared.

## How it is made

- **Recording.** `JOURNEY_RECORD=file` makes the engine write every frame as it is, from a 640 x 360 window, one tick to a frame, and beside it when each was really drawn. tools/teaser/record.sh runs the game headless with it and records the sound; fit.py puts the sound to the frames.
- **Without the corners.** `JOURNEY_BARE=1` leaves out the menu words and the icons. `JOURNEY_SAYS=a/b/c/d` pours other lines on the splash.
- **Music.** game/examples/teaser.rs plays one piece for all of it: the title's tune, the tower's fight at 100 to the minute, nothing under the long note, and the title again.
- **The cut.** tools/teaser/edit.py has the list of shots. A view is 640, 480 or 320 of the game's pixels wide, so a pixel is always whole. Cuts are on the music's beats.
- tools/teaser/takes.sh records every take again.

- tools/teaser/stills.sh takes the stills and makes the README's GIF. A GIF has few colours, and hers have to be put into it by hand or she comes out grey.

The film, its music, the stills and every take are in [media/](../../media/README.md).

The first cut read the sound of some takes up to 63 ms early, because ffmpeg cannot be trusted to find a place in a file. The whole of it is read now and cut afterwards. The picture is the one Vivek approved, frame for frame.
