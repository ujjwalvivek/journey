# Step 21: the title's tune and the splash screens

As set out in [UI](../UI.md).

## How it works

- **One clock.** overture.rs counts ticks, 60 to a swing. The notes and the clapper's angle are both read off it, so they cannot drift apart. The clapper is at the end of its swing on every second, where the notes are, and goes far enough to touch the bell only on every eighth.
- **The tune.** The tower's two phrases fall on whole seconds at this speed, so no note had to be moved. Low strings hold each note into the next, with one low rod to a swing under them. It is 64 swings long, then 8 of rest. It plays on through the settings and floors pages opened from the title, stops on BEGIN, and starts again from the blow on coming back. The title has the tower's drone whichever floor is waiting.
- **Two others were tried and turned down by Vivek:** one low note to a swing and nothing else, and far bells over the same low notes.
- **The splash screens.** The clock starts with them, six swings before the first blow, so the bell is struck as the title appears. Each comes up on one low note. A first version had the maker's name and the engine's as two screens; Vivek wanted lines from the story instead, and no name. His first wording had the bells gone deaf; in LORE.md it is the people who are.
- **Loading.** The game's sounds are worked out on all cores at once: about 0.7 s where it was 2.2 s, so the window comes up sooner. The web build still does them one after another.

## Where

overture.rs: clock, tune, clapper. art/splash.rs: the two screens. art/logo.rs: `Cast`, any word in the title's metal. score.rs: `together`, and the voices Knell, Rod and Held. The old egui splash from the tech demo is gone. `JOURNEY_SPLASH=1` shows the splash in scripted play.

## Open

- Skipping has not been tried on a pad.
- Not run in a browser, where nothing sounds before the first click or key.
