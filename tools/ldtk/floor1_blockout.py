"""
First blockout of floor 1, the bell tower (docs/LEVELS.md), written into a new
game/assets/levels/foundry.ldtk.

Run once to create the project. After that the .ldtk file is the source: edit it
in LDtk or with ldtk.py, and do not rerun this script, or those edits are lost.

    python3 tools/ldtk/floor1_blockout.py [--force]

The opening, top to bottom (cells of 16 px, y down):
  A  Loft: start, the tuner's bell, walk right and drop through the floor.
  B  Bell frame: two beams zig-zag down to a stone landing on the right, first Ringer.
  C  The drop: grapple left across three hanging bells to a far ledge.
     Falling takes the long way, through D.
  D  Lower floor: two Ringers on smooth bronze (no wall grab).
  E  Shaft: both routes meet and wall-slide down, a Ringer at the bottom, the exit.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")

W, H = 64, 112


def build():
    p = ldtk.new_project()
    lv = ldtk.new_level(p, "Floor1_BellTower", W, H)

    def mat(x, y, w, h, m):
        ldtk.paint(p, lv, "Materials", x, y, w, h, m)

    def put(entity, x, y, **fields):
        ldtk.place(p, lv, entity, x, y, **fields)

    # Tower shell: roof and outer walls.
    mat(0, 0, W, 2, "stone")
    mat(0, 0, 2, H, "stone")
    mat(W - 2, 0, 2, H, "stone")

    # A: loft. Floor ends at x=40; the drop is on the right.
    mat(2, 14, 38, 2, "stone")
    put("PlayerStart", 6, 13)
    put("Bell", 10, 11)
    put("Anchor", 51, 7)  # a bell hanging over the drop, out of reach for now

    # B: bell frame. Beams step down to the first landing, on the right.
    mat(40, 22, 12, 1, "timber")  # catches the drop from the loft
    mat(54, 28, 8, 1, "timber")  # further right and down; turn back left from here
    mat(34, 36, 28, 2, "stone")
    put("Enemy", 48, 35, kind="Ringer")
    put("Bell", 57, 33)
    # (added later with add_unlock_defs) put("Unlock", 38, 35, move="Hook"): she gains the hook here

    # C: the drop, leftward. Three hanging bells, each within grapple reach (9 cells)
    # of the last, carry you from the landing's left edge to the far ledge.
    # Falling lands on floor D below: the long way, through a fight.
    put("Anchor", 28, 31)
    put("Anchor", 20, 32)
    put("Anchor", 12, 31)
    mat(2, 40, 7, 2, "stone")

    # D: lower floor of smooth bronze (no wall grab), two Ringers.
    mat(14, 66, 48, 2, "bronze")
    put("Enemy", 30, 65, kind="Ringer")
    put("Enemy", 42, 65, kind="Ringer")

    # E: shaft on the left, between the tower wall and a brick wall. Both routes
    # end here: from the far ledge (drop past its edge) or off floor D's left end.
    mat(14, 68, 2, 30, "brick")
    mat(2, 76, 5, 1, "timber")
    mat(8, 86, 6, 1, "timber")
    mat(2, 96, 4, 1, "timber")
    mat(2, 104, W - 4, 3, "stone")
    put("Enemy", 26, 103, kind="Ringer")
    put("Bell", 6, 101)
    put("Exit", 58, 103)
    return p


def main():
    if os.path.exists(OUT) and "--force" not in sys.argv:
        sys.exit(f"{OUT} exists; it is the source now. Use --force to overwrite it.")
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    ldtk.save(build(), OUT)
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
