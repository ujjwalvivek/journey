#!/bin/bash
# The web build's link picture (Open Graph), drawn by the game: the title on the bell, with
# where to play it cast round the bell the way the menu is. Writes web/public/og.png.
#
#   tools/teaser/og.sh
#
# Runs the release build headless on the title, bare, with JOURNEY_BELL_SAYS, keeps one
# frame of the 640 x 360 window and hands it to og.py. Needs gamescope and bwrap (or
# xvfb-run), and Pillow.
set -e
cd "$(dirname "$0")/../.."
OUT=$PWD/target/og
rm -rf "$OUT"; mkdir -p "$OUT/cap"
printf '240 capture og\n250 quit\n' > "$OUT/script"
printf 'counter=false\nmaster=0\nmusic=0\neffects=0\n' > "$OUT/save"
cargo build --release -p journey-game
#? The recorder holds the window at 640 x 360; its frames are thrown away.
RUN=(env JOURNEY_BARE=1 JOURNEY_TITLE=1 JOURNEY_RECORD="$OUT/frames.raw"
    JOURNEY_BELL_SAYS="PLAY IT IN THE BROWSER/JOURNEY.UJJWALVIVEK.COM"
    JOURNEY_SAVE="$OUT/save" JOURNEY_SCRIPT="$OUT/script" JOURNEY_CAPTURE_DIR="$OUT/cap")
if command -v gamescope > /dev/null; then
    "${RUN[@]}" timeout 120 gamescope --backend headless -w 640 -h 360 -W 640 -H 360 -r 60 -- \
        bwrap --dev-bind / / --tmpfs /dev/input target/release/journey > "$OUT/log" 2>&1
else
    "${RUN[@]}" timeout 120 xvfb-run -a -s "-screen 0 640x360x24" \
        target/release/journey > "$OUT/log" 2>&1
fi
rm -f "$OUT"/frames.*
python3 tools/teaser/og.py "$OUT/cap/og.png"
