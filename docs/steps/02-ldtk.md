# Step 2: LDtk levels in the game

Done 2026-12-15. Goal: the game loads and plays a level built in LDtk (ADR D-011).

## What changed

| Where | Change |
| ----- | ------ |
| tools/ldtk/ldtk.py (new) | Claude's hands for LDtk: build a project with the game's layers, entities and enums; paint materials; place entities; check a file against LDtk's official JSON schema; draw a layout preview PNG. Standard library, Pillow for previews |
| tools/ldtk/floor1_blockout.py (new) | Created the first blockout of floor 1. One-time: the .ldtk file is now the source |
| game/assets/levels/foundry.ldtk (new) | The LDtk project. One level so far, Floor1_BellTower, 64 × 112 cells |
| game/src/ldtk.rs (new) | Reads the Materials IntGrid and Entities layer of one level with serde |
| game/src/level.rs | `Level::load_source` picks LDtk floor 1 by default; `reload_from_ldtk` builds collision and spawns from it. The ASCII loader stays for old levels and the in-game editor |
| game/Cargo.toml | serde and serde_json |

To play another level or file: `JOURNEY_LEVEL=path.ldtk JOURNEY_LEVEL_ID=Floor1_BellTower` or `JOURNEY_LEVEL=path.txt` for ASCII.

## The LDtk project

| Layer | Contents |
| ----- | -------- |
| Materials (IntGrid) | 1 stone, 2 brick, 3 bronze, 4 timber, 5 molten |
| Entities | PlayerStart, Enemy (field kind: Ringer, Caster, Bearer, Rigger, Warden), Anchor, Bell, Exit |

Rules in the game:
- Stone and brick are solid and can be wall-grabbed. Bronze is solid but too smooth to grab. Timber is a one-way platform. Molten does nothing yet.
- Until the cast is rebuilt (step 5), Ringer plays as the old Ronin, Caster as the old Sniper, the rest as the old Grunt.
- Bells are read but not used yet (checkpoints come with step 7).

The file passes LDtk's 1.5.3 JSON schema. LDtk itself is not installed on marchy, so opening it in the editor is untested.

## Change from D-011

D-011 planned a build step that turns the .ldtk file into the game's own format. The game reads the LDtk JSON directly instead (83 KB for one floor). A build step is added only if load time or wasm size need it.

## Playing it from code

New for checking the game without a person at the keyboard (native, development only):

- `InputState::set_virtual_action` (engine): hold actions from code; merged like a gamepad.
- `Context::request_capture` (engine): saves the next presented frame as PNG, UI included.
- game/src/autoplay.rs: `JOURNEY_SCRIPT=file` runs a script of `<tick> hold|release|tap <Action>`, `<tick> capture <name>`, `<tick> quit`, skipping the menus. Frames go to `JOURNEY_CAPTURE_DIR`.

Ticks are game ticks, so a script plays the same way every run.

## What playing floor 1 showed

Played from scripts, frames read as contact sheets.

- Loft, beams, the landing, the fall route through the bronze floor and down the shaft all work.
- The first Ringer never fought: it doesn't approach, so attacks hit air. Step 5.
- The grapple pulls to the first bell and slingshots, but the slingshot throws back up and right, the way you came, and the next grapple picks the same bell again (nearest anchor). Chaining anchors, the core of "the enemy is the path", does not work in today's controller. Step 5 needs: skip the anchor just used, and slingshot along the direction of travel or input.
- The camera shows the void outside the tower walls; it should stop at the level's edges. Step 7.
- Long falls (the drop to the bronze floor is about 25 cells) show nothing for over a second. Level design, step 7.
- The world is still drawn as the old boxes with lines. Step 3.

## Left for later

- The in-game level editor still edits ASCII and replaces the loaded level when used. It retires with step 6.
- On a window resize the level shifts its platforms but not the stored material grid; matters once step 3 draws from it.
