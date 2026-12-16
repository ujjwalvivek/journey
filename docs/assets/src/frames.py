#!/usr/bin/env python3
"""The little pictures of the game in the README's drawings, out of the teaser's takes: each a
frame of a take, cut out round a place in it. Writes frames/NAME.png beside this."""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TAKES = os.path.join(HERE, "..", "..", "..", "media", "teaser", "takes")
WIDE, TALL = 116, 66

# Name: take, frame, and the middle of the picture in the game's own pixels.
FRAMES = {
    "move": ("w1", 80, 300, 176),
    "jump": ("c5", 88, 351, 208),
    "strike": ("d1a", 98, 300, 178),
    "parry": ("d1a", 73, 300, 180),
    "dash": ("th_Test_Warden", 186, 300, 290),
    "hook": ("c3", 30, 330, 140),
    "note": ("n1", 110, 286, 176),
    "layers": ("fw", 1512, 330, 176),
    "boxes": ("d1a", 60, 306, 180),
    "page": ("c5", 62, 320, 150, 232, 132),
    "film1": ("th_Test_Warden", 184, 300, 290),
    "film2": ("th_Test_Warden", 190, 300, 290),
    "film3": ("th_Test_Warden", 210, 300, 290),
}


def cut(take, frame, x, y, out, wide=WIDE, tall=TALL):
    x, y = (max(0, min(a - b // 2, c - b)) for a, b, c in ((x, wide, 640), (y, tall, 360)))
    subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", "-ss", f"{frame / 60:.4f}", "-i",
                    f"{TAKES}/{take}.mkv", "-frames:v", "1", "-vf", f"crop={wide}:{tall}:{x}:{y}", out],
                   check=True)


if __name__ == "__main__":
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    for name, shot in FRAMES.items():
        cut(*shot[:4], f"{HERE}/frames/{name}.png", *shot[4:])
