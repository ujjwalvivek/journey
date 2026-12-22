# Strike A Note

The game built on the Journey engine. The engine, journey-sound and journey-sequencer stay; everything in game/ is a mock being replaced.

These docs stay local, as uncommitted changes, until the game proves them.

| Doc | What |
| --- | ---- |
| [ADR.md](ADR.md) | Every decision, numbered, with the reason |
| [CAST.md](CAST.md) | The tuner and the enemies |
| [LEVELS.md](LEVELS.md) | How a floor flows, the five floors and the founder |
| [UI.md](UI.md) | Menus, HUD, accessibility |
| [LORE.md](LORE.md) | The story and how it is told |
| [steps/](steps/) | One page per build step |

## The game in one paragraph

A bell tuner, a woman, goes down through a foundry that is melting every bell it ever made into one great bell. The workers have gone deaf and fight to the beat of the drop hammers. You answer their strikes with parries that ring on the beat, and a staggered worker becomes the next thing you pull yourself to. Five continuous floors and a final fight with the founder. One hit kills, retry is instant, and the game plays the same on every platform.

## Pillars

1. **The enemy is the path.** Parry, stagger, grapple to the enemy, slingshot on. Light enemies carry you forward, heavy ones launch you up, Riggers swing you across.
2. **The fight is the music.** Everything is bronze, so parries ring notes on the floor's beat. A clean fight plays a phrase.
3. **Same game everywhere.** One fixed tick rate; the same windows, freezes and beat on native and web.

## Look and feel

- No sprite sheets. World, characters and UI are drawn by code from materials, rules and seeds, checked by screenshot.
- Dark bronze and black, molten orange light, steam and sparks. The tuner is the one cool colour, pale steel blue.
- Continuous floors with no rooms. Passage, fight, landing; the camera adapts; floors join by a fall.
- Menus are the world; almost nothing on screen in play.
- Native first for Steam, web kept for itch.io.

## Build order

| Step | What | Done when |
| ---- | ---- | --------- |
| 1 | Foundations: 60 Hz locked, hitstop in ticks, the beat clock. Done: [steps/01](steps/01-foundations.md) | A test shows the same tick count and beat on 60 and 144 Hz |
| 2 | LDtk to game: floor 1 blockout read from an .ldtk file. Done: [steps/02](steps/02-ldtk.md) | The game loads and plays an LDtk level |
| 3 | Drawn world: bronze, timber, stone, chain and bell materials, lights, steam. First pass: [steps/03](steps/03-world.md) | One screenshot of floor 1 you accept |
| 4 | The tuner drawn by code, with the coat. Second pass: [steps/04](steps/04-tuner.md) | The old sprite is gone and moves read clearly |
| 5 | The Ringer done right, parry notes on the beat. First pass: [steps/05](steps/05-ringer.md) | You play a fight and it feels like a fight |
| 6 | Game UI: pixel font, title in the tower, pause plates. First pass: [steps/06](steps/06-ui.md) | No egui in anything a player sees |
| 7 | Floor 1 opening, start to first Warden. In progress: [steps/07](steps/07-floor1.md) | A slice you would show someone |

## After step 7 (proposal, 2026-12-15, not agreed yet)

Floor 1 proves the fight and the look. The rest of the game is three kinds of work: the systems every floor needs, then the floors one at a time, then shipping. Systems come first so floors 2 to 5 are built once, not rebuilt.

### Systems every floor needs

| Step | What | Done when |
| ---- | ---- | --------- |
| 8 | The score. First pass done: [steps/08](steps/08-score.md). Each floor's music is built on the beat clock from cadence (patterns) and resonance (synthesis): hammers, bells and a drone in the floor's key, in layers that come in as a fight starts and thin out as workers fall. Parry notes land in the same key and on the grid. The synth gets what the score needs (bell partials it already has; a better drum, a bowed drone, reverb). | You play floor 1 with sound on and the fight sounds like a piece of music, not a click track |
| 9 | Floor to floor. First pass done: [steps/09](steps/09-floors.md). The way down leads into the next floor without a cut; checkpoints and floors reached are saved; CONTINUE on the title. Floors live in one LDtk world. | Finish floor 1, land in floor 2's blockout, quit, continue where you were |
| 10 | Kept and killed. First pass done: [steps/10](steps/10-kept-and-killed.md). The game counts the workers spared and killed per floor (nothing on screen); the score and the ending read it. | A test run that spares everyone and one that kills everyone end differently |

### The floors, one per step

Each floor adds one enemy, one move with its gear, and one material set for the painter. LEVELS.md and CAST.md hold what each one is.

| Step | Floor | New |
| ---- | ----- | --- |
| 11 | 2. Tuning hall. First pass done: [steps/11](steps/11-tuning-hall.md) | Caster (molten drops to deflect), Bearer (three parries in a phrase), Dash and the greaves; lathes, rails, galleries |
| 12 | 3. Chain shafts. First pass done: [steps/12](steps/12-chain-shafts.md) | Rigger (a moving anchor), drop hammers on the beat, the swing (hold the grapple) and the longer cape; chains, shafts |
| 13 | 4. Furnaces. First pass done: [steps/13](steps/13-furnaces.md) | Ladles that fill the pits, steam vents, the down strike and the pauldron, the Stoker (fire no parry answers), a Warden standing in the melt |
| 14 | 5. Casting floor. First pass done: [steps/14](steps/14-casting-floor.md) | The great bell as the level, the Moulder (feints), the Listener (a Warden who has to be attacked) |
| 15 | 6. The pit. First pass done: [steps/15](steps/15-founder.md) | The founder, three parts (LEVELS.md) |
| 16 | The ending. Done with step 15: [steps/15](steps/15-founder.md) | The great bell falls and cracks; the tower at night with the workers who were spared |

### MVP2: the whole package (agreed 2026-12-16, closed 2026-12-22 with v1.6.0)

No more floors and no more enemies. The game can be played from start to credits; this phase makes it complete. Vivek started it on 2026-12-16.

| Step | What | Done when |
| ---- | ---- | --------- |
| 17 | An entrance scene for every boss, all six ([LEVELS](LEVELS.md)). First pass done: [steps/17](steps/17-entrances.md) | Each plays once, can be skipped, and gives nothing away |
| 18 | The full-screen game UI ([UI](UI.md)) and the skill tree in it ([PROGRESSION](PROGRESSION.md)). The screen is built ([steps/18](steps/18-pages.md)) and the four needed moves are tuned on it ([steps/19](steps/19-tuning.md)), with three more she does not need ([steps/20](steps/20-skills.md)) | A new descent buys its moves in the order the floors need, and a wrong choice can always be mended |
| 19 | The title's tune on the A's pendulum, and the two splash screens ([UI](UI.md)). Done: [steps/21](steps/21-title-tune.md) | From launch to title it looks and sounds like one thing |
| 20 | The small animals ([LEVELS](LEVELS.md)), done: [steps/22](steps/22-animals.md), then the Listener's book ([LORE](LORE.md), [UI](UI.md)), done: [steps/24](steps/24-book.md). Order set by Vivek on 2026-12-16 | Every page opens in one full descent |
| 22 | A teaser, 75 seconds ([steps/23](steps/23-teaser.md)): the bots play, winning and dying, in the game's own look and score, with a few lines of text and no voice. It never shows the founder's fight or face, the bell falling, the ending, or that anyone can be spared | Vivek would post it |

Also in it: the workshop, where a bot plays a stretch of each floor as the benchmark and the drawing floor is there to tune her moves on ([technical documentation](src/TECHNICAL_DOCUMENTATION.md#workshop)).

### MVP3: shipping (everything left when MVP2 closed)

| Step | What |
| ---- | ---- |
| 23 | Steam Deck pass: 1280x800, gamepad feel, frame time, suspend and resume |
| 24 | Steam build (store page, depots, Steam Input; achievements only if they come free) and the itch.io web build |
| 25 | Strangers play it; fix what they trip on |
| 21 | Put off from step 15 and out of MVP2: the founder beaten by hand. He is not made easier for it. And every floor played through in a browser |

Not checked when MVP2 closed: the Windows and Mac downloads of v1.6.0 were built but never opened by anyone, and the Mac app is not signed by Apple.

### Risks

- The score is the pillar least proven: today it is a thump on the beat. If it does not work, the game is a good parry platformer without its idea. That is why it comes before more floors.
- Every floor needs new painting rules (materials, props, light). That is most of each floor's work, and the place scope will grow.
- Floors 2 to 5 should wait until floor 1 has been played by hand and tuned; whatever is wrong in floor 1 would be copied four times.

