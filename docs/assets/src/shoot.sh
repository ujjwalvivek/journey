#!/bin/bash
# The README's drawings, ../NAME.png from NAME.html, at twice their size: all of them, or
# those named. Needs a Chromium (BROWSER=), Departure Mono (Nerd Font), ffmpeg and Pillow.
cd "$(dirname "$0")"
python3 frames.py; python3 why.py
for n in ${@:-architecture features controls why}; do
    DIR=$(mktemp -d)
    "${BROWSER:-helium-browser}" --headless=new --user-data-dir="$DIR" --allow-file-access-from-files \
        --hide-scrollbars --force-device-scale-factor=2 --window-size=1000,1000 --virtual-time-budget=2000 \
        --screenshot="$DIR/all.png" "file://$PWD/$n.html" > /dev/null 2>&1
    # Cut off under the last thing in it, with the same margin as above.
    python3 - "$DIR/all.png" "../$n.png" <<'P'
import sys
from PIL import Image, ImageChops
im = Image.open(sys.argv[1]).convert("RGB")
low = ImageChops.difference(im, Image.new("RGB", im.size, im.getpixel((2, 2)))).getbbox()[3]
im.crop((0, 0, im.width, low + 32)).save(sys.argv[2], optimize=True)
P
    rm -rf "$DIR"
done
