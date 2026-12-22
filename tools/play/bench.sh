#!/bin/bash
# Runs the workshop's benchmark twice, headless and silent, and checks it: she gets through
# all six floors, and both runs are the same run. About two minutes; build.sh first.
cd "$(dirname "$0")/../.."
P=tools/play/play.sh
( bash $P bench1 "${1:-80}" JOURNEY_BENCH=1 < /dev/null & sleep 0.5
  bash $P bench2 "${1:-80}" JOURNEY_BENCH=1 < /dev/null & wait )
run() { grep -o 'BENCH [A-Z].*ticks at.*' "target/play/$1/log"; }
run bench1
grep -o 'BENCH Results.*' target/play/bench1/log
[ "$(run bench1 | grep -c ': through')" = 6 ] || { echo "FAILED: she did not get through"; exit 1; }
[ "$(run bench1)" = "$(run bench2)" ] || { echo "FAILED: the two runs differ"; diff <(run bench1) <(run bench2); exit 1; }
echo "ok: six floors, twice the same"
