"""
Joins floor 1 to floor 2 and lays out the first blockout of floor 2, the tuning
hall (docs/LEVELS.md), in game/assets/levels/foundry.ldtk.

Run once. After that the .ldtk file is the source: edit it in LDtk or with
ldtk.py. Running it again needs --force and throws away edits to floor 2.

    python3 tools/ldtk/floor2_blockout.py [--force]

Floor 1 gets a shaft through its last rows, under the exit. Floor 2 lies SHAFT_GAP
cells below it in the LDtk world, with the same shaft coming through its roof at the
same x; the cells between are the fall.

Floor 2, top to bottom (cells of 16 px, y down):
  A  The landing under the shaft, on the right of the middle; a shrine. Left over the edge.
  B  Upper gallery: smooth bronze, a Ringer; off its far end, down along the wall.
  C  Lower gallery: a shrine, the greaves (dash), a gap to dash over, two Ringers on bronze.
     Missing the gap lands on D: the long way.
  D  The hall floor: two Ringers among the columns, then both ways meet.
  E  A shrine, and the Warden under the low vault. The way down is not dug yet.
Casters and Bearers replace some of the Ringers in step 11.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FOUNDRY = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")

FLOOR1_H = 112
SHAFT_X, SHAFT_W = 55, 6
SHAFT_GAP = 28
W, H = 112, 72


def dig_floor1(p):
    lv = ldtk.level(p, "Floor1_BellTower")
    ldtk.paint(p, lv, "Materials", SHAFT_X, 104, SHAFT_W, FLOOR1_H - 104, "air")


def build_floor2(p):
    lv = ldtk.new_level(
        p, "Floor2_TuningHall", W, H, world_x=0, world_y=(FLOOR1_H + SHAFT_GAP) * ldtk.GRID
    )

    def mat(x, y, w, h, m):
        ldtk.paint(p, lv, "Materials", x, y, w, h, m)

    def put(entity, x, y, **fields):
        ldtk.place(p, lv, entity, x, y, **fields)

    # Shell: a thick roof with the shaft through it, walls, floor.
    mat(0, 0, W, 12, "stone")
    mat(0, 0, 2, H, "stone")
    mat(W - 2, 0, 2, H, "stone")
    mat(0, 66, W, 6, "stone")
    mat(SHAFT_X, 0, SHAFT_W, 12, "air")

    # A: the landing.
    mat(44, 24, 24, 2, "stone")
    put("PlayerStart", 58, 23)
    put("Bell", 52, 21)
    # Right of it the hall is solid, down to the vault over the Warden.
    mat(68, 12, 42, 38, "stone")
    for x, w in ((68, 42), (68, 5), (82, 5), (96, 5), (107, 3)):
        mat(x, 50, w, 2, "stone")
    for x, w in ((68, 5), (82, 5), (96, 5), (107, 3)):
        mat(x, 52, w, 1, "stone")

    # B: the upper gallery.
    mat(8, 30, 33, 2, "bronze")
    put("Enemy", 24, 29, kind="Ringer")

    # C: the lower gallery.
    mat(2, 42, 28, 2, "stone")
    put("Bell", 7, 39)
    put("Unlock", 16, 41, move="Dash")
    mat(40, 42, 20, 2, "bronze")
    put("Enemy", 48, 41, kind="Ringer")
    put("Enemy", 55, 41, kind="Ringer")

    # D: the hall floor.
    put("Enemy", 30, 65, kind="Ringer")
    put("Enemy", 46, 65, kind="Ringer")
    for x in (12, 26, 40, 54):
        put("Column", x, 45)

    # E: the Warden's ground.
    put("Bell", 72, 63)
    put("Enemy", 92, 65, kind="Warden")
    put("Column", 84, 53)
    put("Column", 98, 53)
    put("Exit", 106, 65)
    return lv


def main():
    p = ldtk.load(FOUNDRY)
    if any(lv["identifier"] == "Floor2_TuningHall" for lv in p["levels"]):
        if "--force" not in sys.argv:
            sys.exit("Floor2_TuningHall exists; the .ldtk file is the source now. --force to redo it.")
        p["levels"] = [lv for lv in p["levels"] if lv["identifier"] != "Floor2_TuningHall"]
    dig_floor1(p)
    lv = build_floor2(p)
    ldtk.save(p, FOUNDRY)
    if len(sys.argv) > 1 and sys.argv[-1].endswith(".png"):
        ldtk.preview(p, lv, sys.argv[-1], scale=8)
    print(f"wrote {FOUNDRY}")


if __name__ == "__main__":
    main()
