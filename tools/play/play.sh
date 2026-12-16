#!/bin/bash
# Plays the game headless and silent, with a script, a bot or both. Output goes to
# target/play/NAME: log, cap/ (captures) and save.
#
#   tools/play/play.sh NAME SECONDS [VAR=value ...] < script
#
# Script lines are those of game/src/autoplay.rs ("60 capture start", "600 quit"). Common
# variables: JOURNEY_BOT=furnace|duel, JOURNEY_LEVEL_ID, JOURNEY_LEVEL (foundry.ldtk unless
# set), JOURNEY_CHECKPOINT=n, JOURNEY_AT=x,y. Needs gamescope, bwrap and pactl.
set -e
cd "$(dirname "$0")/../.."
NAME=$1 SECONDS_=$2; shift 2
OUT=$PWD/target/play/$NAME
mkdir -p "$OUT/cap"; rm -f "$OUT"/cap/* "$OUT/save"; cat > "$OUT/script"
BIN=$PWD/target/play/build/release/journey
SINK=$(pactl load-module module-null-sink sink_name=journeytest)
trap 'pactl unload-module $SINK' EXIT
env RUST_LOG=game=debug JOURNEY_LEVEL=game/assets/levels/foundry.ldtk JOURNEY_SAVE="$OUT/save" \
    JOURNEY_SCRIPT="$OUT/script" JOURNEY_CAPTURE_DIR="$OUT/cap" PIPEWIRE_NODE=journeytest "$@" \
    timeout "$SECONDS_" gamescope --backend headless -w 1920 -h 1080 -W 1920 -H 1080 -r 60 -- \
    bwrap --dev-bind / / --tmpfs /dev/input "$BIN" > "$OUT/log" 2>&1 || true
