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
| Title | A scene painted only for the title, not the live level. The great bell's rim at night, close up: the furnace below lights the lip and fades up the bronze, the moon catches a thin rim on the left, the top sits in shadow. STRIKE A NOTE is cast into the waist in the game's own letters, large, cut to a ridge, lit by the furnace from below and still hot along the middle (art/logo.rs). Three of them play, in the same metal: the Ts are tuning forks, the A a bell, the O a whole note. Every seven seconds the bell is struck: its clapper swings, the heat runs out through the word and the string under the name shakes. A first version with coloured, outlined letters was "cartoonish and not to the style of our setting"; a second, small and flat, "too plain and basic"; a third, in serifs, "too angular as compared to rest of the fonts"; the menu is cast round the sound bow and the bell turns to the chosen word (up/down or left/right; with the mouse, click a word to turn to it, click again to choose). Embers rise from below. The earlier look down the shaft is kept behind JOURNEY_TITLE_STYLE=well. Start: the scene fades into play. Settings, floors and the Workshop still use the plate boards over the scene. |
| Play | No health bar (one hit kills), no beat bar. Bottom left, an icon for each move that recharges (the dash, the grapple), shown once she has it: dark while it comes back, filling from the bottom, with a pip for each throw of the hook. Bottom right, small, the blows she has answered and her deaths on this descent; COUNTER in the settings turns it off. A small ring on the anchor you would grapple to. A visual beat cue only if turned on in settings. |
| Floor title | Entering a floor, its name appears stamped in bronze for a few seconds, then fades. |
| Move unlock | The move's name stamped once, plus the button glyph. No tutorial popups after that. |
| Death | No screen. The tuner's rod cracks a note, a short white flash, back at the last bell. |
| Pause | Bronze plates swing down on chains over a dimmed world: Resume, Settings, Floors, Quit. |
| Settings | Video (scale, fullscreen, vsync), Audio (volume, music, effects; built), Controls (remap keys and pad), Accessibility. |
| Floors | After a floor is finished, it can be replayed from the title. |
| End | The great bell rings out; the bell tower at night is the credits' backdrop, with the workers she spared ringing its bells (steps/10). |

## Accessibility

The rhythm is a sound. Players who can't hear it well still need to read it:

- Visual beat cue: the tell flash also pulses on every beat, on or off.
- Screen shake and flash strength sliders.
- A wider parry window option, off by default.
- Remappable controls, hold or toggle where it matters.

## Boss bar

Only bosses get a bar; Ringers die to one strike and show none. Once a Warden starts fighting, its name and a bar of three plates sit at the bottom of the screen: one plate for each blow it can take. Spent plates go dark with a crack across them.

## Moving in menus

The stick, the d-pad and the keys all move and change values; the stick repeats while held. B, Esc or right-click goes back, so no screen has a BACK plate. A stick still held from running does nothing in a menu that opens over play until it is let go.

## Later: a full-screen game UI (asked for 2026-12-16, not built)

Vivek: the game will get a codex or bestiary, and the skill tree (PROGRESSION.md), so the UI has to grow from plates over a dimmed world into a full-screen game UI. Draft of what that means:

- **One screen, several pages.** Opened with one button in play, or at a shrine. Pages side by side, turned with the shoulder buttons or Q and E: the tree, the bestiary, the map of the descent if there is one, the settings. The world is hidden behind it and the fight stands still.
- **Pause stays small.** Resume, settings and quit keep the plates on chains. The full screen is for looking things up, not for stopping.
- **Same making as the rest:** cast bronze, stamped letters, drawn in code, square corners. The tree is a bell in section with its five rings; the bestiary could be the foundry's pattern book, each worker drawn as a working drawing.
- **It has to work at** 640 x 360 for the pixels, on the Steam Deck's 1280 x 800, and with the pad, the keys and the mouse alike. The menus now are lists of plates; pages, a grid and a detail panel are new parts to build once and use for both.
- **What is saved:** who has been met, and what is tuned.

### The bestiary

- A worker's page appears once she has met it, and fills in as she does more with it: its drawing first, then its name, then how many were spared and how many killed. Wardens get a page when they are beaten.
- It does not say how to beat anything. No weaknesses, no tips: no hand holding.

### To decide

1. LORE.md says "no opening text, no codex, no dialogue". A codex with story text breaks that. Claude's suggestion: a bestiary of drawings, names and counts, with no story told in words, so the rule stands. Or the rule is changed on purpose.
2. Counting spared and killed on the page comes close to telling the player that it matters, which the game is meant never to say (LORE.md, the ending). Show only how many were met, or both?

When: with the skill tree, after floor 5.
