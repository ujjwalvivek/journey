# Step 7: floor 1, start to Warden

Started 2026-12-15. Goal: a slice you would show someone (VISION.md): floor 1 from the title to its Warden and the way down, playable start to end.

## Plan

| Part | What | Status |
| ---- | ---- | ------ |
| 7a | Checkpoints: the shrines work. Walk past one and it rings; dying brings you back to the last one rung, with the enemies reset | Done |
| 7b | The Warden (CAST.md): a bigger worker with a bell on a chain. It strikes in phrases of three on the beat; the bell rings a beat before each phrase. Parry a whole phrase and its bell cracks; two cracks and it can be executed. One hit still kills you | Done, first pass |
| 7c | Layout pass in LDtk: the empty drops cut down, the opening built as passage, fight, landing; the Warden's ground at the bottom of the tower before the way down | First pass done: the Warden's hall, a stage halfway down the long drop, dead space filled, decor |
| 7d | Play it through by script and by hand; tune what doesn't feel right | Scripted pieces done; by hand: Vivek |

Floor 1's tempo and key stay as they are (100 BPM, A minor pentatonic); the beat restarts with each run.

## Findings

### Checkpoints (7a)

- Shrines (LDtk Bell entities) ring as she walks past: a bell note, the light comes up and stays lit; unrung shrines are dim. The last one rung is where she comes back, beside it, with enemies and projectiles reset. Falling off the level counts too.
- `JOURNEY_CHECKPOINT=n` starts at shrine n as if rung (testing the later parts of a floor).

### The Warden (7b)

- Rhythm: the bell rings one beat before each phrase (the tell); three strikes on consecutive beats, the first on the first beat of a two-bar cycle. Tested (`warden_rings_then_strikes_three_beats_in_a_row`).
- Answer all three and its bell cracks: it staggers (an anchor, blue outline) and the deepest bell sounds. Two cracks and the bell breaks: it kneels until struck. Before that, strikes ring off its armour and push her back; the grapple execute only works on a broken Warden.
- A flail with longer reach than a Ringer's hammer (8 to 36 px), a quarter larger body, pauldrons, a bronze band over its wraps; its bell shows cracks and is gone once broken.
- The exit opens only when the floor's Warden is dead.
- Played end to end by script from the bottom shrine: two phrases answered, broken, finished, the way down, the end screen, the save.

### Findings

- Bodies don't block: she can walk through enemies, which made the scripted finishing strikes miss twice (she walked past the kneeling Warden). Decided: they block (below).
- The Warden's bell on the chain reads as a flat shape more than a bell. Art pass.
- The bottom of the tower is a long flat floor with a plain wall: it needs dressing before it is a place you'd show (the casting of light, a broken bell, machinery).
- Whole-floor play by script stalls on each fight's timing; by-hand play is the real check now.

### Layout and dressing (7c)

- Looked at every part of the floor in game first (`JOURNEY_AT=x,y` starts her standing in that cell with every move, for looking at any part of a floor). The top half read well; the bottom third was an empty orange haze, the brick column ended in mid-air, and the Warden stood on a flat floor in a void.
- The Warden's hall: the void under the bronze floor is now masonry, with a stepped (corbelled) vault in three bays over the Warden's ground. The shaft opens into the hall under the brick pier.
- Two new decor entities in LDtk, painted with the level, never solid:
  - GreatBell: a great bell on two chains bolted into the ceiling, with a timber yoke. One hangs over the Warden: the tower's bells being lowered down (LORE.md, floor 1).
  - Column: a column set back from the play plane, from where it is placed down to the floor. Two stand under the vault's piers.
- The back wall at depth: blind arches (the windows' arches walled up, dark recesses) in the same bays lower down; the warm wash from below is about half as strong, so the masonry shows.
- The dead space under the bottom floor is filled.
- The hook pickup is drawn as a hook (eye, shank, curl) with an outline and a round blue glint, instead of a glyph in a square glow.
- The Warden's bell has a bell's profile: crown, waist, flared lip, dark mouth, lit side.
- A test (`decor_is_painted_where_placed`) checks the decor lands where LDtk puts it.
- The bottom of the floor played again by script under the new vault: both phrases answered, Warden finished, way down, end screen, save.

### Bodies block

- Ringers and Wardens block her from the side she came from, while alive and not staggered. A staggered worker lets her through (the grapple passes through it), and nothing blocks her while the grapple carries her. Landing on a head slides her off.
- Blocking uses the drawn width, not the narrower box they walk the level with: 20 px for a Ringer, 28 px for a Warden. Her strike still reaches from there (it reaches about 22 px from her centre).
- Side effect: she is always close when she grapples a staggered Ringer, so the pull takes a tick or two. The execute needs the attack pressed with the grapple or just before it. If that feels wrong by hand, let a press just after the pull count too.
- Tested (`bodies_block_from_the_side_she_came`) and played by script: walking into the Warden stops her, both Warden phrases, the Ringer's parry, grapple and execute.

## Still to do in step 7

- By-hand playthrough and tuning (parry window, phrase speed, Ringer count). Vivek.
- The loft and the shaft are plain but readable; dress them once the bottom has been played.
- The vault's steps read as corbelling; a smoother arch would need painting below cell size.

