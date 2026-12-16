"""
Floor 5, the casting floor (docs/steps/14-casting-floor.md), and the shaft that joins floor 4
to it, in game/assets/levels/foundry.ldtk.

The .ldtk file is the source: edit it in LDtk or with ldtk.py. Running this again needs
--force and throws away edits to floor 5.

    python3 tools/ldtk/floor5_casting.py [--force] [preview.png]

Four galleries across the face of the great bell, each the other way (cells of 16 px, y down).
Written here as if she came in on the left; the whole floor is mirrored as it is placed,
because floor 4 lets her down on the right.
  1  The crown. A Moulder; a pit to dash over; stone steps, a
     Moulder and a Ringer on top; two drop hammers.
  2  SO THAT I MAY. A Stoker with a Moulder; a trench of 40 cells: hook, strike down three
     times, hook, with a Caster throwing from the far side and a Moulder behind it.
  3  HEAR IT. A Rigger over a trench, an island under a hammer, a bell to strike down on and
     one to hook; then a Bearer, a Moulder and a Caster at once.
  4  Under the mouth: a shrine, and the Listener. The way down is not dug yet.

No Caster within 14 cells of a shrine. Pits end in rods, which are molten cells in the file.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
FOUNDRY = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")
ABOVE, NAME = "Floor4_Furnaces", "Floor5_CastingFloor"
#: The shaft out of floor 4, in its own columns, and the row it starts at.
SHAFT_X, SHAFT_W, SHAFT_Y, SHAFT_GAP = 111, 6, 103, 28
W, H = 124, 140
DOWN = 8


def build(p, world_y):
    lv = ldtk.new_level(p, NAME, W, H, world_x=0, world_y=world_y)

    def mat(x, y, w, h, m):
        ldtk.paint(p, lv, "Materials", W - x - w, y + DOWN, w, h, m)

    def dig(x0, y0, x1, y1):
        mat(x0, y0, x1 - x0 + 1, y1 - y0 + 1, "air")

    def put(entity, x, y, **fields):
        ldtk.place(p, lv, entity, W - 1 - x, y + DOWN, **fields)

    def worker(kind, x, floor):
        put("Enemy", x, floor - 1, kind=kind)

    def pit(x, floor, width):
        dig(x, floor, x + width - 1, floor + 3)
        mat(x, floor + 4, width, 1, "molten")

    def trench(x, floor, width):
        """Deep enough to hang over on the longest rope."""
        dig(x, floor, x + width - 1, floor + 11)
        mat(x, floor + 12, width, 1, "molten")

    ldtk.paint(p, lv, "Materials", 0, 0, W, H, "stone")
    ldtk.paint(p, lv, "Materials", SHAFT_X, 0, SHAFT_W, DOWN + 11, "air")

    # 1: past the crown. A pit for the dash, then up stone steps.
    dig(2, 10, 121, 21)
    dig(58, 4, 121, 21)
    put("PlayerStart", 10, 21)
    put("Bell", 17, 19)
    worker("Moulder", 33, 22)
    pit(44, 22, 13)
    mat(60, 19, 5, 3, "stone")
    mat(65, 17, 4, 5, "stone")
    mat(69, 15, 22, 7, "stone")
    worker("Moulder", 79, 15)
    worker("Ringer", 86, 15)
    put("DropHammer", 97, 21, turn="First")
    put("DropHammer", 105, 21, turn="Third")
    dig(112, 22, 119, 27)

    # 2: the first line of it. Five bells and three throws: hook, strike down three times, hook,
    # with a Caster throwing.
    dig(2, 28, 121, 47)
    put("Bell", 108, 45)
    worker("Stoker", 95, 48)
    worker("Moulder", 90, 48)
    trench(40, 48, 40)
    for x, y in ((74, 41), (67, 47), (60, 47), (53, 47), (46, 41)):
        put("Anchor", x, y)
    worker("Caster", 36, 48)
    worker("Moulder", 31, 48)
    put("Bell", 22, 45)
    put("DropHammer", 16, 47, turn="Second")
    dig(4, 48, 11, 61)

    # 3: the second. A Rigger to swing from, an island under a hammer, a bell to come down
    # on, one to hook, and nothing to stand on after it. Then three at once.
    dig(2, 62, 121, 81)
    put("Bell", 16, 79)
    trench(28, 82, 17)
    put("Anchor", 33, 75)
    put("Enemy", 39, 74, kind="Rigger")
    put("DropHammer", 51, 81, turn="Second")
    trench(56, 82, 24)
    put("Anchor", 62, 81)
    put("Anchor", 70, 75)
    mat(88, 75, 18, 1, "timber")
    mat(84, 78, 4, 1, "timber")
    worker("Bearer", 85, 82)
    worker("Moulder", 92, 82)
    worker("Caster", 91, 75)
    put("Bell", 106, 79)
    dig(112, 82, 119, 95)

    # 4: under the mouth of it.
    dig(2, 96, 121, 117)
    put("Bell", 108, 115)
    worker("Warden", 62, 118)
    put("Exit", 10, 117)
    return lv


def main():
    args = sys.argv[1:]
    p = ldtk.load(FOUNDRY)
    have = any(lv["identifier"] == NAME for lv in p["levels"])
    if have and "--force" not in args:
        sys.exit(f"{NAME} exists; the .ldtk file is the source now. --force to redo it.")
    p["levels"] = [lv for lv in p["levels"] if lv["identifier"] != NAME]
    ldtk.add_decor_defs(p)
    above = ldtk.level(p, ABOVE)
    rows = above["pxHei"] // ldtk.GRID
    ldtk.paint(p, above, "Materials", SHAFT_X, SHAFT_Y, SHAFT_W, rows - SHAFT_Y, "air")
    lv = build(p, above["worldY"] + (rows + SHAFT_GAP) * ldtk.GRID)
    ldtk.save(p, FOUNDRY)
    if args and args[-1].endswith(".png"):
        ldtk.preview(p, lv, args[-1], scale=8)
    print(f"wrote {FOUNDRY}")


if __name__ == "__main__":
    main()
