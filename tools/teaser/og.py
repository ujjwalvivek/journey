#!/usr/bin/env python3
"""Cuts the game's own frame of its title into the web build's link picture (Open Graph).

    python3 tools/teaser/og.py FRAME.png [OUT.png]      writes web/public/og.png

FRAME is a capture of the 640 x 360 window (tools/teaser/og.sh takes it). It is cut to
640 x 336, the 1.91 : 1 that link previews want, and drawn at 2x, so a pixel of the game
is always 2 x 2 of the picture. Needs Pillow.
"""
import os
import sys

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "web/public/og.png")
SCALE = 2


def main():
    frame = Image.open(sys.argv[1]).convert("RGB")
    out = sys.argv[2] if len(sys.argv) > 2 else OUT
    if frame.size != (640, 360):
        sys.exit(f"{sys.argv[1]}: {frame.size[0]} x {frame.size[1]}, not the game's 640 x 360")
    #* Twelve rows off the top of the bell and twelve off the furnace below.
    frame = frame.crop((0, 12, 640, 348))
    frame.resize((640 * SCALE, 336 * SCALE), Image.NEAREST).save(out, optimize=True)


if __name__ == "__main__":
    main()
