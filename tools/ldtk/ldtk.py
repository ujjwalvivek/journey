"""
Read, build and edit LDtk 1.5.3 projects without the LDtk app (ADR D-011).

Claude uses this to write levels; the files stay normal LDtk projects that
open in LDtk. Standard library only, except preview(), which needs Pillow.

    import ldtk
    project = ldtk.load("game/assets/levels/foundry.ldtk")
    level = ldtk.level(project, "Floor1_BellTower")
    ldtk.paint(project, level, "Materials", x=10, y=40, w=20, h=2, value="stone")
    ldtk.place(project, level, "Enemy", cx=18, cy=39, kind="Ringer")
    ldtk.save(project, "game/assets/levels/foundry.ldtk")

Coordinates are grid cells (16 px) from the level's top-left corner.
"""

import json
import random
import uuid

JSON_VERSION = "1.5.3"
GRID = 16


def _iid():
    return str(uuid.uuid4())


def _next_uid(project):
    uid = project["nextUid"]
    project["nextUid"] += 1
    return uid


# ---------------------------------------------------------------------------
# Definitions
# ---------------------------------------------------------------------------


def _layer_def(project, identifier, kind, ui_color, int_values=None):
    return {
        "__type": kind,
        "identifier": identifier,
        "type": kind,
        "uid": _next_uid(project),
        "doc": None,
        "uiColor": ui_color,
        "gridSize": GRID,
        "guideGridWid": 0,
        "guideGridHei": 0,
        "displayOpacity": 1,
        "inactiveOpacity": 0.6,
        "hideInList": False,
        "hideFieldsWhenInactive": True,
        "canSelectWhenInactive": True,
        "renderInWorldView": True,
        "pxOffsetX": 0,
        "pxOffsetY": 0,
        "parallaxFactorX": 0,
        "parallaxFactorY": 0,
        "parallaxScaling": True,
        "requiredTags": [],
        "excludedTags": [],
        "autoTilesKilledByOtherLayerUid": None,
        "uiFilterTags": [],
        "useAsyncRender": False,
        "intGridValues": [
            {
                "value": value,
                "identifier": name,
                "color": color,
                "tile": None,
                "groupUid": 0,
            }
            for value, name, color in (int_values or [])
        ],
        "intGridValuesGroups": [],
        "autoRuleGroups": [],
        "autoSourceLayerDefUid": None,
        "tilesetDefUid": None,
        "tilePivotX": 0,
        "tilePivotY": 0,
        "biomeFieldUid": None,
    }


def _enum_def(project, identifier, values):
    return {
        "identifier": identifier,
        "uid": _next_uid(project),
        "values": [{"id": v, "tileRect": None, "color": c} for v, c in values],
        "iconTilesetUid": None,
        "externalRelPath": None,
        "externalFileChecksum": None,
        "tags": [],
    }


def _enum_field_def(project, identifier, enum, default):
    return {
        "identifier": identifier,
        "doc": None,
        "__type": f"LocalEnum.{enum['identifier']}",
        "uid": _next_uid(project),
        "type": f"F_Enum({enum['uid']})",
        "isArray": False,
        "canBeNull": False,
        "arrayMinLength": None,
        "arrayMaxLength": None,
        "editorDisplayMode": "ValueOnly",
        "editorDisplayScale": 1,
        "editorDisplayPos": "Above",
        "editorLinkStyle": "StraightArrow",
        "editorDisplayColor": None,
        "editorAlwaysShow": False,
        "editorShowInWorld": True,
        "editorCutLongValues": True,
        "editorTextSuffix": None,
        "editorTextPrefix": None,
        "useForSmartColor": True,
        "exportToToc": False,
        "searchable": True,
        "min": None,
        "max": None,
        "regex": None,
        "acceptFileTypes": None,
        "defaultOverride": {"id": "V_String", "params": [default]},
        "textLanguageMode": None,
        "symmetricalRef": False,
        "autoChainRef": False,
        "allowOutOfLevelRef": True,
        "allowedRefs": "OnlySame",
        "allowedRefsEntityUid": None,
        "allowedRefTags": [],
        "tilesetUid": None,
    }


def _entity_def(project, identifier, color, w, h, pivot, max_count=0, fields=None):
    return {
        "identifier": identifier,
        "uid": _next_uid(project),
        "tags": [],
        "exportToToc": False,
        "allowOutOfBounds": False,
        "doc": None,
        "width": w,
        "height": h,
        "resizableX": False,
        "resizableY": False,
        "minWidth": None,
        "maxWidth": None,
        "minHeight": None,
        "maxHeight": None,
        "keepAspectRatio": False,
        "tileOpacity": 1,
        "fillOpacity": 0.4,
        "lineOpacity": 1,
        "hollow": False,
        "color": color,
        "renderMode": "Rectangle",
        "showName": True,
        "tilesetId": None,
        "tileRenderMode": "FitInside",
        "tileRect": None,
        "uiTileRect": None,
        "nineSliceBorders": [],
        "maxCount": max_count,
        "limitScope": "PerLevel",
        "limitBehavior": "MoveLastOne",
        "pivotX": pivot[0],
        "pivotY": pivot[1],
        "fieldDefs": fields or [],
    }


# The game's vocabulary. Values are what the game reads; order is LDtk's palette.
MATERIALS = [
    # value, name, colour, what it is
    (1, "stone", "#6B6660"),   # solid, grabbable
    (2, "brick", "#7A3B2E"),   # solid, grabbable
    (3, "bronze", "#B0793A"),  # solid, too smooth to grab
    (4, "timber", "#8A6A3F"),  # one-way platform
    (5, "molten", "#FF6A1A"),  # hazard (not active yet)
]
ENEMY_KINDS = [
    ("Ringer", 0xC8A050),
    ("Caster", 0xE06030),
    ("Bearer", 0x907050),
    ("Rigger", 0x70A0A0),
    ("Stoker", 0xFF9040),
    ("Moulder", 0xC0B090),
    ("Warden", 0xF0E0A0),
]


def new_project():
    """An empty project with the game's layers, entities and enums."""
    project = {
        "__header__": {
            "fileType": "LDtk Project JSON",
            "app": "LDtk",
            "doc": "https://ldtk.io/json",
            "schema": "https://ldtk.io/files/JSON_SCHEMA.json",
            "appAuthor": "Sebastien 'deepnight' Benard",
            "appVersion": JSON_VERSION,
            "url": "https://ldtk.io",
        },
        "iid": _iid(),
        "jsonVersion": JSON_VERSION,
        "appBuildId": 473702,
        "nextUid": 1,
        "identifierStyle": "Capitalize",
        "toc": [],
        "worldLayout": "Free",
        "worldGridWidth": 256,
        "worldGridHeight": 256,
        "defaultLevelWidth": 640,
        "defaultLevelHeight": 368,
        "defaultPivotX": 0.5,
        "defaultPivotY": 1,
        "defaultGridSize": GRID,
        "defaultEntityWidth": 16,
        "defaultEntityHeight": 16,
        "bgColor": "#1A1512",
        "defaultLevelBgColor": "#241C17",
        "minifyJson": False,
        "externalLevels": False,
        "exportTiled": False,
        "simplifiedExport": False,
        "imageExportMode": "None",
        "exportLevelBg": True,
        "pngFilePattern": None,
        "backupOnSave": False,
        "backupLimit": 10,
        "backupRelPath": None,
        "levelNamePattern": "Level_%idx",
        "tutorialDesc": None,
        "customCommands": [],
        "flags": ["UseMultilinesType"],
        "defs": {
            "layers": [],
            "entities": [],
            "tilesets": [],
            "enums": [],
            "externalEnums": [],
            "levelFields": [],
        },
        "levels": [],
        "worlds": [],
        "dummyWorldIid": _iid(),
    }
    defs = project["defs"]
    kind_enum = _enum_def(project, "EnemyKind", ENEMY_KINDS)
    defs["enums"].append(kind_enum)
    # Layer order: first is drawn on top in LDtk.
    defs["layers"].append(_layer_def(project, "Entities", "Entities", "#F0E0A0"))
    defs["layers"].append(_layer_def(project, "Materials", "IntGrid", "#B0793A", MATERIALS))
    defs["entities"] += [
        _entity_def(project, "PlayerStart", "#8FB8DE", 16, 24, (0.5, 1), max_count=1),
        _entity_def(
            project,
            "Enemy",
            "#C8A050",
            16,
            32,
            (0.5, 1),
            fields=[_enum_field_def(project, "kind", kind_enum, "Ringer")],
        ),
        _entity_def(project, "Anchor", "#D0D0D0", 16, 16, (0.5, 0.5)),
        _entity_def(project, "Bell", "#E8C060", 16, 16, (0.5, 0.5)),
        _entity_def(project, "Exit", "#60E080", 16, 32, (0.5, 1), max_count=1),
    ]
    add_unlock_defs(project)
    return project


MOVES = [("Hook", 0x9ECCFF), ("Dash", 0x9ECCFF), ("DownStrike", 0x9ECCFF), ("Swing", 0x9ECCFF)]


def add_unlock_defs(project):
    """Add the Move enum and the Unlock entity (a move gained on the way down).

    Safe to run on an existing project: does nothing if they are already there.
    """
    defs = project["defs"]
    if any(e["identifier"] == "Unlock" for e in defs["entities"]):
        return
    move_enum = _enum_def(project, "Move", MOVES)
    defs["enums"].append(move_enum)
    defs["entities"].append(
        _entity_def(
            project,
            "Unlock",
            "#9ECCFF",
            16,
            16,
            (0.5, 1),
            fields=[_enum_field_def(project, "move", move_enum, "Hook")],
        )
    )


ANIMALS = [
    ("Pigeons", 0xA09898),
    ("Perch", 0x705840),
    ("Mouse", 0x987858),
    ("Rats", 0x685850),
    ("Hole", 0x302828),
    ("Moths", 0xE0B070),
    ("Moth", 0xE0B070),
    ("Bats", 0x584848),
    ("Cat", 0xB07848),
]


def add_animal_defs(project):
    """Add the AnimalKind enum and the Animal entity (game/src/animals.rs).

    Placed by the feet; Bats by the stone they hang from. Perch is another place the
    floor's pigeons can land: in the air it gets a beam out of the nearest wall. Hole is
    where a mouse or rats hide, on the same floor within 22 cells. Moths bring a lamp.
    """
    defs = project["defs"]
    if any(e["identifier"] == "Animal" for e in defs["entities"]):
        return
    kinds = _enum_def(project, "AnimalKind", ANIMALS)
    defs["enums"].append(kinds)
    field = _enum_field_def(project, "kind", kinds, "Pigeons")
    defs["entities"].append(
        _entity_def(project, "Animal", "#A09080", 16, 16, (0.5, 1), fields=[field])
    )


def add_decor_defs(project):
    """Add decor entities, painted with the level and never solid.

    GreatBell: a great bell hanging on chains from the ceiling above; placed by its crown.
    SwingBell: the bell over the founder's pit, on a rod from the ceiling above; placed by its crown, which she stands on.
    Column: a column standing back from the play plane, from the stone above it down to the floor.
    DropHammer: a drop hammer over the floor it stands on; turn is the third of the bar it falls on.
    Counterweight: two bells ten cells apart on one chain over wheels in the stone above; placed between them, at the height they hang when level.
    Pour: the pit a ladle fills with metal, from the high mark down to its floor; give it a size. One pit each, with its own Ladle. turn is the third of the round it starts on.
    Ladle: hangs over a Pour; placed by the lip the metal leaves by.
    Vent: a steam vent in the floor it stands on.
    Offering: the tower's dented bell, let down into standing metal as she comes near; placed on the metal's surface.
    Lathe: a bell mouth up on a tuning lathe, stopped; stands on the floor.
    Cart: a bell lashed to a cart, and the rails it stands on as far as the floor goes.
    Safe to run on an existing project.
    """
    defs = project["defs"]
    names = {e["identifier"] for e in defs["entities"]}
    if "GreatBell" not in names:
        defs["entities"].append(
            _entity_def(project, "GreatBell", "#C08040", 64, 64, (0.5, 0))
        )
    if "Column" not in names:
        defs["entities"].append(
            _entity_def(project, "Column", "#807870", 16, 16, (0.5, 0))
        )
    if "DropHammer" not in names:
        turns = _enum_def(
            project, "Turn", [("First", 0xC0C0C8), ("Second", 0x9090A0), ("Third", 0x606070)]
        )
        defs["enums"].append(turns)
        for name, color, w, h, pivot in (
            ("DropHammer", "#A0A0B0", 48, 48, (0.5, 1)),
        ):
            field = _enum_field_def(project, "turn", turns, "First")
            defs["entities"].append(
                _entity_def(project, name, color, w, h, pivot, fields=[field])
            )
    if "Counterweight" not in names:
        defs["entities"].append(
            _entity_def(project, "Counterweight", "#E0B060", 176, 32, (0.5, 0.5))
        )
    turn_enum = next(e for e in defs["enums"] if e["identifier"] == "Turn")
    for entity in defs["entities"]:
        if entity["identifier"] == "Pour" and not entity["fieldDefs"]:
            entity["fieldDefs"] = [_enum_field_def(project, "turn", turn_enum, "First")]
    for name, color, w, h, pivot in (
        ("Pour", "#FFC060", 160, 96, (0, 0)),
        ("Ladle", "#A06040", 64, 48, (0.5, 0)),
        ("Vent", "#D0D8D8", 32, 16, (0.5, 1)),
        ("Offering", "#E8C060", 32, 32, (0.5, 0)),
        ("SwingBell", "#D09040", 264, 208, (0.5, 0)),
    ):
        if name not in names:
            entity = _entity_def(project, name, color, w, h, pivot)
            if name == "Pour":
                entity["fieldDefs"] = [_enum_field_def(project, "turn", turn_enum, "First")]
            entity["resizableX"] = entity["resizableY"] = name == "Pour"
            defs["entities"].append(entity)
    for enum in defs["enums"]:
        if enum["identifier"] == "EnemyKind":
            have = {v["id"] for v in enum["values"]}
            enum["values"] += [
                {"id": v, "tileRect": None, "color": c} for v, c in ENEMY_KINDS if v not in have
            ]
        if enum["identifier"] == "Move":
            have = {v["id"] for v in enum["values"]}
            enum["values"] += [
                {"id": v, "tileRect": None, "color": c} for v, c in MOVES if v not in have
            ]
    if "Lathe" not in names:
        defs["entities"].append(
            _entity_def(project, "Lathe", "#708070", 48, 48, (0.5, 1))
        )
    if "Cart" not in names:
        defs["entities"].append(
            _entity_def(project, "Cart", "#806040", 48, 48, (0.5, 1))
        )


# ---------------------------------------------------------------------------
# Levels
# ---------------------------------------------------------------------------


def _layer_instance(layer_def, level_uid, cwid, chei):
    return {
        "__identifier": layer_def["identifier"],
        "__type": layer_def["type"],
        "__cWid": cwid,
        "__cHei": chei,
        "__gridSize": GRID,
        "__opacity": 1,
        "__pxTotalOffsetX": 0,
        "__pxTotalOffsetY": 0,
        "__tilesetDefUid": None,
        "__tilesetRelPath": None,
        "iid": _iid(),
        "levelId": level_uid,
        "layerDefUid": layer_def["uid"],
        "pxOffsetX": 0,
        "pxOffsetY": 0,
        "visible": True,
        "optionalRules": [],
        "intGridCsv": [0] * (cwid * chei) if layer_def["type"] == "IntGrid" else [],
        "autoLayerTiles": [],
        "seed": random.randint(0, 9_999_999),
        "overrideTilesetUid": None,
        "gridTiles": [],
        "entityInstances": [],
    }


def new_level(project, identifier, cwid, chei, world_x=0, world_y=0):
    uid = _next_uid(project)
    level = {
        "identifier": identifier,
        "iid": _iid(),
        "uid": uid,
        "worldX": world_x,
        "worldY": world_y,
        "worldDepth": 0,
        "pxWid": cwid * GRID,
        "pxHei": chei * GRID,
        "__bgColor": project["defaultLevelBgColor"],
        "bgColor": None,
        "useAutoIdentifier": False,
        "bgRelPath": None,
        "bgPos": None,
        "bgPivotX": 0.5,
        "bgPivotY": 0.5,
        "__smartColor": "#8C8580",
        "__bgPos": None,
        "externalRelPath": None,
        "fieldInstances": [],
        "layerInstances": [
            _layer_instance(d, uid, cwid, chei) for d in project["defs"]["layers"]
        ],
        "__neighbours": [],
    }
    project["levels"].append(level)
    return level


def level(project, identifier):
    for lv in project["levels"]:
        if lv["identifier"] == identifier:
            return lv
    raise KeyError(identifier)


def _layer(level_, identifier):
    for li in level_["layerInstances"]:
        if li["__identifier"] == identifier:
            return li
    raise KeyError(identifier)


def _material_value(name_or_value):
    if isinstance(name_or_value, int):
        return name_or_value
    for value, name, _ in MATERIALS:
        if name == name_or_value:
            return value
    raise KeyError(name_or_value)


def paint(project, level_, layer, x, y, w=1, h=1, value="stone"):
    """Fill a rectangle of cells. value is a material name or number; 0 clears."""
    li = _layer(level_, layer)
    v = 0 if value in (0, None, "air") else _material_value(value)
    cw, ch = li["__cWid"], li["__cHei"]
    for cy in range(max(0, y), min(ch, y + h)):
        for cx in range(max(0, x), min(cw, x + w)):
            li["intGridCsv"][cy * cw + cx] = v


def cell(level_, layer, x, y):
    li = _layer(level_, layer)
    return li["intGridCsv"][y * li["__cWid"] + x]


def _entity_def_by_name(project, name):
    for e in project["defs"]["entities"]:
        if e["identifier"] == name:
            return e
    raise KeyError(name)


def place(project, level_, entity, cx, cy, size=None, **fields):
    """Place an entity with its pivot on cell (cx, cy).

    Bottom-pivot entities (PlayerStart, Enemy, Exit) stand on the bottom edge of
    the cell, so put them in the empty cell just above the ground.
    size: cells wide and high, for entities that can be resized.
    """
    edef = _entity_def_by_name(project, entity)
    w, h = (size[0] * GRID, size[1] * GRID) if size else (edef["width"], edef["height"])
    li = _layer(level_, "Entities")
    px = int(cx * GRID + GRID * edef["pivotX"])
    py = int(cy * GRID + GRID * edef["pivotY"])
    field_instances = []
    for fdef in edef["fieldDefs"]:
        value = fields.get(fdef["identifier"], fdef["defaultOverride"]["params"][0])
        field_instances.append(
            {
                "__identifier": fdef["identifier"],
                "__type": fdef["__type"],
                "__value": value,
                "__tile": None,
                "defUid": fdef["uid"],
                "realEditorValues": [{"id": "V_String", "params": [value]}],
            }
        )
    li["entityInstances"].append(
        {
            "__identifier": entity,
            "__grid": [cx, cy],
            "__pivot": [edef["pivotX"], edef["pivotY"]],
            "__tags": [],
            "__tile": None,
            "__smartColor": edef["color"],
            "iid": _iid(),
            "width": w,
            "height": h,
            "defUid": edef["uid"],
            "px": [px, py],
            "fieldInstances": field_instances,
            "__worldX": level_["worldX"] + px,
            "__worldY": level_["worldY"] + py,
        }
    )


# ---------------------------------------------------------------------------
# Files
# ---------------------------------------------------------------------------


def load(path):
    with open(path) as f:
        return json.load(f)


def save(project, path):
    with open(path, "w") as f:
        json.dump(project, f, indent="\t")
        f.write("\n")


def validate(project, schema_path):
    """Check required fields and basic types against LDtk's JSON schema.

    Returns a list of problems; empty means the file matches the schema.
    """
    with open(schema_path) as f:
        schema = json.load(f)
    problems = []
    types = {
        "string": str,
        "integer": int,
        "number": (int, float),
        "boolean": bool,
        "array": list,
        "object": dict,
        "null": type(None),
    }

    def resolve(node):
        while "$ref" in node:
            ref = node["$ref"].lstrip("#/").split("/")
            node = schema
            for part in ref:
                node = node[part]
        return node

    def check(value, node, path):
        node = resolve(node)
        expected = node.get("type")
        if expected is not None:
            names = expected if isinstance(expected, list) else [expected]
            ok = any(
                isinstance(value, types[n]) and not (n in ("integer", "number") and isinstance(value, bool))
                for n in names
            )
            if not ok:
                problems.append(f"{path}: expected {names}, got {type(value).__name__}")
                return
        if isinstance(value, dict):
            for key in node.get("required", []):
                if key not in value:
                    problems.append(f"{path}: missing {key}")
            for key, sub in node.get("properties", {}).items():
                if key in value:
                    check(value[key], sub, f"{path}.{key}")
        elif isinstance(value, list) and "items" in node:
            for i, item in enumerate(value[:50]):
                check(item, node["items"], f"{path}[{i}]")

    check(project, schema["LdtkJsonRoot"], "root")
    return problems


def preview(project, level_, path, scale=4):
    """Draw a level as a PNG: materials as colours, entities as marks."""
    from PIL import Image, ImageDraw

    li = _layer(level_, "Materials")
    cw, ch = li["__cWid"], li["__cHei"]
    colours = {v: c for v, _, c in MATERIALS}
    img = Image.new("RGB", (cw * scale, ch * scale), level_["__bgColor"])
    draw = ImageDraw.Draw(img)
    for cy in range(ch):
        for cx in range(cw):
            v = li["intGridCsv"][cy * cw + cx]
            if v:
                h = 1 if v == 4 else scale
                draw.rectangle(
                    [cx * scale, cy * scale, cx * scale + scale - 1, cy * scale + h - 1],
                    fill=colours[v],
                )
    marks = {
        "PlayerStart": "#8FB8DE",
        "Enemy": "#FF3030",
        "Anchor": "#FFFFFF",
        "Bell": "#FFD040",
        "Exit": "#60E080",
    }
    for e in _layer(level_, "Entities")["entityInstances"]:
        x = e["px"][0] * scale // GRID
        y = e["px"][1] * scale // GRID
        r = scale
        draw.ellipse([x - r, y - r, x + r, y + r], fill=marks.get(e["__identifier"], "#FF00FF"))
    img.save(path)
