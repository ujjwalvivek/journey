#!/bin/sh
# package.sh PROGRAM OUT.tar.gz: the program, its icon, its menu entry and the installer.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
DIR=$(mktemp -d)
trap 'rm -rf "$DIR"' EXIT
cp "$1" "$DIR/journey"
cp "$HERE/strike-a-note.desktop" "$HERE/install.sh" "$HERE/../icon/strike-a-note.png" "$DIR"
chmod 755 "$DIR/journey" "$DIR/install.sh"
tar -czf "$2" -C "$DIR" journey install.sh strike-a-note.desktop strike-a-note.png
