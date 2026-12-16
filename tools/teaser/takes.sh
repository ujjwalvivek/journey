#!/bin/bash
# Records every take the teaser is cut from (edit.py). About six minutes; build.sh first.
cd "$(dirname "$0")/../.."
R=tools/teaser/record.sh; export JOURNEY_BARE=1
F=JOURNEY_LEVEL_ID=Floor
# go NAME TICKS VAR=... < what she does
go(){ n=$1 t=$2; shift 2; { cat; echo "$t quit"; } | $R $n $((t/60+14)) "$@"; }
say(){ go "$@" < /dev/null; }
duel(){ say $1 $4 JOURNEY_BOT=duel ${F}$2 JOURNEY_AT=$3; }
DEV=JOURNEY_LEVEL=game/assets/levels/dev.ldtk
( say s1 420 JOURNEY_SPLASH=1 JOURNEY_TITLE=1 JOURNEY_SAYS="THE FOUNDRY/HAS GONE DEAF/THEY MELT/EVERY BELL"
  say s2 1000 JOURNEY_SPLASH=1 JOURNEY_TITLE=1
  printf '60 hold MoveRight\n' | go w1 420 ${F}1_BellTower JOURNEY_AT=14,13 JOURNEY_EMPTY=1
  duel tw 1_BellTower 19,103 400; duel d1a 1_BellTower 20,65 300; duel d2b 2_TuningHall 12,93 420
  say r1 400 ${F}1_BellTower JOURNEY_AT=33,65 ) &
( say c1 600 JOURNEY_BOT=cross JOURNEY_GO=-1 ${F}1_BellTower JOURNEY_AT=33,35 JOURNEY_EMPTY=1
  say c3 400 JOURNEY_BOT=cross JOURNEY_GO=1 ${F}3_ChainShafts JOURNEY_AT=50,65 JOURNEY_EMPTY=1
  say c5 400 JOURNEY_BOT=cross JOURNEY_GO=1 ${F}5_CastingFloor JOURNEY_AT=40,55 JOURNEY_EMPTY=1
  printf '60 hold MoveLeft\n' | go k1 300 ${F}3_ChainShafts JOURNEY_AT=56,47 JOURNEY_EMPTY=1
  printf '100 hold MoveLeft\n' | go k2 330 ${F}3_ChainShafts JOURNEY_AT=96,21 JOURNEY_EMPTY=1
  duel d3a 3_ChainShafts 82,67 420; duel d5b 5_CastingFloor 50,22 320
  printf '30 hold MoveRight\n95 release MoveRight\n183 tap Dash\n196 tap Attack\n' \
    | go th_Test_Warden 330 $DEV JOURNEY_LEVEL_ID=Test_Warden JOURNEY_ENTRANCES=0 ) &
( say fw 2400 JOURNEY_BOT=furnace ${F}4_Furnaces JOURNEY_AT=67,91
  duel li 5_CastingFloor 41,125 1500; duel d4a 4_Furnaces 92,61 480; duel d2w 2_TuningHall 73,93 760
  printf '90 hold MoveLeft\n170 release MoveLeft\n' | go sw 500 ${F}3_ChainShafts JOURNEY_AT=47,110
  say fe 330 ${F}4_Furnaces JOURNEY_AT=67,91
  printf '30 tap MoveRight\n50 hold Note\n150 release Note\n' | go n1 420 ${F}4_Furnaces JOURNEY_AT=90,61
  printf '30 hold MoveRight\n60 release MoveRight\n240 tap Grapple\n255 tap Grapple\n' \
    | go sl_Test_Caster 360 $DEV JOURNEY_LEVEL_ID=Test_Caster ) &
wait
