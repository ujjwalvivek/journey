"""The workshop's own level (workshop.ldtk), never in the floor list: the tuning room.
Built on the foundry's definitions and painted as the drawing floor (art/drawing.rs). The benchmark needs no
level: it is played on the floors themselves.

Left to right, all on one floor line (cells of 16 px, y down):
  A  A shrine and a flat run, to feel speed, stopping and the dash.
  B  Four gaps, 3, 5, 7 and 9 cells across and shallow: missing one costs a hop out.
  C  A shaft four cells across: in under the wall that hangs from the vault, up by wall jumps
     and out over the other. Back again by that one's outer face.
  D  Off its top on to three hooks in a line over the hall, down to a bronze landing.
  E  The fighting floor: one of each worker, met one at a time, with a shrine after every
     second.
  F  Three of them together.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import ldtk  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FOUNDRY = os.path.join(ROOT, "game", "assets", "levels", "foundry.ldtk")
PATH = os.path.join(ROOT, "game", "assets", "levels", "workshop.ldtk")

W, H, GROUND = 330, 42, 35
GAPS = (3, 5, 7, 9)
# Far enough apart that each is met alone: the Caster sees 14 cells.
WORKERS = ("Ringer", "Bearer", "Caster", "Rigger", "Stoker", "Moulder")
APART = 25


def room(p):
    lv = ldtk.new_level(p, "Workshop_Playground", W, H)

    def mat(x, y, w, h, m="stone"):
        ldtk.paint(p, lv, "Materials", x, y, w, h, m)

    def put(entity, x, y, **fields):
        ldtk.place(p, lv, entity, x, y, **fields)

    mat(0, 0, W, 4)
    mat(0, 0, 2, H)
    mat(W - 2, 0, 2, H)
    mat(0, GROUND, W, H - GROUND)

    # A
    put("Bell", 6, GROUND - 2)
    put("PlayerStart", 10, GROUND - 1)
    # B
    x = 36
    for gap in GAPS:
        mat(x, GROUND, gap, 3, "air")
        x += gap + 7
    # C
    left = x + 2
    mat(left, 4, 3, GROUND - 9)
    mat(left + 7, 15, 3, GROUND - 15)
    top = left + 10
    # D
    for i in range(3):
        put("Anchor", top + 7 + i * 7, 13)
    mat(top + 25, 20, 10, 1, "bronze")
    # E
    fight = top + 38
    put("Bell", fight, GROUND - 2)
    x = fight + 14
    for n, kind in enumerate(WORKERS):
        if kind == "Rigger":
            mat(x - 6, 17, 13, 1, "bronze")
            put("Enemy", x, GROUND - 8, kind=kind)
        else:
            put("Enemy", x, GROUND - 1, kind=kind)
        if n % 2:
            put("Bell", x + APART // 2, GROUND - 2)
        x += APART
    # F
    for dx, kind in ((4, "Ringer"), (10, "Bearer"), (17, "Caster")):
        put("Enemy", x + dx, GROUND - 1, kind=kind)
    print("gaps from 36, shaft at", left, "hooks from", top + 7, "fight from", fight, "to", W - 2)


def main():
    p = ldtk.load(FOUNDRY)
    p["levels"] = []
    room(p)
    ldtk.save(p, PATH)


if __name__ == "__main__":
    main()
