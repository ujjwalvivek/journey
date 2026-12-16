"""Step 22's test room in dev.ldtk: every small animal in one walk, left to right.

Pigeons, a mouse, moths, bats, the cat, rats, moths beside a drop hammer, and the pit's
moth, which leaves when the Ringer at the end starts to fight.
"""

import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import ldtk

PATH = "game/assets/levels/dev.ldtk"
NAME = "Test_Animals"
COLS, ROWS = 196, 36
CEILING, FLOOR = 9, 24  # the last row of stone above, the first below


def main():
    project = ldtk.load(PATH)
    ldtk.add_decor_defs(project)
    ldtk.add_animal_defs(project)
    project["levels"] = [l for l in project["levels"] if l["identifier"] != NAME]
    below = max(l["worldY"] + l["pxHei"] for l in project["levels"]) + 64
    level = ldtk.new_level(project, NAME, COLS, ROWS, 0, below)

    def mat(x, y, w, h, m):
        ldtk.paint(project, level, "Materials", x, y, w, h, m)

    def put(name, x, y=FLOOR - 1, **fields):
        ldtk.place(project, level, name, x, y, **fields)

    mat(0, 0, COLS, ROWS, "stone")
    mat(2, CEILING + 1, COLS - 4, FLOOR - CEILING - 1, 0)
    put("PlayerStart", 8)
    for x in (12, 114, 162):
        put("Bell", x, FLOOR - 3)

    # Somewhere for the pigeons to go: a ledge, and a pier with beams.
    mat(36, 18, 8, 1, "timber")
    mat(52, CEILING + 1, 2, 7, "stone")
    put("Animal", 28, kind="Pigeons")
    for x, y in ((40, 17), (49, 13), (4, 15)):
        put("Animal", x, y, kind="Perch")

    put("Animal", 68, kind="Mouse")
    put("Animal", 65, kind="Hole")
    put("Animal", 80, kind="Moths")
    # A lower piece of ceiling, so that the bats are in view.
    mat(88, CEILING + 1, 14, 5, "stone")
    put("Animal", 95, CEILING + 5, kind="Bats")
    put("Animal", 107, kind="Cat")
    put("Animal", 110, kind="Moths")
    put("Animal", 132, kind="Rats")
    put("Animal", 126, kind="Hole")
    put("Animal", 140, kind="Hole")
    put("DropHammer", 150, turn="First")
    put("Animal", 156, kind="Moths")
    put("Animal", 172, kind="Moth")
    put("Enemy", 184, kind="Ringer")
    ldtk.save(project, PATH)


main()
