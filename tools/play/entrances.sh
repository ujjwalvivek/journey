#!/bin/bash
# Shows the boss entrances on the screen, with sound, one window after another: she walks in,
# the scene plays, and it closes as the fight starts. The player's own save is left alone.
#
#   tools/play/entrances.sh [FLOOR ...]     all six without arguments
#
# With REHEARSE=1 they run headless and silent through play.sh (build.sh first).
cd "$(dirname "$0")/../.."
OUT=$PWD/target/play/show; mkdir -p "$OUT"
for n in ${@:-1 2 3 4 5 6}; do
    end=450; [ $n -ge 5 ] && end=660
    case $n in
        1) level=Floor1_BellTower at=19,103 way=MoveRight ;;
        2) level=Floor2_TuningHall at=73,93 way=MoveRight ;;
        3) level=Floor3_ChainShafts at=47,110 way=MoveLeft ;;
        4) level=Floor4_Furnaces at=67,91 way= ;;
        5) level=Floor5_CastingFloor at=41,125 way=MoveRight ;;
        6) level=Floor6_Pit at=105,53 way=MoveLeft ;;
        *) echo "floors are 1 to 6"; exit 1 ;;
    esac
    { [ -n "$way" ] && printf '90 hold %s\n170 release %s\n' $way $way
      [ -n "$REHEARSE" ] && echo "250 capture c0250"
      echo "$end quit"; } > "$OUT/script"
    if [ -n "$REHEARSE" ]; then
        tools/play/play.sh show$n 14 JOURNEY_LEVEL_ID=$level JOURNEY_AT=$at < "$OUT/script"
        grep -h "comes in\|died" "target/play/show$n/log"
    else
        rm -f "$OUT/save"
        RUST_LOG=game=debug JOURNEY_LEVEL=game/assets/levels/foundry.ldtk JOURNEY_LEVEL_ID=$level \
            JOURNEY_AT=$at JOURNEY_SAVE="$OUT/save" JOURNEY_SCRIPT="$OUT/script" \
            target/release/journey > "$OUT/log$n" 2>&1
    fi
done
