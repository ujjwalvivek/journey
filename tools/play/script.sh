#!/bin/bash
# A script that captures at the given ticks and quits: script.sh QUIT TICK ...
END=$1; shift
{ for t in "$@"; do printf '%d capture c%04d\n' "$t" "$t"; done; echo "$END quit"; } | sort -n -s -k1,1
