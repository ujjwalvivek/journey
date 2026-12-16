# Decisions

Each decision gets a number, a status and the reason. Proposed means open for discussion; Accepted means we build on it. When a decision changes, add a new one that replaces the old one instead of editing history.

| ID | Decision | Status | Date |
| -- | -------- | ------ | ---- |
| D-001 | game/ is a mock; the engine and audio crates stay | Accepted | 2026-12-15 |
| D-002 | Short game: about five continuous levels, no big map | Accepted | 2026-12-15 |
| D-003 | Native first for Steam, web kept for itch.io | Accepted | 2026-12-15 |
| D-004 | Same simulation on every platform: one tick rate, hitstop in ticks | Accepted, built (steps/01) | 2026-12-15 |
| D-005 | Level format: one level model, a blockout front end and a painted front end | Replaced by D-011 | 2026-12-15 |
| D-006 | No sprite sheets; the world is drawn by code (option B) | Accepted, first pass (steps/03) | 2026-12-15 |
| D-007 | Music: the game tick is the clock, audio follows it | Accepted, first pass (steps/05) | 2026-12-15 |
| D-008 | Melee attacks can be parried | Accepted | 2026-12-15 |
| D-009 | Setting: a bell foundry | Accepted | 2026-12-15 |
| D-010 | Cast: the tuner and five enemy types (CAST.md) | Accepted | 2026-12-15 |
| D-011 | Levels: floor flow and five floors (LEVELS.md), authored in LDtk; replaces D-005 | Accepted | 2026-12-15 |
| D-012 | Story (LORE.md), the name Strike Note (now Strike A Note), the founder as a sixth fight | Accepted | 2026-12-15 |
| D-013 | MVP2: no more floors or enemies; entrances, skill tree, book, splash screens, title tune | Accepted | 2026-12-16 |
| D-014 | A skill tree gated by price alone, with free undo at shrines (PROGRESSION.md) | Accepted | 2026-12-16 |
| D-015 | A small lore book, written by the Listener; changes D-012's "without text" | Accepted | 2026-12-16 |

## D-001: game/ is a mock

**Decision.** The engine, journey-sound and journey-sequencer are kept and keep their published APIs. Everything in game/ (player, enemies, level, menus, art, sounds) may be replaced.

**Why.** The engine is the proven part. The current game was a tech demo; its sprite, level and menus don't match the direction in VISION.md.

## D-002: A short game in about five continuous levels

**Decision.** Around five levels carry the whole story. Each is one long continuous place. Moves unlock between levels. No interconnected map, no hub, no backtracking.

**Why.** Scope is what kills solo metroidvanias (Animal Well: seven years, more than 500 encounters cut). A short, finished game proves more than a big unfinished one.

## D-003: Native first, web kept

**Decision.** Development and testing focus on the native build, aimed at a Steam release later. The web build must keep building and running and goes to itch.io. No feature may be native-only unless the web has a working fallback.

**Why.** Steam is where a paid release lives; the web build is the free demo and the reach.

## D-004: Same simulation on every platform

**Decision.**
1. Lock the simulation to one tick rate (60 Hz) for gameplay. The tick-rate option in the game goes away; rendering stays uncapped with interpolation.
2. Hitstop is counted in ticks, not render frames.
3. Gameplay may only read input, the tick count and a seeded random source.

**Why.** Today the tick rate can be changed in the options, and `FixedTime::accumulate` counts freeze frames per render frame, so a 5-frame hitstop lasts 83 ms at 60 Hz and 35 ms at 144 Hz. A parry game needs the same windows and the same freeze everywhere. The beat clock (D-007) also needs ticks that never stall.

**Open.** Whether native and wasm builds produce identical runs from identical input (floating point). Test before building replays on it.

## D-005: Level format (proposed)

**Problem.** The ASCII format can't hold per-tile data, layers, art or stretches, as the v0.3.2 post already said. The new game needs: long continuous levels, painted art in several depth layers, entities with properties (a guard's rhythm, a node's range), checkpoints and camera zones that don't look like rooms, and the music settings per stretch.

**Proposal.** One in-memory level model with two ways to make it:

1. **Blockout:** the ASCII text, kept for laying out and playtesting a stretch fast. It already works and the in-game editor edits it.
2. **Painted level:** one Aseprite file per level. Named layers: `far`, `mid` and `front` for art, `solid` painted in a few key colours for collision, `marks` with single pixels for spawns and entities. A small TOML file next to it holds what pixels can't: entity properties, stretches (checkpoint, camera bounds, beat and pattern), and links to the next level.

A build tool (`tools/levelc`) turns either source into one compact file that the game loads. The game never parses Aseprite or ASCII at runtime, so the wasm build stays small and both platforms load the same bytes.

**Why this over LDtk.** LDtk is a good editor with IntGrid and entity layers, but it is grid and tile based. Hand-placed pixel art would still be painted in another tool. Aseprite holds the art and the logic in one file. Rust can read it with the `asefile` crate (read-only, per layer). TOML stays diffable.

**Why the build step.** Formats can change without touching the game; collision rectangles are merged once at build time (the merge code in level.rs moves there); errors show up in the tool, not at load.

**Risk.** Painted levels are slow to change. Lock the layout in blockout before painting. If painting turns out too slow, D-006 option B (generated art) uses the same pipeline.

## D-006: How the world is drawn

No sprite sheets. Two ways to get there:

- **A. Painted.** Every level is painted by hand in Aseprite, layer by layer. Full control, the most hand-made look, the most work.
- **B. Generated, then touched.** Code draws the ground, walls and props from the collision shape with rules and seeded noise, the way the header game and Strata draw from data. A painted overlay layer adds the hand-placed detail.

Characters: drawn by code from a few pixels and shapes, animated by the simulation (the stance, the blade arc, a cloth tail whose motion shows speed). This makes the character match the world and gives animation for free when moves change.

**Decided 2026-12-15.** Option B: generated by code from the material grid, checked by screenshot (steps/03). Claude cannot hand-paint in Aseprite; a painted overlay layer stays possible later.

~~Next. Paint or generate one screen (640×360) of one stretch both ways and choose by looking.~~ Avoid a trailing scarf on the player: with the name Journey it reads as a copy of thatgamecompany's game.

## D-007: Music clock

**Built 2026-12-15 (step 5).** Ringers strike on the beat clock; parries ring synthesised bell notes (real bell partials) chosen by pattern position; a beat thump while fighting. Sounds are pre-rendered at load and triggered from the tick.

**Step 8 (2026-12-15).** The beat thump is gone. The score (game/src/score.rs) is triggered note by note from the tick, not from loops, so it can change within a 16th and can't drift; only the drone loops, and it has no beat to drift from. journey-sound has an `instruments` feature with bells, bars, drums, anvils, a bow, a drone, a resonant filter and a hall reverb, all rendered at load. Details in steps/08-score.md.

**Decision.** The game tick is the clock. The beat is a whole number of ticks; enemy patterns, parry notes and the music all count ticks. Audio is triggered from the tick, never the other way round.

**Why.** Gameplay must not depend on the audio device (D-004). At 60 Hz, a 16th note is a whole number of ticks at 75 BPM (12 ticks), 90 (10), 100 (9), 150 (6) and 180 (5), so the beat never drifts against the simulation.

**Sound quality.** journey-sound today has five waveforms, an ADSR, one-pole low and high pass and a few drum patches, and the game renders music offline into a loop. That is not enough for music that people listen to. Options: play recorded one-shot instruments through kira, scheduled from the tick (fast, sounds good now), and grow journey-sound (resonant filter, FM, delay, reverb) for the procedural parts over time. Decide after step 1 shows whether the idea works.

## D-008: Melee attacks can be parried

**Decision.** A parry in its active frames that overlaps an enemy's active swing staggers that enemy and spends the swing. Same freeze, shake and sounds as a deflected bullet.

**Why.** Before this, the parry only deflected bullets; a Ronin's sword could not be parried at all. The Ronin stretch (step 1) needs it.

**Where.** `entity::swing_meets_parry` and the melee parry block in `JourneyGame::fixed_update`; test `parry_box_catches_active_swing_only`.

## D-009: Setting: a bell foundry

**Decision.** The game takes place in a foundry that casts bells. Every metal thing in it rings when struck. The game is one descent from the bell tower to the casting floor; each level is a floor.

**Why.** It gives the three core mechanics one physical reason: hanging bells and chains are grapple points, metal on metal makes a parry ring a note, and the foundry's hammers and pours set the beat. Metal, fire, steam and sparks suit code-drawn art and the engine's bloom and atmosphere.

**Rejected.** Burnt forest, storm coast, the Strider (walking creature) and the Stepwell. The Strider and Stepwell are kept in mind as ideas for later projects.

## D-010: Cast

**Decision.** The player is the tuner. The enemies are the Ringer, Caster, Bearer, Rigger and Warden, with drop hammers and hanging bells as part of the fights. Details and rules in CAST.md.

**Why.** Each enemy gives a different anchor (forward, up, swinging), which is what levels are built from. One tell rule (one beat before the hit) keeps every enemy readable.

## D-011: Levels and LDtk

**Decision.** Floors flow as passage, fight and landing stretches, five floors as in LEVELS.md. Levels are authored in LDtk: IntGrid layers for materials, entity layers for enemies, bells and stretches, one world for the five floors. The game reads LDtk's JSON through a build step into its own level file. Claude writes and edits the .ldtk files (they are JSON) and checks them in game screenshots; Vivek can open them in LDtk to look and adjust.

**Amended 2026-12-15 (step 2).** No build step yet: the game reads the LDtk JSON directly. Added only if load time or wasm size need it.

**Why.** With code-drawn art (D-006) a level only says what is where. LDtk does that out of the box; building our own editor would be time not spent on the game. Replaces D-005, which assumed painted levels.

## D-012: Story and name

**Decision.** The story in LORE.md: a deaf founder melting every bell into one great bell so that he may hear it; the tuner goes down from the tower; spared workers fill the tower in the credits. The game is called Strike Note (Strike A Note since 2026-12-16). The tuner's face is never shown. The founder is a sixth fight after the five floors.

**Why.** Every mechanic has a reason in the story (rhythm from deafness and the hammers, stagger from a ringing parry, killing costs anchors and the ending), and it is told without text apart from one inscription.

## D-013: What MVP2 is

**Decision.** Six floors and their enemies are all there will be. MVP2 is what makes the game complete: an entrance for every boss, a full-screen game UI with a skill tree and a small lore book, small harmless animals, splash screens, and a somber title tune in time with the A's pendulum. Beating the founder by hand and checking the game in a browser come at the end of it.

**Why.** The game can be played from start to credits. Another floor would add length; these make it feel finished.

## D-014: The skill tree is gated by price

**Decision.** Everything costs 3 points. Each of the four moves the floors need has a point of its own lying where it is needed, and costs 1 once that is picked up. The Wardens give the rest, for three skills she does not need. Nothing is marked locked. Tuning can be undone free at any shrine. All three hook throws are there from the start.

**Why.** At first the needed move is the only thing she can afford, so players buy in the right order and feel they chose. Later they can choose badly, and free undo makes that a puzzle and not a ruined save. No floor has to be rebuilt.

**Rejected.** Locked branches (they feel like a gate), no undo (one bad purchase could end a descent), and starting with one hook throw (floor 1's crossing needs three).

## D-015: A small lore book

**Decision.** About 28 short pages on the places, workers, bosses, animals and things, opened by meeting them, written by the Listener. No tips, no counts, no hint that sparing matters. This changes D-012, which told the story without text apart from one inscription. The story is still told by what is seen; the book is for who wants more.

**Why.** Vivek wants bits that intrigue. Given to the Listener, the text belongs to somebody in the story and adds to the twist instead of explaining it.
