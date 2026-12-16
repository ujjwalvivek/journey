#!/usr/bin/env python3
"""Strike A Note's icon: the tuner, her back to us, standing before the furnace.

Her coat blowing one way and her rod out the other, blue on the fire. Every size is drawn on
a grid of its own, and the small ones leave things out instead of shrinking them. Run from
the repo root, needs Pillow:

    python3 tools/icon/make_icon.py
"""
import math
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[2]
OUT = REPO / "web" / "public"
APP = REPO / "packaging" / "icon"  # for the programs: Windows, macOS, Linux

NIGHT, GROUND, EDGE = (17, 12, 16), (34, 20, 22), (84, 40, 28)
FIRE = [(140, 44, 18), (206, 82, 26), (250, 140, 46), (255, 200, 104), (255, 236, 176)]
BLUE = [(24, 40, 84), (52, 86, 150), (104, 156, 232), (180, 216, 255), (246, 251, 255)]
HAIR = [(18, 16, 28), (40, 38, 58), (78, 74, 100)]
GOLD, BOOT = (236, 176, 88), (20, 16, 26)
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]

# On a square of 1 x 1.
SUN, ROUND = (0.5, 0.455), 0.435
COAT = [(0.445, 0.375), (0.555, 0.375), (0.615, 0.43), (0.625, 0.56), (0.655, 0.76), (0.76, 0.95),
        (0.32, 0.95), (0.365, 0.76), (0.385, 0.56), (0.385, 0.43)]
TAIL = [(0.40, 0.44), (0.30, 0.50), (0.19, 0.645), (0.065, 0.785), (0.20, 0.775), (0.29, 0.73),
        (0.385, 0.71)]
ARM = [(0.585, 0.42), (0.635, 0.46), (0.70, 0.575), (0.665, 0.605), (0.585, 0.53)]
ROD = ((0.665, 0.565), (0.925, 0.795))


def inside(p, poly):
    hit = False
    for (x1, y1), (x2, y2) in zip(poly, poly[1:] + poly[:1]):
        if (y1 > p[1]) != (y2 > p[1]) and p[0] < (x2 - x1) * (p[1] - y1) / (y2 - y1) + x1:
            hit = not hit
    return hit


def to_rod(p):
    (ax, ay), (bx, by) = ROD
    dx, dy = bx - ax, by - ay
    t = max(0.0, min(1.0, ((p[0] - ax) * dx + (p[1] - ay) * dy) / (dx * dx + dy * dy)))
    return math.hypot(p[0] - ax - dx * t, p[1] - ay - dy * t), t


def draw(n):
    fine = n >= 48
    tiny = n <= 16
    img = Image.new("RGBA", (n, n))

    def head(p):
        wide, high = (0.135, 0.15) if tiny else (0.092, 0.118)
        return ((p[0] - 0.5) / wide) ** 2 + ((p[1] - 0.275) / high) ** 2 < 1

    def hers(p):
        return head(p) or inside(p, COAT) or inside(p, TAIL) or inside(p, ARM)

    for y in range(n):
        for x in range(n):
            p = ((x + 0.5) / n, (y + 0.5) / n)
            d = (BAYER[y & 3][x & 3] + 0.5) / 16 - 0.5
            off = math.hypot(p[0] - SUN[0], p[1] - SUN[1])
            col = NIGHT
            if off < ROUND:
                # Hottest behind her shoulders, redder to the rim and down.
                v = 4.1 - off * 5.6 - max(0.0, p[1] - 0.45) * 1.6 + d * (0.5 if tiny else 0.9)
                col = FIRE[max(0, min(4, round(v)))]
            if p[1] > 0.935:
                col = EDGE if p[1] - 1 / n <= 0.935 and abs(p[0] - 0.5) < 0.40 else GROUND
            # A dark line between her and the fire, where there is room for one.
            if fine and not hers(p) and off < ROUND:
                step = 1 / n
                if any(hers((p[0] + i * step, p[1] + j * step)) for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                    col = (92, 30, 22)

            if inside(p, TAIL) and not (tiny and p[0] < 0.12):
                under = p[1] > 0.44 + (0.40 - p[0]) * 0.86
                col = BLUE[1 if under else 2]
                if fine and not inside((p[0], p[1] - 1.2 / n), TAIL):
                    col = BLUE[3]
            away, along = to_rod(p)
            if away < (0.046 if tiny else 0.021 if fine else 0.026):
                col = BLUE[4]
                if fine and along > 0.06 and to_rod((p[0] + 0.7 / n, p[1] - 0.7 / n))[0] < away:
                    col = BLUE[3]
            if inside(p, COAT):
                # Three folds of it, lit from the left.
                col = BLUE[3 if p[0] < 0.462 else 2 if p[0] < 0.556 else 1]
                if fine:
                    seam = 0.505 + (p[1] - 0.56) * 0.06
                    if p[1] > 0.60 and abs(p[0] - seam) < 0.6 / n:
                        col = BLUE[0]
                    if p[1] > 0.885:
                        col = BLUE[2 if p[0] < 0.45 else 1 if p[0] < 0.56 else 0]
                    if 0.545 < p[1] < 0.575:
                        col = GOLD if p[0] < 0.56 else (170, 112, 54)
                    if p[1] < 0.405:
                        col = BLUE[4 if p[0] < 0.5 else 3]
            if inside(p, ARM):
                col = BLUE[2 if fine and p[0] - p[1] > 0.12 else 1]
            if head(p):
                col = HAIR[1 if p[0] < 0.53 else 0]
                if fine and ((p[0] - 0.485) / 0.075) ** 2 + ((p[1] - 0.285) / 0.10) ** 2 > 1 and p[0] < 0.49 and p[1] < 0.29:
                    col = HAIR[2]
            img.putpixel((x, y), (*col, 255))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    draw(16).save(OUT / "favicon-16.png")
    draw(32).save(OUT / "favicon-32.png")
    draw(64).resize((512, 512), Image.NEAREST).save(OUT / "favicon.png")
    draw(60).resize((180, 180), Image.NEAREST).save(OUT / "apple-touch-icon.png")

    APP.mkdir(parents=True, exist_ok=True)
    big = {n: draw(64).resize((n, n), Image.NEAREST) for n in (64, 128, 256, 512, 1024)}
    small = {16: draw(16), 24: draw(24), 32: draw(32), 48: draw(48)}
    sizes = {**small, **big}
    # Pillow takes the sizes it is given and only shrinks for those it is not.
    ico = [16, 24, 32, 48, 64, 128, 256]
    sizes[256].save(APP / "strike-a-note.ico", sizes=[(n, n) for n in ico],
                    append_images=[sizes[n] for n in ico[:-1]])
    sizes[1024].save(APP / "strike-a-note.icns", append_images=[sizes[n] for n in (32, 64, 128, 256, 512)])
    sizes[256].save(APP / "strike-a-note.png")


if __name__ == "__main__":
    main()
