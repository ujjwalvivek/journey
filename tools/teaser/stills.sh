#!/bin/bash
# The pictures and the GIF made from the finished teaser: media/teaser/stills and
# docs/assets/teaser.gif. Run it after edit.py.
cd "$(dirname "$0")/../.."
FILM=media/teaser/teaser.mp4 OUT=media/teaser/stills
mkdir -p $OUT; rm -f $OUT/*.png
still(){ ffmpeg -nostdin -v error -y -ss $1 -i $FILM -frames:v 1 $OUT/$2.png; }
still 1.5 01-the-foundry-has-gone-deaf
still 3.9 02-bell-tower
still 9.6 03-they-melt-every-bell
still 12.05 04-first-parry
still 22.1 05-so-that-i-may
still 27.4 06-drop-hammers
still 33.4 07-hall-warden
still 37.8 08-furnace-warden
still 39.5 09-through
still 44.9 10-in-the-metal
still 54.2 11-the-listener
still 58.9 12-the-long-note
still 59.52 13-the-long-note-goes-off
still 67.3 14-title
# The GIF: six moments, half size, 15 frames a second.
CUT="between(t,11.4,14.1)+between(t,21.6,23.9)+between(t,38.4,41.1)+between(t,43.6,45.4)+between(t,58.9,61.0)+between(t,67.0,69.2)"
GIF="select='$CUT',setpts=N/60/TB,fps=15,scale=640:360:flags=area"
ffmpeg -nostdin -v error -y -i $FILM -an -vf "$GIF,palettegen=max_colors=112:reserve_transparent=0:stats_mode=full" /tmp/teaser-palette.png
# She is too small for her blues to get into it by themselves.
python3 - <<'P'
from PIL import Image
p = Image.open("/tmp/teaser-palette.png").convert("RGB")
blues = [(20, 30, 70), (30, 52, 110), (40, 76, 150), (70, 112, 190), (104, 150, 226),
         (130, 170, 220), (160, 200, 246), (196, 222, 252), (90, 110, 150), (52, 64, 100)]
for i, c in enumerate(blues):
    p.putpixel((112 % 16 + i, 112 // 16), c)
p.save("/tmp/teaser-palette.png")
P
ffmpeg -nostdin -v error -y -i $FILM -i /tmp/teaser-palette.png -an \
    -lavfi "$GIF[a];[a][1]paletteuse=dither=none:diff_mode=rectangle" docs/assets/teaser.gif
rm /tmp/teaser-palette.png; ls -la docs/assets/teaser.gif
