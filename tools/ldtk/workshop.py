"""The workshop's own level (workshop.ldtk), never in the floor list: the tuning playground.
Built on the foundry's definitions and cut from its floors, so every material and entity is the
same. The benchmark needs no level of its own: it runs cuts of the floors themselves."""

import copy
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import ldtk

FOUNDRY = "game/assets/levels/foundry.ldtk"
PATH = "game/assets/levels/workshop.ldtk"


# The rooms she tunes in are cut whole from the real floors, so they look like the game: the Pit's
# lower gallery for the workers, the Tuning Hall's bottom hall for running, jumping and grappling,
# and the Chain Shafts' shaft for wall jumps.
DROP = {"PlayerStart", "Exit", "Unlock", "Offering", "SwingBell"}


def lift(project, source, level, x, y, w, h, dx, dy, keep=lambda e: True):
    """Copy cells x..x+w, y..y+h of a foundry floor into the level, moved by dx, dy, with the
    entities that stand in them."""
    src = ldtk._layer(source, "Materials")
    for cy in range(y, y + h):
        for cx in range(x, x + w):
            value = src["intGridCsv"][cy * src["__cWid"] + cx]
            ldtk.paint(project, level, "Materials", cx + dx, cy + dy, 1, 1, value)
    into = ldtk._layer(level, "Entities")
    for e in ldtk._layer(source, "Entities")["entityInstances"]:
        gx, gy = e["__grid"]
        fields = {f["__identifier"]: f["__value"] for f in e["fieldInstances"]}
        if not (x <= gx < x + w and y <= gy < y + h):
            continue
        if e["__identifier"] in DROP or fields.get("kind") == "Warden" or not keep(e):
            continue
        e = copy.deepcopy(e)
        e["iid"] = ldtk._iid()
        e["__grid"] = [gx + dx, gy + dy]
        e["px"] = [e["px"][0] + dx * ldtk.GRID, e["px"][1] + dy * ldtk.GRID]
        e["__worldX"] = level["worldX"] + e["px"][0]
        e["__worldY"] = level["worldY"] + e["px"][1]
        into["entityInstances"].append(e)


def playground(project, foundry):
    """Three rooms side by side on one floor line: the workers' gallery, the run, and the shaft."""
    cols, rows, ground = 212, 50, 44
    level = ldtk.new_level(project, "Workshop_Playground", cols, rows, 0, 0)

    def mat(x, y, w, h, value="stone"):
        ldtk.paint(project, level, "Materials", x, y, w, h, value)

    def put(name, x, y, **fields):
        ldtk.place(project, level, name, x, y, **fields)

    mat(0, 0, cols, rows)

    # The Pit's lower gallery, cleared of its own workers: one of each kind instead, far enough
    # apart to meet one at a time.
    pit = ldtk.level(foundry, "Floor6_Pit")
    lift(project, pit, level, 10, 90, 88, 24, -10, ground - 112, lambda e: e["__identifier"] != "Enemy")
    for i, kind in enumerate(("Ringer", "Caster", "Bearer", "Rigger", "Stoker", "Moulder")):
        put("Enemy", 12 + i * 12, ground - 1, kind=kind)
    for x in (6, 30, 54, 78):
        put("Column", x, ground - 21)
    put("Bell", 4, ground - 4)

    # The Tuning Hall's bottom hall: a long run, boards to jump through, bronze steps and three
    # hooks overhead. Its way up to the floor above and its exit pit are closed.
    hall = ldtk.level(foundry, "Floor2_TuningHall")
    lift(project, hall, level, 2, 66, 108, 31, 86, ground - 94, lambda e: e["__identifier"] != "Enemy")
    mat(88, ground - 28, 12, 2)
    mat(88 + 101, ground, 6, 3)
    put("PlayerStart", 108, ground - 1)

    # The Chain Shafts' shaft, six cells across between stone walls, with a landing on top. She
    # climbs the hall's end wall to reach it.
    shafts = ldtk.level(foundry, "Floor3_ChainShafts")
    lift(project, shafts, level, 96, 52, 16, 46, 100, ground - 96, lambda e: e["__identifier"] != "Enemy")
    mat(196, ground, 2, 2)
    put("Bell", 200, ground - 96 + 64)
    put("Anchor", 203, ground - 96 + 58)


def main():
    foundry = ldtk.load(FOUNDRY)
    project = ldtk.load(FOUNDRY)
    project["levels"] = []
    playground(project, foundry)
    ldtk.save(project, PATH)


main()
