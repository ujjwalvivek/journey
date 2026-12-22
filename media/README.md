# Media

The teaser of Strike A Note and everything it was cut from, so that the next one does not start from nothing, and the benchmark on film.

| | |
| --- | --- |
| `teaser/teaser.mp4` | The film: 75 seconds, 1920 x 1080, 60 frames a second |
| `teaser/stills/` | Pictures from it |
| `teaser/music.wv` | Its music in one piece, 32-bit float (WavPack) |
| `teaser/takes/` | Every take that was recorded, also those not used |
| `benchmark/benchmark.mp4` | The workshop's benchmark, 2026-12-22: the bot playing a stretch of each floor, 55 seconds, 1920 x 1080, 60 frames a second. Six recordings joined, so the music jumps between floors |

## A take

Three files. `NAME.mkv` is the game's own 640 x 360, 60 frames a second, with its effects and no music. Nothing is lost in it: H.264 in RGB at quantiser 0, and FLAC. Some players will not show that; `mpv` and `ffmpeg` do. `NAME.script` is what was pressed. `NAME.events.txt` is what happened, by tick, and a tick is a frame: `PLAY 73 parried Ringer` is in frame 73 or the one after.

## Cut it again

```bash
python3 tools/teaser/edit.py      # the film, from the takes and the music
tools/teaser/stills.sh            # the stills, and docs/assets/teaser.gif
```

The shots are a list at the top of `edit.py`: which take, from which frame, when, and how close. Changing a line and running it again takes about a minute. Needs `ffmpeg`, and Python with `numpy` (and Pillow for the GIF).

## Record more

```bash
tools/play/build.sh                                   # the game, with its bots
echo "600 quit" | JOURNEY_BARE=1 tools/teaser/record.sh NAME 25 \
    JOURNEY_BOT=duel JOURNEY_LEVEL_ID=Floor1_BellTower JOURNEY_AT=20,65
tools/teaser/takes.sh                                 # every take of the teaser again
```

It runs unseen and unheard. [docs/steps/23-teaser.md](../docs/steps/23-teaser.md) says how it works. Keep a file under 100 MB, or GitHub will not take it.
