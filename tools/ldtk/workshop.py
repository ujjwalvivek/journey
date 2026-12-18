"""The workshop's own levels (workshop.ldtk), never in the floor list: the tuning playground and
the benchmark run. Built on the foundry's definitions, so every material and entity is the same."""

import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import ldtk

FOUNDRY = "game/assets/levels/foundry.ldtk"
PATH = "game/assets/levels/workshop.ldtk"


def playground(project):
    """Flat ground to run on, rulers to jump against, a shaft, hooks, one-way boards and one
    worker of each kind, all on one screen's height."""
    cols, rows, floor = 170, 40, 32
    level = ldtk.new_level(project, "Workshop_Playground", cols, rows, 0, 0)

    def mat(x, y, w, h, value="stone"):
        ldtk.paint(project, level, "Materials", x, y, w, h, value)

    def put(name, x, y, **fields):
        ldtk.place(project, level, name, x, y, **fields)

    mat(0, 0, cols, rows)
    mat(2, 3, cols - 4, floor - 3, 0)

    # A: a long flat run from the spawn.
    put("PlayerStart", 4, floor - 1)
    put("Bell", 10, floor - 4)

    # B: the jump ruler, blocks from one to eight cells high, three apart.
    for i, h in enumerate(range(1, 9)):
        mat(26 + i * 5, floor - h, 2, h)

    # C: a shaft between facing walls, for wall slides and wall jumps.
    mat(68, 8, 2, floor - 8)
    mat(76, 8, 2, floor - 8)
    mat(70, floor - 1, 6, 1, 0)
    mat(68, floor - 2, 2, 2, 0)

    # D: hooks from three to twelve cells out over a shallow trough, and boards to jump through.
    mat(84, floor, 40, 4, 0)
    for i, x in enumerate((87, 93, 100, 108, 117)):
        put("Anchor", x, floor - 7 - (i % 2) * 3)
    for x, y in ((86, floor - 3), (96, floor - 6), (106, floor - 3), (114, floor - 7)):
        mat(x, y, 5, 1, "timber")

    # E: one worker of each kind, far enough apart to meet one at a time.
    for i, kind in enumerate(("Ringer", "Caster", "Bearer", "Rigger", "Stoker", "Moulder")):
        put("Enemy", 130 + i * 6, floor - 1, kind=kind)
    put("Bell", 164, floor - 4)


def benchmark(project):
    """One long stretch, about the size of the biggest floor, as busy as the floors get: workers
    in every stretch, bells, hooks, columns, machines and animals. She runs it left to right."""
    cols, rows, floor = 320, 52, 44
    level = ldtk.new_level(project, "Workshop_Benchmark", cols, rows, 0, 0)

    def mat(x, y, w, h, value="stone"):
        ldtk.paint(project, level, "Materials", x, y, w, h, value)

    def put(name, x, y, **fields):
        ldtk.place(project, level, name, x, y, **fields)

    mat(0, 0, cols, rows)
    mat(2, 4, cols - 4, floor - 4, 0)
    put("PlayerStart", 4, floor - 1)

    # Galleries and vaults overhead, so the art has walls and ledges everywhere she looks.
    for x in range(10, cols - 10, 24):
        mat(x, 14 + (x // 24) % 3 * 3, 14, 2, ("brick", "bronze", "stone")[(x // 24) % 3])
        mat(x + 4, 26, 6, 1, "timber")
        put("Column", x + 2, 30)
        put("Column", x + 11, 30)
    for x in range(20, cols - 20, 30):
        put("Bell", x, floor - 5)
        put("Anchor", x + 8, floor - 12)
    for x in range(40, cols - 40, 60):
        put("Lathe", x, floor - 1)
        put("Cart", x + 26, floor - 1)

    # Low steps she runs and hops over; never higher than two cells, so the run can't stall.
    for x in range(30, cols - 30, 18):
        mat(x, floor - 1, 3, 1, "bronze")

    # Workers in groups along the way.
    kinds = ("Ringer", "Caster", "Bearer", "Stoker", "Moulder", "Ringer", "Caster")
    for i, x in enumerate(range(36, cols - 20, 34)):
        put("Enemy", x, floor - 1, kind=kinds[i % len(kinds)])
        put("Enemy", x + 5, floor - 1, kind=kinds[(i + 2) % len(kinds)])

    animals = ("Pigeons", "Moths", "Rats", "Bats", "Perch", "Mouse")
    for i, x in enumerate(range(14, cols - 10, 22)):
        kind = animals[i % len(animals)]
        rodent = kind in ("Rats", "Mouse")
        put("Animal", x, floor - 1 if rodent or i % 2 == 0 else 16, kind=kind)
        # Rats and mice run between holes, so give each a hole on either side.
        if rodent:
            put("Animal", x - 6, floor - 1, kind="Hole")
            put("Animal", x + 6, floor - 1, kind="Hole")


def main():
    project = ldtk.load(FOUNDRY)
    project["levels"] = []
    playground(project)
    benchmark(project)
    ldtk.save(project, PATH)


main()
