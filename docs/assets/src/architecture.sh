#!/bin/bash
# ../architecture.png from architecture.html, at twice its size. Needs a Chromium (BROWSER=)
# and the font Departure Mono (Nerd Font).
cd "$(dirname "$0")"
DIR=$(mktemp -d)
"${BROWSER:-helium-browser}" --headless=new --user-data-dir="$DIR" --allow-file-access-from-files \
    --hide-scrollbars --force-device-scale-factor=2 --window-size=1000,${TALL:-685} \
    --screenshot="$PWD/../architecture.png" "file://$PWD/architecture.html" > /dev/null 2>&1
rm -rf "$DIR"
