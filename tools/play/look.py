#!/usr/bin/env python3
"""Captures of a run side by side: look.py NAME OUT.png COLS ZOOM TICK[,X,Y] ...

With X,Y (in the 800x600 capture) it cuts out the part round that point, ZOOM times as big.
"""
import os
import sys

from PIL import Image

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "target", "play")
name, out, cols, zoom = sys.argv[1], sys.argv[2], int(sys.argv[3]), float(sys.argv[4])
tiles = []
for spec in sys.argv[5:]:
    tick, *at = spec.split(",")
    path = os.path.join(root, name, "cap", f"c{int(tick):04}.png")
    if not os.path.exists(path):
        print("no", path)
        continue
    im = Image.open(path).convert("RGB")
    if at:
        x, y = map(int, at)
        im = im.crop((x - 120, y - 96, x + 120, y + 96))
    else:
        im = im.crop((0, 75, 800, 525))
    tiles.append(im.resize((int(im.width * zoom), int(im.height * zoom)), 0))
w, h = tiles[0].size
sheet = Image.new("RGB", (w * cols, h * ((len(tiles) + cols - 1) // cols)))
for k, t in enumerate(tiles):
    sheet.paste(t, (w * (k % cols), h * (k // cols)))
sheet.save(out)
