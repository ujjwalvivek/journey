"""The down strike's test room (step 13) in dev.ldtk: workers and bells to bounce off, three pours, one vent."""

import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import ldtk

PATH = "game/assets/levels/dev.ldtk"
NAME = "Test_Strike"
COLS, ROWS = 190, 48
FLOOR = 30  # first row of stone


def main():
    project = ldtk.load(PATH)
    ldtk.add_decor_defs(project)
    project["levels"] = [l for l in project["levels"] if l["identifier"] != NAME]
    below = max(l["worldY"] + l["pxHei"] for l in project["levels"]) + 64
    level = ldtk.new_level(project, NAME, COLS, ROWS, 0, below)

    def stone(x, y, w, h, value="stone"):
        ldtk.paint(project, level, "Materials", x, y, w, h, value)

    def put(name, x, y, **fields):
        ldtk.place(project, level, name, x, y, **fields)

    stone(0, 0, COLS, ROWS)
    stone(2, 4, COLS - 4, FLOOR - 4, 0)

    # One: alone with a Ringer, flat ground.
    put("PlayerStart", 5, FLOOR - 1)
    put("Bell", 8, FLOOR - 4)
    put("Enemy", 24, FLOOR - 1, kind="Ringer")

    # Two: standing metal, and bells level with the edge to come down on. The metal is deep
    # enough below that she can also hang from them on the longest rope.
    stone(36, FLOOR, 34, 14, 0)
    stone(36, FLOOR + 12, 34, 2, "molten")
    for x in (41, 48, 55, 62):
        put("Anchor", x, FLOOR - 1)

    # Three: three pits, each with its own ladle and its own turn, too wide for a plain jump.
    # Islands between them stand over the high mark.
    put("Bell", 74, FLOOR - 4)
    for x, turn in ((80, "First"), (100, "Second"), (119, "Third")):
        stone(x, FLOOR, 13, 6, 0)
        ldtk.place(project, level, "Pour", x, FLOOR, size=(13, 6), turn=turn)
        put("Ladle", x + 6, 20)  # in sight from either edge
    stone(93, FLOOR - 1, 7, 1)
    stone(113, FLOOR - 1, 6, 1)
    put("Enemy", 97, FLOOR - 2, kind="Ringer")
    put("Enemy", 116, FLOOR - 2, kind="Caster")

    # Four: the vent, up to a ledge.
    put("Bell", 136, FLOOR - 4)
    put("Vent", 141, FLOOR - 1)
    stone(149, FLOOR - 8, 39, 8)
    top = FLOOR - 8

    # Five: three at once.
    put("Bell", 153, top - 4)
    put("Enemy", 166, top - 1, kind="Ringer")
    put("Enemy", 173, top - 1, kind="Bearer")
    put("Enemy", 181, top - 1, kind="Caster")
    ldtk.save(project, PATH)


main()
