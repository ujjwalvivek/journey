#!/bin/bash
# Records the game playing itself, headless, picture and sound: every pixel of its own
# 640 x 360, one tick to a frame, sixty a second. Nothing is heard or seen meanwhile.
#
#   tools/teaser/record.sh NAME SECONDS [VAR=value ...] < script
#
# Writes media/teaser/takes/NAME.mkv (nothing lost), NAME.script and NAME.events.txt: what
# happened on which tick, and a tick is a frame. The rest is in target/teaser. Script and
# variables as for tools/play/play.sh, whose build it uses (tools/play/build.sh first).
# Needs gamescope, bwrap, pactl and ffmpeg.
cd "$(dirname "$0")/../.."
NAME=$1 SECONDS_=$2; shift 2
OUT=$PWD/target/teaser TAKES=$PWD/media/teaser/takes
mkdir -p "$OUT" "$TAKES"; cat > "$TAKES/$NAME.script"
[ -n "$KEEP_SAVE" ] || printf 'counter=false\nmaster=10\nmusic=%s\neffects=10\n' "${MUSIC:-0}" > "$OUT/$NAME.save"
SINK=$(pactl load-module module-null-sink sink_name=teaser_$NAME rate=48000 channels=2)
trap 'pactl unload-module $SINK; rm -f "$OUT/$NAME".{raw,wav,fit.wav,times}' EXIT
ffmpeg -hide_banner -y -use_wallclock_as_timestamps 1 -f pulse -i teaser_$NAME.monitor \
    "$OUT/$NAME.wav" 2> "$OUT/$NAME.ffmpeg" < /dev/null &
EARS=$!
env RUST_LOG=game=debug,engine=info JOURNEY_LEVEL=game/assets/levels/foundry.ldtk \
    JOURNEY_SAVE="$OUT/$NAME.save" JOURNEY_SCRIPT="$TAKES/$NAME.script" \
    JOURNEY_RECORD="$OUT/$NAME.raw" PULSE_SINK=teaser_$NAME PIPEWIRE_NODE=teaser_$NAME "$@" \
    timeout "$SECONDS_" gamescope --backend headless -w 640 -h 360 -W 640 -H 360 -r 240 -- \
    bwrap --dev-bind / / --tmpfs /dev/input target/play/build/release/journey > "$OUT/$NAME.log" 2>&1
sleep 0.4; kill -INT $EARS; wait $EARS
HEARD=$(grep -o 'start: [0-9.]*' "$OUT/$NAME.ffmpeg" | head -1 | cut -d' ' -f2)
echo "$NAME: $(python3 tools/teaser/fit.py "$OUT/$NAME.times" "$OUT/$NAME.wav" "$HEARD" "$OUT/$NAME.fit.wav")"
ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 640x360 -framerate 60 -i "$OUT/$NAME.raw" \
    -i "$OUT/$NAME.fit.wav" -map 0:v -map 1:a -c:v libx264rgb -qp 0 \
    -preset veryslow -g 600 -c:a flac "$TAKES/$NAME.mkv"
grep -oE 'PLAY [0-9]+ .*' "$OUT/$NAME.log" | grep -v ' press ' > "$TAKES/$NAME.events.txt"
