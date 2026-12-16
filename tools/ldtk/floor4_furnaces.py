"""
Floor 4, the furnaces (docs/steps/13-furnaces.md), and the shaft that joins floor 3 to it, in
game/assets/levels/foundry.ldtk.

The .ldtk file is the source: edit it in LDtk or with ldtk.py. Running this again needs
--force and throws away edits to floor 4.

    python3 tools/ldtk/floor4_furnaces.py [--force] [preview.png]

A great S, top left to bottom right (cells of 16 px, y down):
  1  The landing, the pauldron, and a ledge too high to jump to with a bell hung under it.
  2  A Stoker alone, then two ladles with a Caster and a Ringer on the islands.
  3  The standing pit: the tower's dented bell goes in. A long drop after it.
  4  A Stoker, a Ringer and a Bearer at once, going left.
  5  Four bells over deep metal.
  6  A vent up to a Stoker and a Rigger, and down the far side.
  7  Two ladles, going right, a Bearer between them and a Caster beyond.
  8  A shrine, and the Warden's pit. The way down is not dug yet.

A bell over metal needs the longest rope and her height under it (12 cells). A pit is 13 wide:
more than a jump, less than a jump and a dash. A ladle's lip is in sight from both edges.
No Caster within 14 cells of a shrine: it would have her every time she came back.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
FOUNDRY = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")
ABOVE, NAME = "Floor3_ChainShafts", "Floor4_Furnaces"
SHAFT_X, SHAFT_W, SHAFT_GAP = 4, 6, 28
W, H = 124, 116
# The shaft's dark reaches ten rows into a floor: everything below the shaft is this much lower.
DOWN = 8


def build(p, world_y):
    lv = ldtk.new_level(p, NAME, W, H, world_x=0, world_y=world_y)

    def mat(x, y, w, h, m):
        ldtk.paint(p, lv, "Materials", x, y + DOWN, w, h, m)

    def dig(x0, y0, x1, y1):
        """Clear cells x0..x1, y0..y1, both ends included."""
        mat(x0, y0, x1 - x0 + 1, y1 - y0 + 1, "air")

    def put(entity, x, y, **fields):
        ldtk.place(p, lv, entity, x, y + DOWN, **fields)

    def worker(kind, x, y):
        put("Enemy", x, y, kind=kind)

    def pit(x, floor, turn, width=13, deep=6):
        dig(x, floor, x + width - 1, floor + deep - 1)
        put("Pour", x, floor, size=(width, deep), turn=turn)
        put("Ladle", x + width // 2, floor - 10)

    mat(0, -DOWN, W, H, "stone")
    dig(SHAFT_X, -DOWN, SHAFT_X + SHAFT_W - 1, 9)

    # 1: the landing. The ledge's face is bronze: nothing to climb.
    dig(2, 10, 29, 23)
    put("PlayerStart", 6, 23)
    put("Bell", 11, 21)
    put("Unlock", 16, 23, move="DownStrike")
    put("Anchor", 24, 19)
    mat(30, 16, 1, 8, "bronze")

    # 2: along the top.
    dig(30, 8, 47, 15)
    dig(42, 3, 119, 15)
    worker("Stoker", 41, 15)
    put("Bell", 45, 13)
    pit(49, 16, "First")
    mat(62, 15, 7, 1, "stone")
    worker("Caster", 66, 15 - 1)
    pit(69, 16, "Second")
    mat(82, 15, 6, 1, "stone")
    worker("Ringer", 84, 15 - 1)

    # 3: the standing pit, then down.
    put("Bell", 91, 13)
    dig(96, 16, 109, 21)
    mat(96, 20, 14, 3, "molten")
    put("Offering", 103, 20)
    dig(114, 16, 119, 53)

    # 4: three at once.
    dig(84, 42, 119, 53)
    put("Bell", 117, 51)
    worker("Stoker", 107, 53)
    worker("Ringer", 101, 53)
    worker("Bearer", 98, 53)

    # 5: four bells. The same spacing as the test room's, the other way round.
    dig(50, 40, 83, 65)
    mat(50, 66, 34, 3, "molten")
    put("Bell", 86, 51)
    for x in (78, 71, 64, 57):
        put("Anchor", x, 53)

    # 6: steam up to a ledge, and off the far end of it.
    dig(36, 33, 49, 53)
    dig(4, 33, 35, 45)
    put("Bell", 47, 51)
    put("Vent", 43, 53)
    worker("Stoker", 25, 45)
    worker("Rigger", 18, 38)
    dig(4, 46, 9, 77)

    # 7: ladles again, going right.
    dig(4, 62, 48, 77)
    put("Bell", 7, 75)
    pit(14, 78, "First")
    mat(27, 77, 7, 1, "stone")
    worker("Bearer", 31, 77 - 1)
    pit(34, 78, "Third")
    worker("Caster", 47, 77)

    # 8: the way in, the Warden's pit. Iron plates over it: the low ones go under when the
    # ladle pours, the high ones do not.
    dig(47, 72, 63, 77)
    put("Bell", 61, 75)
    dig(64, 74, 119, 94)
    put("Bell", 66, 92)
    dig(70, 95, 103, 99)
    mat(70, 100, 34, 5, "molten")
    for x, y, w in ((72, 98, 5), (78, 95, 5), (87, 98, 5), (93, 95, 5), (99, 98, 4)):
        mat(x, y, w, 1, "timber")
    put("Pour", 70, 97, size=(34, 3), turn="First")
    put("Ladle", 83, 85)
    worker("Warden", 92, 99)
    put("Exit", 114, 94)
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
    ldtk.paint(p, above, "Materials", SHAFT_X, 109, SHAFT_W, rows - 109, "air")
    lv = build(p, above["worldY"] + (rows + SHAFT_GAP) * ldtk.GRID)
    ldtk.save(p, FOUNDRY)
    if args and args[-1].endswith(".png"):
        ldtk.preview(p, lv, args[-1], scale=8)
    print(f"wrote {FOUNDRY}")


if __name__ == "__main__":
    main()
