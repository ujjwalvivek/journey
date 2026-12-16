#!/usr/bin/env python3
"""Puts the small animals on the floors (docs/LEVELS.md): run it again after moving one.

Every Animal already in the file is taken out first. Cells are (x, y) of the open cell a
thing stands in; Bats are given the cell of stone they hang from.
"""

import os

import ldtk

FOUNDRY = os.path.join(os.path.dirname(__file__), "..", "..", "game/assets/levels/foundry.ldtk")

PLACES = {
    "Floor1_BellTower": [
        ("Pigeons", 30, 13),
        ("Perch", 45, 21),
        ("Perch", 59, 9),
        ("Perch", 59, 18),
        ("Pigeons", 5, 39),
        ("Perch", 4, 50),
        ("Perch", 59, 46),
        ("Perch", 57, 65),
        ("Pigeons", 4, 75),
        ("Perch", 11, 70),
        ("Perch", 11, 85),
    ],
    "Floor2_TuningHall": [
        ("Moths", 63, 23),
        ("Mouse", 41, 29),
        ("Hole", 38, 29),
        ("Moths", 12, 79),
        ("Mouse", 60, 65),
        ("Hole", 57, 65),
    ],
    "Floor3_ChainShafts": [
        ("Bats", 93, 9),
        ("Bats", 57, 14),
        ("Bats", 20, 51),
        ("Bats", 104, 53),
    ],
    "Floor4_Furnaces": [("Cat", 112, 23)],
    "Floor5_CastingFloor": [
        ("Rats", 102, 29),
        ("Hole", 98, 29),
        ("Hole", 119, 29),
        ("Rats", 7, 55),
        ("Hole", 4, 55),
        ("Hole", 11, 55),
        ("Rats", 114, 89),
        ("Hole", 111, 89),
        ("Hole", 120, 89),
        ("Rats", 65, 125),
        ("Hole", 71, 125),
        ("Hole", 80, 125),
    ],
    "Floor6_Pit": [("Moth", 119, 53)],
}


def main():
    project = ldtk.load(FOUNDRY)
    ldtk.add_animal_defs(project)
    for name, animals in PLACES.items():
        level = ldtk.level(project, name)
        for layer in level["layerInstances"]:
            layer["entityInstances"] = [
                e for e in layer["entityInstances"] if e["__identifier"] != "Animal"
            ]
        for kind, x, y in animals:
            ldtk.place(project, level, "Animal", x, y, kind=kind)
    ldtk.save(project, FOUNDRY)


if __name__ == "__main__":
    main()
