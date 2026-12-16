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
| Title | A scene painted only for the title, not the live level. The great bell's rim at night, close up: the furnace below lights the lip and fades up the bronze, the moon catches a thin rim on the left, the top sits in shadow. STRIKE A NOTE is cast into the waist in the game's own letters, large, cut to a ridge, lit by the furnace from below and still hot along the middle (art/logo.rs). Three of them play, in the same metal: the Ts are tuning forks, the A a bell, the O a whole note. The clapper swings to the title's tune, and every eight seconds it strikes the bell: the heat runs out through the word and the string under the name shakes. A first version with coloured, outlined letters was "cartoonish and not to the style of our setting"; a second, small and flat, "too plain and basic"; a third, in serifs, "too angular as compared to rest of the fonts"; the menu is cast round the sound bow and the bell turns to the chosen word (up/down or left/right; with the mouse, click a word to turn to it, click again to choose). Embers rise from below. The earlier look down the shaft is kept behind JOURNEY_TITLE_STYLE=well. Start: the scene fades into play. Settings, floors and the Workshop still use the plate boards over the scene. |
| Splash | Two short screens before the title (below). |
| Play | No health bar (one hit kills), no beat bar. Bottom left, an icon for each move that recharges (the dash, the grapple), shown once she has it: dark while it comes back, filling from the bottom, with a pip for each throw of the hook. Bottom right, small, the blows she has answered and her deaths on this descent; COUNTER in the settings turns it off. A small ring on the anchor you would grapple to. A visual beat cue only if turned on in settings. |
| Floor title | Entering a floor, its name appears stamped in bronze for a few seconds, then fades. |
| Skill point | A fork beside her moves with how many she has, a +1 when one comes, and SKILL POINT with the button to hold, until she has looked. |
| Move tuned | The move's name stamped once, plus the button glyph. No tutorial popups after that. |
| Death | No screen. The tuner's rod cracks a note, a short white flash, back at the last bell. |
| Pause | A small slab of the same bronze casting as the full screen comes down into view on its chains, runs a little too far and settles, over a dimmed world. On its left a bell turns slowly, on its right the plates: Resume, Settings, Return to title screen, Return to desktop. |
| Settings | The last page of the full screen (below), from the title and from the pause plates too. Built: volume, music, effects, fullscreen, screen shake, beat cue, counter. Not built: scale, vsync, remapping keys and pad. |
| Floors | A page of the full screen (below), in play and from the title once a floor is finished. The foundry from the side, six windows one above the other, each in its floor's own light; those not reached are bricked up and have no name. A light of hers marks the floor she is on. Starting one ends the descent under way, so it takes a second press. |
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

## The full-screen game UI (agreed 2026-12-16, MVP2; the screen and the settings are built, steps/18-pages.md)

- **One screen, four pages:** the tree (PROGRESSION.md), the book (below), the floors and the settings. Opened with one button in play: Tab, or the pad's View button; held down, straight on the tree. Pages turn with the shoulder buttons or Q and E. The world is hidden behind it and the fight stands still.
- **Tuning happens at a shrine,** or where a needed move's point is picked up. Anywhere else the tree can only be looked at.
- **Pause stays small.** Resume, settings and quit keep the plates on chains. The full screen is for looking things up, not for stopping.
- **Same making as the rest:** cast bronze, stamped letters, drawn in code, square corners.
- **It has to work at** 640 x 360 for the pixels, on the Steam Deck's 1280 x 800, and with the pad, the keys and the mouse alike. The menus now are lists of plates; pages, a grid and a detail panel are new parts, built once for all of it.
- **What is saved:** what is tuned, which points have been found, and which pages are open.

### The book

Built ([steps/24](steps/24-book.md)). A small lore book, 29 pages of two or three lines, each with a drawing. The Listener wrote it on the way down, years before (LORE.md). The words are in [BOOK.md](BOOK.md).

| Part | Pages |
| ---- | ----- |
| Places | The six floors |
| Workers | Ringer, Caster, Bearer, Rigger, Stoker, Moulder |
| Bosses | The five Wardens, the Listener among them, and the founder |
| Creatures | The six small animals (LEVELS.md) |
| Things | The drop hammers, the ladles, the shrines, the great bell |
| Her | The tuner |

- A page opens once she has met what is on it, a boss's once he is beaten. Pages not open yet are blank, with nothing to say what is missing.
- It never says how to beat anything, and never hints that sparing matters. It does not count the spared or the killed.
- Vivek reads every line before it goes in.

## Splash screens

Built ([steps/21](steps/21-title-tune.md)). Two before the title, three seconds each; any button skips both. THE FOUNDRY HAS GONE DEAF, then WOULD YOU DARE TO, and the title finishes the question: STRIKE A NOTE. The words are pressed into black foundry sand and the metal is poured, running from letter to letter and setting. MADE WITH JOURNEY ENGINE is a small footer on both. No name of the maker, by Vivek's choice.

## The title's tune

Built ([steps/21](steps/21-title-tune.md)). The bell tower's melody at a second to the beat, on low strings, over a quiet low note at each end of the clapper's swing, over the drone. The bell is struck every eighth swing. The same melody is heard in floor 1 and comes back in the pit, so the title is where it starts. The tune keeps the time and the clapper follows it.
