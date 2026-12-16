"""
Floor 6, the founder's pit (docs/steps/15-founder.md), and the shaft that joins floor 5 to it,
in game/assets/levels/foundry.ldtk.

The .ldtk file is the source: edit it in LDtk or with ldtk.py. Running this again needs
--force and throws away edits to floor 6.

    python3 tools/ldtk/floor6_pit.py [--force] [preview.png]

Cells of 16 px, y down. She comes down on the right. A shrine, the near rim with the founder at
its edge, then the great bell on its rope over the pit, and a far rim only a jump off the bell
reaches. Two ledges low in the walls for who falls wide; under the bell there is nothing.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
FOUNDRY = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")
ABOVE, NAME = "Floor5_CastingFloor", "Floor6_Pit"
#: The shaft out of floor 5, in its own columns, and the row it starts at.
SHAFT_X, SHAFT_W, SHAFT_Y, SHAFT_GAP = 111, 6, 126, 28
W, H = 124, 118
VAULT, RIM, BELL, FLOOR = 20, 54, 54, 112


def build(p, world_y):
    lv = ldtk.new_level(p, NAME, W, H, world_x=0, world_y=world_y)

    def mat(x, y, w, h, m):
        ldtk.paint(p, lv, "Materials", x, y, w, h, m)

    mat(0, 0, W, H, "stone")
    mat(SHAFT_X, 0, SHAFT_W, VAULT, "air")
    mat(12, VAULT, 110, RIM - VAULT, "air")
    # The well, undercut on both sides so that the bell can swing under the rims.
    mat(33, RIM, 44, 5, "air")
    mat(12, RIM + 5, 86, FLOOR - RIM - 5, "air")
    mat(12, RIM + 30, 6, 1, "timber")
    mat(92, RIM + 30, 6, 1, "timber")
    ldtk.place(p, lv, "PlayerStart", 113, RIM - 1)
    ldtk.place(p, lv, "Bell", 106, RIM - 3)
    ldtk.place(p, lv, "Enemy", 79, RIM - 1, kind="Warden")
    ldtk.place(p, lv, "SwingBell", BELL, RIM)
    # Nothing leads on from here; the fight ends it. This is only where he stands.
    ldtk.place(p, lv, "Exit", 15, RIM - 1)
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
