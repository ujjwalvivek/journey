#!/usr/bin/env python3
"""Cuts the teaser: 75 seconds from media/teaser (the takes, and music.wv).

    python3 tools/teaser/edit.py [OUT.mp4]        writes media/teaser/teaser.mp4

For other music, change game/examples/teaser.rs and then:

    cargo run --release --example teaser -- target/teaser/music.wav
    ffmpeg -i target/teaser/music.wav -c:a wavpack media/teaser/music.wv

A shot is a take, its first frame, where it starts in the film, and what is seen of it: a
view 640, 480 or 320 pixels wide round a middle, so that a pixel of the game is always 3, 4
or 6 whole pixels of the film. A shot lasts until the next one starts. The music's bars are
2.4 s from 12.0 on, and the cuts are on them.
"""
import os
import subprocess
import sys

import numpy as np

REPO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
MEDIA = os.path.join(REPO, "media", "teaser")
ROOT = os.path.join(REPO, "target", "teaser")  # what is only on the way
FPS, RATE, END = 60, 48000, 75.0
ALL = (640, 320, 180)
HER = (320, 310, 160)


def bar(n, part=0.0):
    return 12.0 + 2.4 * (n + part)


# Take, its first frame, start in the film, view, and the same at the end if it moves.
SHOTS = [
    ("s1", 0, 0.0, ALL),                  # THE FOUNDRY HAS GONE DEAF
    ("w1", 62, 3.0, ALL),                 # the tower, pigeons
    ("c1", 22, 5.6, ALL),                 # from bell to bell
    ("s1", 182, 8.0, ALL),                # THEY MELT EVERY BELL
    ("d1a", 10, 10.95, (480, 310, 160), HER),  # the first parry is at 12.0
    ("d1a", 73, 12.0, HER),
    ("d2b", 204, bar(1), HER),            # the Bearer, three parries
    ("r1", 4, bar(2), HER),               # a Ringer has her
    ("k2", 78, bar(2, 0.5), ALL),         # and the metal
    ("d5b", 102, bar(3), (480, 320, 160)),  # two with one parry
    ("c5", 18, bar(4), ALL),              # SO THAT I MAY
    ("c3", 8, bar(4, 0.5), ALL),          # the shafts, bats
    ("k1", 66, bar(6), (480, 310, 140)),  # under the hammers
    ("d4a", 72, bar(7), HER),             # the furnaces
    ("tw", 124, bar(8), ALL),             # the Wardens come in, three beats each
    ("d2w", 150, bar(8, 0.75), ALL),
    ("sw", 226, bar(9, 0.5), ALL),
    ("fe", 138, bar(10, 0.25), ALL),
    ("th_Test_Warden", 163, bar(11), (320, 310, 255)),  # through him, and back
    ("sl_Test_Caster", 246, bar(11, 0.5), (480, 290, 230)),  # the sling
    ("fw", 1512, bar(12, 0.25), (480, 320, 180)),
    ("fw", 1960, bar(13), (480, 320, 180)),
    ("d2w", 424, bar(14), HER),
    ("d4a", 312, bar(15), (480, 310, 160)),  # dead, three times
    ("c5", 212, bar(15, 1 / 3), (480, 320, 200)),
    ("d3a", 132, bar(15, 2 / 3), (480, 330, 170)),
    ("li", 980, bar(16), (480, 300, 160), (320, 300, 165)),  # the Listener, in the dark
    ("n1", 48, bar(19), ALL),             # the long note
    (None, 0, 62.8, ALL),
    ("s2", 180, 64.0, ALL),               # WOULD YOU DARE TO / STRIKE A NOTE
]
# How loud a take's own sounds are, where not as they were.
LOUD = {"s1": 0.0, "s2": 0.0, "n1": 1.25}
MUSIC, PLAY = 1.15, 0.9


def view(shot, part):
    a = shot[3]
    b = shot[4] if len(shot) > 4 else a
    # Only whole steps: 640, 480, 320.
    wide = a[0] if part < 0.5 else b[0]
    x, y = (a[i] + (b[i] - a[i]) * part for i in (1, 2))
    tall = wide * 9 // 16
    return (wide, int(min(max(x - wide / 2, 0), 640 - wide)), int(min(max(y - tall / 2, 0), 360 - tall)))


def frames(take, first, count):
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-ss", f"{first / FPS:.5f}", "-i", f"{MEDIA}/takes/{take}.mkv",
         "-frames:v", str(count), "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
        capture_output=True, check=True).stdout
    got = np.frombuffer(raw, np.uint8).reshape(-1, 360, 640, 3)
    if len(got) < count:
        print(f"{take} is {count - len(got)} frames short from {first}")
        got = np.concatenate([got, np.repeat(got[-1:], count - len(got), 0)])
    return got


def sound(path, start=0.0, seconds=None):
    """All of it is read and then cut: asked for a place in it, ffmpeg can be 60 ms out."""
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-vn", "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-"],
        capture_output=True, check=True).stdout
    heard = np.frombuffer(raw, np.float32).reshape(-1, 2)[round(start * RATE):]
    return heard[: round(seconds * RATE)] if seconds else heard


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else f"{MEDIA}/teaser.mp4"
    os.makedirs(ROOT, exist_ok=True)
    track = np.zeros((int(END * RATE) + RATE, 2), np.float32)
    music = sound(f"{MEDIA}/music.wv") * MUSIC
    track[: len(music)] += music
    video = subprocess.Popen(
        ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1920x1080",
         "-framerate", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "medium", "-crf", "15",
         "-pix_fmt", "yuv420p", "-color_primaries", "bt709", "-color_trc", "bt709",
         "-colorspace", "bt709", "-vf", "scale=out_color_matrix=bt709", f"{ROOT}/silent.mp4"],
        stdin=subprocess.PIPE)
    total = 0
    for i, shot in enumerate(SHOTS):
        take, first, start = shot[:3]
        stop = SHOTS[i + 1][2] if i + 1 < len(SHOTS) else END
        count = round(stop * FPS) - round(start * FPS)
        if take is None:
            got = np.zeros((count, 360, 640, 3), np.uint8)
        else:
            got = frames(take, first, count)
            loud = LOUD.get(take, PLAY)
            if loud:
                # What rings on rings on a little, under the next shot.
                tail = 0.35 if take != "n1" else 0.1
                heard = sound(f"{MEDIA}/takes/{take}.mkv", first / FPS, count / FPS + tail).copy()
                n = len(heard)
                fade = np.minimum(1, np.arange(n) / (0.004 * RATE))
                fade *= np.clip((n - np.arange(n)) / (tail * RATE), 0, 1)
                at = round(start * RATE)
                track[at : at + n] += (heard * fade[:, None] * loud)[: len(track) - at]
        for k, f in enumerate(got):
            wide, x, y = view(shot, k / max(count - 1, 1))
            by = 1920 // wide
            f = f[y : y + wide * 9 // 16, x : x + wide]
            t = (total + k) / FPS
            dark = min(1.0, (END - t) / 1.2)
            if take == "n1":
                dark = min(dark, (62.8 - t) / 0.7)
            if dark < 1:
                f = (f * max(dark, 0.0)).astype(np.uint8)
            video.stdin.write(f.repeat(by, 0).repeat(by, 1).tobytes())
        total += count
    video.stdin.close()
    video.wait()
    track = track[: int(END * RATE)]
    print(f"{total} frames, loudest {np.abs(track).max():.2f}")
    track.tofile(f"{ROOT}/track.f32")
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-i", f"{ROOT}/silent.mp4", "-f", "f32le", "-ar", str(RATE),
         "-ac", "2", "-i", f"{ROOT}/track.f32", "-c:v", "copy",
         "-af", "alimiter=level_in=1:limit=0.85:attack=3:release=60:level=disabled",
         "-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart", "-shortest", out], check=True)


if __name__ == "__main__":
    main()
