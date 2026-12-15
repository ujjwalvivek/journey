"""
Floor 2, the tuning hall, as designed in step 11 (docs/steps/11-tuning-hall.md). Takes
the place of the blockout from floor2_blockout.py in game/assets/levels/foundry.ldtk.

The .ldtk file is the source: edit it in LDtk or with ldtk.py. Running this again needs
--force and throws away edits to floor 2.

    python3 tools/ldtk/floor2_hall.py [--force] [preview.png]

Top to bottom (cells of 16 px, y down):
  A  The landing under the shaft; a shrine. Left along the gallery, the only way.
  B  Upper gallery, bronze: one Caster at its far end, and room to learn its drops.
  C  Lower gallery: a shrine, the greaves, a gap only a dash clears, a Ringer and a Caster
     on the far side. Missing the gap lands on D.
  D  The hall floor: a shrine, a Bearer alone, then a Ringer. Down at the left.
  E  The lower hall: a shrine on a ledge, then over to the far deck, where a Caster
     stands: by the three bells, up off the Bearer on the floor, or by the timber steps.
  F  A shrine on the deck, then down to the Warden. The way down is not dug yet.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FOUNDRY = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")
NAME = "Floor2_TuningHall"
SHAFT_X, SHAFT_W = 55, 6
W, H = 112, 108


def build(p, world_y):
    lv = ldtk.new_level(p, NAME, W, H, world_x=0, world_y=world_y)

    def mat(x, y, w, h, m):
        ldtk.paint(p, lv, "Materials", x, y, w, h, m)

    def put(entity, x, y, **fields):
        ldtk.place(p, lv, entity, x, y, **fields)

    def worker(kind, x, y):
        put("Enemy", x, y, kind=kind)

    # Shell, and the mass on the right down to the Warden's vault.
    mat(0, 0, W, 12, "stone")
    mat(0, 0, 2, H, "stone")
    mat(W - 2, 0, 2, H, "stone")
    mat(0, 94, W, 14, "stone")
    mat(68, 12, 42, 64, "stone")
    mat(SHAFT_X, 0, SHAFT_W, 12, "air")

    # Workers are listed in the order they are saved in: the Warden stays sixth.
    # A, B: the landing, and the gallery that joins it.
    mat(44, 24, 24, 8, "stone")
    put("PlayerStart", 58, 23)
    put("Bell", 52, 21)
    mat(8, 30, 36, 2, "bronze")
    worker("Caster", 14, 29)
    put("Lathe", 34, 29)

    # C: the greaves and the gap.
    mat(2, 42, 28, 2, "stone")
    put("Bell", 7, 39)
    put("Unlock", 16, 41, move="Dash")
    put("Lathe", 23, 41)
    mat(45, 42, 15, 2, "bronze")
    worker("Ringer", 49, 41)
    worker("Caster", 56, 41)

    # D: the hall floor, open at the left.
    mat(14, 66, 54, 2, "stone")
    put("Bell", 64, 63)
    worker("Ringer", 24, 65)
    worker("Bearer", 42, 65)
    for x in (18, 27, 48, 57):
        put("Column", x, 45)
    put("Cart", 34, 65)
    put("Lathe", 53, 65)

    # F: the Warden's ground, under a low ribbed vault.
    worker("Warden", 92, 93)
    for x, w in ((68, 5), (82, 5), (96, 5), (107, 3)):
        mat(x, 76, w, 2, "stone")
    for x, w in ((68, 3), (83, 3), (97, 3), (108, 2)):
        mat(x, 78, w, 1, "stone")
    put("Column", 84, 80)
    put("Column", 98, 80)
    put("Lathe", 77, 93)
    put("Exit", 106, 93)

    # E: the ledge, the floor, the deck.
    mat(2, 80, 14, 2, "stone")
    put("Bell", 8, 77)
    for x, y in ((22, 73), (29, 72), (36, 73)):
        put("Anchor", x, y)
    mat(17, 89, 6, 1, "timber")
    mat(24, 84, 7, 1, "timber")
    mat(42, 84, 26, 2, "bronze")
    mat(62, 86, 6, 8, "bronze")
    worker("Bearer", 37, 93)
    worker("Caster", 54, 83)
    worker("Ringer", 20, 93)
    put("Cart", 50, 93)
    put("Column", 20, 70)
    put("Column", 33, 70)
    put("Bell", 64, 81)
    return lv


def main():
    args = sys.argv[1:]
    p = ldtk.load(FOUNDRY)
    old = ldtk.level(p, NAME)
    if any(e["identifier"] == "Lathe" for e in p["defs"]["entities"]) and "--force" not in args:
        sys.exit(f"{NAME} is already this one; the .ldtk file is the source. --force to redo it.")
    ldtk.add_decor_defs(p)
    p["levels"] = [lv for lv in p["levels"] if lv["identifier"] != NAME]
    lv = build(p, old["worldY"])
    ldtk.save(p, FOUNDRY)
    if args and args[-1].endswith(".png"):
        ldtk.preview(p, lv, args[-1], scale=8)
    print(f"wrote {FOUNDRY}")


if __name__ == "__main__":
    main()
