#!/bin/bash
# package.sh VERSION OUT.zip PROGRAM [PROGRAM for the other kind of Mac]
# Strike A Note.app, its icon in it. Signed for this machine only: without an Apple
# developer account macOS asks whoever downloads it to allow it by hand.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
VERSION=$1 OUT=$PWD/$2; shift 2
DIR=$(mktemp -d)
APP="$DIR/Strike A Note.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/journey" "$@"
cp "$HERE/../icon/strike-a-note.icns" "$APP/Contents/Resources/"
sed "s/VERSION/$VERSION/" "$HERE/Info.plist" > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist"
codesign --force --sign - "$APP"
ditto -c -k --keepParent "$APP" "$OUT"
rm -rf "$DIR"
