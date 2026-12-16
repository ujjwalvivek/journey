#!/bin/sh
# Puts Strike A Note in your menu, with its icon, for you alone. No root.
# ./install.sh --remove takes it out again; your save stays.
set -e
cd "$(dirname "$0")"
DATA=${XDG_DATA_HOME:-$HOME/.local/share}
BIN=$HOME/.local/bin/strike-a-note
ENTRY=$DATA/applications/strike-a-note.desktop
ICON=$DATA/icons/hicolor/256x256/apps/strike-a-note.png
if [ "$1" = "--remove" ]; then
    rm -f "$BIN" "$ENTRY" "$ICON"
    echo "Removed."
    exit 0
fi
mkdir -p "$(dirname "$BIN")" "$(dirname "$ENTRY")" "$(dirname "$ICON")"
cp journey "$BIN"
chmod 755 "$BIN"
cp strike-a-note.png "$ICON"
sed "s|^Exec=.*|Exec=\"$BIN\"|" strike-a-note.desktop > "$ENTRY"
echo "Strike A Note is in your menu. ./install.sh --remove takes it out."
