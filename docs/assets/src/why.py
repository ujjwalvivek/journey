#!/usr/bin/env python3
"""Five small scenes, one for each game that shaped this one. Drawn here from nothing: they
hint at a game's mood and use none of its art. Writes frames/why-*.png."""
import math
import os
import random

from PIL import Image

W, H = 94, 70
HERE = os.path.dirname(os.path.abspath(__file__))
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


class Scene:
    def __init__(self, ramp, light):
        """A sky of few colours, dithered: light(x, y) from 0 to 1."""
        self.im = Image.new("RGB", (W, H))
        self.r = random.Random(4)
        for y in range(H):
            for x in range(W):
                f = max(0.0, min(0.999, light(x, y))) * (len(ramp) - 1)
                self.put(x, y, ramp[int(f) + (f % 1 > (BAYER[y % 4][x % 4] + 0.5) / 16)])

    def put(self, x, y, c):
        x, y = int(x), int(y)
        if 0 <= x < W and 0 <= y < H:
            self.im.putpixel((x, y), c)

    def rect(self, x, y, w, h, c):
        for j in range(int(h)):
            for i in range(int(w)):
                self.put(x + i, y + j, c)

    def line(self, x0, y0, x1, y1, c, wide=1):
        n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
        for i in range(n + 1):
            x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n
            for k in range(wide):
                self.put(round(x), round(y) + k, c)

    def disc(self, cx, cy, r, c, keep=lambda x, y: True):
        for y in range(int(cy - r), int(cy + r) + 2):
            for x in range(int(cx - r), int(cx + r) + 2):
                if (x - cx) ** 2 + (y - cy) ** 2 <= r * r and keep(x, y):
                    self.put(x, y, c)

    def save(self, name):
        self.im.save(f"{HERE}/frames/why-{name}.png")


def sekiro():
    s = Scene([(38, 12, 18), (92, 24, 26), (168, 52, 34), (232, 120, 60)], lambda x, y: 0.15 + y / H * 0.8)
    s.disc(62, 30, 17, (250, 214, 170))
    s.disc(62, 30, 15, (255, 234, 200))
    for x in range(W):  # silver grass
        tall = 9 + s.r.random() * 12
        lean = 2 + s.r.random() * 4
        s.line(x, H, x + lean, H - tall, [(20, 10, 14), (40, 18, 20), (74, 34, 30)][s.r.randrange(3)])
        if s.r.random() < 0.3:
            s.line(x + lean, H - tall, x + lean + 2, H - tall - 3, (206, 150, 112))
    s.line(8, 62, 57, 24, (22, 14, 20), 3)
    s.line(10, 61, 56, 25, (214, 222, 234))
    s.line(88, 64, 40, 22, (22, 14, 20), 3)
    s.line(86, 63, 41, 23, (170, 180, 200))
    for a in range(0, 360, 30):  # where they meet
        long = 13 if a % 90 == 0 else 8 if a % 60 else 5
        s.line(49, 30, 49 + math.cos(math.radians(a)) * long, 30 + math.sin(math.radians(a)) * long, (255, 190, 84))
    s.disc(49, 30, 4, (255, 250, 226))
    for _ in range(14):
        s.rect(s.r.randrange(W), s.r.randrange(50), 2, 1, (236, 92, 48))
    s.save("sekiro")


def nine_sols():
    s = Scene([(8, 20, 26), (12, 44, 50), (24, 84, 84), (70, 142, 122)], lambda x, y: 0.1 + (y / H) ** 1.4 * 0.75)
    for i in range(9):  # nine suns
        a = math.radians(200 + i * 17.5)
        x, y = 47 + math.cos(a) * 38, 44 + math.sin(a) * 34
        s.disc(x, y, 5, (150, 52, 34))
        s.disc(x, y, 3.6, (250, 158, 58) if i != 4 else (255, 244, 206))
    for base, wide, c in ((66, 40, (8, 26, 30)), (54, 28, (12, 36, 40)), (44, 17, (16, 48, 50))):  # a tower of roofs
        for x in range(-wide, wide + 1):
            up = (abs(x) / wide) ** 3 * 5
            s.rect(47 + x, base - up, 1, 4, (30, 84, 80) if abs(x) < wide else c)
            s.put(47 + x, base - up, (116, 190, 160))
        s.rect(47 - wide * 0.6, base + 4, wide * 1.2, 9, c)
    for x in (36, 46, 56):
        s.rect(x, 59, 3, 4, (255, 206, 110))
    for x, y in ((12, 40), (80, 36)):  # paper charms
        s.rect(x, y, 5, 13, (246, 212, 120))
        for k in range(3):
            s.rect(x + 1, y + 2 + k * 4, 3, 1, (190, 48, 36))
    s.save("ninesols")


def hollow_knight():
    glow = lambda x, y: max(0.0, 1 - math.hypot(x - 30, (y - 33) * 1.1) / 40)
    s = Scene([(6, 10, 24), (14, 26, 52), (30, 56, 92), (72, 118, 150), (176, 208, 204)], lambda x, y: 0.12 + glow(x, y) * 0.72 + 0.1 * (x > 50) * y / H)
    for _ in range(26):  # rock above
        x, w, h = s.r.randrange(W), 3 + s.r.randrange(6), 5 + s.r.randrange(17)
        for y in range(h):
            k = w * (1 - y / h)
            s.rect(x - k / 2, y, k, 1, (5, 8, 18))
    for x in range(W):
        s.rect(x, 59 + math.sin(x * 0.21) * 1.6, 1, 12, (5, 8, 18))
        if s.r.random() < 0.5:
            s.put(x, 58 + math.sin(x * 0.21) * 1.6, (40, 74, 104))
    s.rect(29, 34, 2, 26, (8, 12, 24))  # a lamp
    s.rect(26, 58, 8, 2, (8, 12, 24))
    s.disc(30, 31, 6, (8, 12, 24))
    s.disc(30, 31, 4.4, (255, 244, 200))
    s.rect(26, 23, 9, 2, (8, 12, 24))
    s.rect(52, 48, 28, 2, (10, 14, 28))  # a bench
    s.rect(52, 40, 28, 2, (10, 14, 28))
    for x in (53, 65, 77):
        s.rect(x, 40, 2, 19, (10, 14, 28))
    s.rect(52, 47, 28, 1, (96, 140, 166))
    for _ in range(26):
        s.put(s.r.randrange(W), 12 + s.r.randrange(44), (170, 206, 214))
    s.save("hollowknight")


def katana_zero():
    s = Scene([(14, 8, 34), (44, 14, 70), (120, 24, 104), (236, 66, 130)], lambda x, y: 0.05 + (y / H) ** 1.5 * 0.9)
    for shade, low in (((34, 14, 58), 26), ((16, 8, 32), 36)):  # the city
        x = -3
        while x < W:
            w, top = 8 + s.r.randrange(10), low + s.r.randrange(15)
            s.rect(x, top, w, H, shade)
            for yy in range(top + 3, H - 12, 4):
                for xx in range(int(x) + 2, int(x) + w - 2, 3):
                    if s.r.random() < 0.28:
                        s.put(xx, yy, (80, 230, 240) if s.r.random() < 0.5 else (255, 96, 160))
            x += w + 1
    s.rect(0, 63, W, 7, (8, 4, 18))
    s.rect(0, 63, W, 1, (255, 80, 150))
    for k in range(5):  # a cut
        for a in range(200, 342, 1):
            r = 35 - k * (1 - abs(a - 271) / 71)
            s.put(47 + math.cos(math.radians(a)) * r, 58 + math.sin(math.radians(a)) * r * 0.86,
                  [(240, 255, 255), (170, 250, 255), (84, 226, 244), (40, 150, 210), (28, 90, 160)][k])
    for y in range(0, H, 3):  # a tape played too often
        for x in range(W):
            c = s.im.getpixel((x, y))
            s.put(x, y, tuple(int(v * 0.72) for v in c))
    for y in (19, 45):
        row = [s.im.getpixel((x, y + j)) for j in range(2) for x in range(W)]
        for j in range(2):
            for x in range(W):
                s.put((x + 7) % W, y + j, row[j * W + x])
    s.save("katanazero")


def ghostrunner():
    s = Scene([(6, 10, 20), (10, 30, 46), (14, 74, 92), (60, 190, 200)], lambda x, y: 0.75 - abs(x - 60) / 60 - y / H * 0.2)
    for i, (x, w) in enumerate(((0, 15), (17, 9), (78, 16), (68, 8))):  # walls of a shaft
        s.rect(x, 0, w, H, (10, 14, 26) if i % 2 == 0 else (14, 24, 40))
        for y in range(2 + i * 3, H, 11):
            s.rect(x + 2, y, w - 4, 1, (255, 120, 40) if (y + i) % 3 == 0 else (40, 150, 170))
    for k in range(8):  # lines running off to one place
        s.line(28 + k * 6, H, 55 + k * 1.2, 22, (20, 92, 112))
    for y in (66, 58, 51, 45, 40, 36, 32, 29, 26):
        s.line(32 + (66 - y) * 0.55, y, 68 - (66 - y) * 0.14, y, (20, 92, 112))
    for k, c in enumerate(((255, 240, 220), (255, 150, 60), (200, 70, 36))):  # somebody along the wall
        s.line(2, 62 - k + 3, 38 - k * 4, 34 - k + 3, c)
    man = ["...xx..", "...xx..", "..xxxx.", ".xxxxxx", "x.xxx..", "..xxxx.", ".xx..xx", "xx....x"]
    for j, row in enumerate(man):
        for i, ch in enumerate(row):
            if ch == "x":
                s.put(38 + i, 26 + j, (255, 255, 255) if j < 2 else (150, 226, 240))
    s.line(44, 29, 56, 20, (120, 250, 255))
    s.line(45, 29, 56, 21, (230, 255, 255))
    s.save("ghostrunner")


if __name__ == "__main__":
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    for scene in (sekiro, nine_sols, hollow_knight, katana_zero, ghostrunner):
        scene()
