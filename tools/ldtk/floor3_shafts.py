"""
Floor 3, the chain shafts (docs/steps/12-chain-shafts.md), and the shaft that joins floor 2
to it, in game/assets/levels/foundry.ldtk.

The .ldtk file is the source: edit it in LDtk or with ldtk.py. Running this again needs
--force and throws away edits to floor 3.

    python3 tools/ldtk/floor3_shafts.py [--force] [preview.png]

Top right to bottom left (cells of 16 px, y down):
  1  The landing, the long cape, one bell over molten metal.
  2  A ledge with a Rigger over it, alone.
  3  The hammer hall: three hammers with a Ringer among them, a Caster at the end, and a
     hammer to ride up to the way on.
  4  A pit and a pair of counterweights.
  5  Two bells over a pit, a Rigger swinging through them.
  6  A platform: a Bearer, a Ringer and a Rigger.
  7  Counterweights the other way, with a Caster on the far side.
  8  A shrine, then the Warden, on a chain over a bowl of stone. The way down is not dug yet.

The bells hang where the crossing test (player.rs) found most ways across them; a Rigger's ceiling is at most 15 cells over the floor; a hammer needs 20 for a full fall.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FOUNDRY = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")
ABOVE, NAME = "Floor2_TuningHall", "Floor3_ChainShafts"
SHAFT_X, SHAFT_W, SHAFT_GAP = 103, 6, 28
W, H = 112, 126


def build(p, world_y):
    lv = ldtk.new_level(p, NAME, W, H, world_x=0, world_y=world_y)

    def mat(x, y, w, h, m):
        ldtk.paint(p, lv, "Materials", x, y, w, h, m)

    def dig(x0, y0, x1, y1):
        """Clear cells x0..x1, y0..y1, both ends included."""
        mat(x0, y0, x1 - x0 + 1, y1 - y0 + 1, "air")

    def put(entity, x, y, **fields):
        ldtk.place(p, lv, entity, x, y, **fields)

    def worker(kind, x, y):
        put("Enemy", x, y, kind=kind)

    mat(0, 0, W, H, "stone")
    dig(SHAFT_X, 0, SHAFT_X + SHAFT_W - 1, 9)

    # 1, 2: the landing, the first bell, the first Rigger.
    dig(60, 10, 109, 21)
    dig(60, 22, 94, 23)
    dig(80, 24, 94, 30)
    mat(80, 31, 15, 3, "molten")
    put("PlayerStart", 106, 21)
    put("Bell", 102, 19)
    put("Unlock", 98, 21, move="Swing")
    put("Anchor", 86, 16)
    put("Bell", 75, 21)
    worker("Rigger", 67, 17)

    # 3: the hammer hall, and the ledge over its far end.
    dig(54, 15, 59, 47)
    dig(16, 28, 59, 47)
    dig(2, 28, 15, 36)
    put("Bell", 57, 45)
    for x, turn in ((49, "First"), (42, "Second"), (35, "Third"), (19, "First")):
        put("DropHammer", x, 47, turn=turn)
    worker("Ringer", 39, 47)
    worker("Caster", 26, 47)
    put("Bell", 11, 34)
    dig(2, 37, 7, 65)

    # 4: the first counterweights.
    dig(2, 52, 52, 65)
    dig(15, 66, 38, 77)
    mat(15, 78, 24, 3, "molten")
    put("Bell", 10, 63)
    put("Counterweight", 30, 61)
    put("Bell", 46, 63)

    # 5: two bells and the Rigger between them.
    dig(53, 52, 80, 77)
    mat(53, 78, 28, 3, "molten")
    put("Anchor", 61, 61)
    put("Anchor", 72, 61)
    worker("Rigger", 66, 59)

    # 6: the platform.
    dig(81, 54, 109, 67)
    put("Bell", 84, 65)
    worker("Bearer", 93, 67)
    worker("Ringer", 101, 67)
    worker("Rigger", 96, 61)
    dig(104, 68, 109, 95)

    # 7: back the other way.
    dig(56, 84, 109, 95)
    dig(74, 96, 97, 106)
    mat(74, 107, 24, 3, "molten")
    put("Bell", 106, 93)
    put("Counterweight", 84, 91)
    worker("Caster", 64, 95)
    worker("Ringer", 59, 95)

    # 8: down to the Warden's bowl. Its floor follows the swing of the chain.
    dig(50, 90, 55, 108)
    dig(40, 100, 55, 108)
    put("Bell", 50, 106)
    cx, bolt, reach = 26, 102, 14.5
    for dx in range(-13, 14):
        floor = max(109, bolt + int(round(math.sqrt(reach**2 - dx**2))))
        if abs(dx) <= 3:
            dig(cx + dx, bolt, cx + dx, bolt + 16)
            mat(cx + dx, bolt + 17, 1, 3, "molten")
        else:
            dig(cx + dx, bolt, cx + dx, floor - 1)
    dig(4, 100, 12, 108)
    worker("Warden", cx, 111)
    put("Exit", 6, 108)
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
    ldtk.paint(p, above, "Materials", SHAFT_X, 94, SHAFT_W, rows - 94, "air")
    lv = build(p, above["worldY"] + (rows + SHAFT_GAP) * ldtk.GRID)
    ldtk.save(p, FOUNDRY)
    if args and args[-1].endswith(".png"):
        ldtk.preview(p, lv, args[-1], scale=8)
    print(f"wrote {FOUNDRY}")


if __name__ == "__main__":
    main()
