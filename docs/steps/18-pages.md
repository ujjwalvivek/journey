# Step 18: the full screen

One screen for the tree, the book, the floors and the settings, as agreed in [UI](../UI.md). The screen itself, the floors and the settings are done. Buying moves ([PROGRESSION](../PROGRESSION.md)) comes next, the book's pages in step 19.

## What is there

| Page | Now | Later |
| ---- | --- | ----- |
| Tuning | A bell cut down the middle with its five rings. The four moves sit on theirs as studs; what she has is lit, the rest is cold iron. Beside it the chosen move, what it does and, once it is hers, its button | Points, prices, undo, the six optional skills |
| Book | Two bronze leaves on three rings, a grid of 28 places, all blank | The Listener's text and drawings |
| Floors | Six small windows, one for each floor, in place of the old list on plates. Choosing one starts it; with a descent under way it says that this ends it, and wants a second press | |
| Settings | Every setting the plates had, volumes as ten marks, and a line on what each does | Remapping |

- Tab or the pad's View button opens it in play, on the page it was left on, and closes it. Not while a boss comes on or the great bell falls.
- Q and E, the shoulder buttons or a click on a name turn the page. Esc, B or right-click goes back to wherever it was opened from.
- Pause keeps its plates. Its SETTINGS opens this screen on the settings. From the title there are only the floors, once one is finished, and the settings, since there is no descent to look at.
- The world is neither drawn nor moving behind it.

## Pause

It used to just appear. Now the board comes down on its chains in half a second, a little past its place and back (Vivek asked for that, for a bigger board and for a bell turning on it). It listens from the first moment, and resuming is immediate. The bell is one of the floors' own, painted by the same code, only larger; its inscription and its green go round under a light that stays where it is. The first one had arches, studs and little bells cast on it: "too ornamental" (Vivek). The board itself was first a flat dark card with a thin frame: "web like", "doesn't match" the settings (Vivek). It is now a smaller slab of the same casting as the pages, its name on the rim like an open page's, with the same rows and the prompts along its foot, on chains with real links. For that the engine has a new layer, Overlay, between the world's effects and the words. TO THE TITLE and QUIT are now RETURN TO TITLE SCREEN and RETURN TO DESKTOP.

## How it is made

- pages.rs: the pages, input and words. A page is a list of places; a direction goes to the nearest one that way, so the tree, the grid and the rows share one way of moving, and so will new studs. art/pages.rs: the face, the bell, the rings and the leaves, each painted once.
- The old plate boards for settings and floors are gone from screens.rs, and their states with them.
- The font had no plus sign, so the down strike's "S + CLICK" had a hole in it, here and on the stamp in play. It has one now.

## Checked

Scripted: all four pages, starting a floor in play, the pause board coming down, changing a volume and a switch and finding them in the save, opening from play, from pause and from the title, and back to each. Tests: every place lies in the field, none overlap, and all can be reached with the directions.

## Open

- Not tried with a real pad, or in a browser.
- The words on the tuning and settings pages are first drafts for Vivek to read.
