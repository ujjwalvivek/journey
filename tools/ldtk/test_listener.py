"""Step 14's test room in dev.ldtk: a Moulder alone, a Moulder with a Ringer, two with a Caster, the Listener."""

import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import ldtk

PATH = "game/assets/levels/dev.ldtk"
NAME = "Test_Listener"
COLS, ROWS = 200, 40
FLOOR = 28  # first row of stone


def main():
    project = ldtk.load(PATH)
    ldtk.add_decor_defs(project)
    project["levels"] = [l for l in project["levels"] if l["identifier"] != NAME]
    below = max(l["worldY"] + l["pxHei"] for l in project["levels"]) + 64
    level = ldtk.new_level(project, NAME, COLS, ROWS, 0, below)

    def put(name, x, **fields):
        ldtk.place(project, level, name, x, FLOOR - 1, **fields)

    ldtk.paint(project, level, "Materials", 0, 0, COLS, ROWS, "stone")
    ldtk.paint(project, level, "Materials", 2, 6, COLS - 4, FLOOR - 6, 0)
    put("PlayerStart", 5)
    for x in (8, 52, 92, 140):
        ldtk.place(project, level, "Bell", x, FLOOR - 4)
    put("Enemy", 28, kind="Moulder")
    put("Enemy", 72, kind="Moulder")
    put("Enemy", 78, kind="Ringer")
    put("Enemy", 108, kind="Moulder")
    put("Enemy", 115, kind="Moulder")
    put("Enemy", 124, kind="Caster")
    put("Enemy", 162, kind="Warden")
    ldtk.save(project, PATH)


main()
