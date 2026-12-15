# UI

Accepted 2026-12-15; first pass built (steps/06-ui.md). Everything the player sees that isn't the world.

## Rules

- The menus are the world. No floating panels, no egui in anything a player sees. egui stays for developer tools only (debug overlay, level tools), behind a dev flag.
- Drawn by code like the world: a pixel font of our own and bronze plates, drawn in the engine.
- Sound is part of the UI. Every menu item is a bell. Moving through a menu plays a scale, choosing rings the note, going back rings it lower.
- Gamepad first, mouse and keyboard fully supported. Prompts show the glyphs of the last device used. Readable on a Steam Deck screen (1280×800, 16:10).
- In play, almost nothing on screen.

## Screens

| Screen | What it is |
| ------ | ---------- |
| Title | The top of the bell tower at dawn, live. The name is cast into the biggest bell. Start: the camera drops down to the tuner and play begins, with no cut. |
| Play | No health bar (one hit kills), no beat bar, no counters. A small ring on the anchor you would grapple to. A visual beat cue only if turned on in settings. |
| Floor title | Entering a floor, its name appears stamped in bronze for a few seconds, then fades. |
| Move unlock | The move's name stamped once, plus the button glyph. No tutorial popups after that. |
| Death | No screen. The tuner's rod cracks a note, a short white flash, back at the last bell. |
| Pause | Bronze plates swing down on chains over a dimmed world: Resume, Settings, Floors, Quit. |
| Settings | Video (scale, fullscreen, vsync), Audio (master, music, effects), Controls (remap keys and pad), Accessibility. |
| Floors | After a floor is finished, it can be replayed from the title. |
| End | The great bell rings out; the title scene, at night, is the credits' backdrop. |

## Accessibility

The rhythm is a sound. Players who can't hear it well still need to read it:

- Visual beat cue: the tell flash also pulses on every beat, on or off.
- Screen shake and flash strength sliders.
- A wider parry window option, off by default.
- Remappable controls, hold or toggle where it matters.
