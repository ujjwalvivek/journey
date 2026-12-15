# Cast

Accepted 2026-12-15 (ADR D-010). The character and the enemies for the bell foundry (ADR D-009). Nothing here is built.

## Rules every character follows

- Drawn by code, no sprite sheets: a few shapes on a simple skeleton, posed per move and blended, with cloth that moves with speed. Readable at 640×360.
- The world is warm (bronze, fire). The player is the one cool colour: pale steel blue. This flips the old rule, because in a foundry warm is everywhere.
- Size sets pitch: small enemies ring high, big ones ring low.
- Every enemy attack has a tell that starts exactly one beat before the hit. Learn one rule, read every enemy.
- Enemies close the distance, turn to face you, and only start a swing they can land. (The old Ronin did none of this.)
- A strike kills a light enemy. A parry staggers it, and a staggered enemy is a grapple anchor. Killing an enemy removes an anchor, so there is a real choice between the two.

## The player: the tuner

A bell tuner, a woman. Tuners shave metal off a cast bell until it rings true, and they work by ear.

- **Look:** slight build, long steel-blue work coat belted at the waist and flaring to the knees, pale trim on its edge and hem; the hem trails and swings on turns. A deep blue half-cape over the shoulders with a bright edge and a high collar. Wrapped forearms, a bronze bracer on the rod arm, two small silver forks on the belt. A long braid, tied off, that streams behind her when she runs. Everyone else in the foundry wears ear wraps or helmets; her head is bare, hair to the jaw, a brass ear piece (a tuner works by ear). Her face is never shown (LORE.md).
- **Signature:** the rod's fork hums with a faint blue light at all times; a parry turns it into rings.
- **Weapon:** a tuning rod, half blade, half fork. It rings when it meets bronze, which is the parry sound. A short chain hook on the belt is the grapple.
- **Stance:** ready with feet apart and weight back, arm relaxed, the rod carried low and forward; running low and long with the rod trailing behind.
- **Moves:** the current set stays (run, jump, wall grab and slide, dash, strike up, down and forward, parry, grapple and slingshot). New moves unlock between levels.

Drawn in code (game/src/art/tuner.rs, steps/04-tuner.md).

## Gear you can see (agreed 2026-12-15)

No loot system. Each floor's new move comes with a piece of kit that shows on her, so she looks more like the hero the deeper she goes. A first list, to be designed with the floors:

| Floor | Move | Kit |
| ----- | ---- | --- |
| 1 | Grapple to staggered enemies | The chain hook on her belt |
| 2 | Dash | Greaves |
| 3 | Air dash | A longer cape |
| 4 | Down strike off enemies | A bronze pauldron |
| 5 | (none) | The rod's fork re-tuned: a brighter hum |

## Enemies

| Enemy | Role | Tell | When parried | As an anchor |
| ----- | ---- | ---- | ------------ | ------------ |
| Ringer | Basic melee, hammer | Hammer raised, handle creaks | Staggers, rings mid pitch | Pulls you level, slingshot forward |
| Caster | Ranged, ladle of molten bronze | Ladle dips into a glowing pot | Droplet goes back and staggers the caster | Same as Ringer |
| Bearer | Heavy, a small bell as a shield | Plants feet, shield lowers | Needs three parries in one phrase to break | Doesn't move: launches you straight up |
| Rigger | Hangs from chains, swings across shafts | Swing slows at the top | Staggers mid-air | A moving anchor: you swing with it |
| Warden | One per floor, a bell on a chain as a flail | The bell rings before each phrase | Parry a whole phrase to crack the bell | — |

Not enemies, but part of the fights: drop hammers that fall on the beat and can't be parried, and hanging bells that ring when you grapple, pass or strike them.

The anchor column is the level design vocabulary: light enemies carry you forward, heavy ones launch you up, Riggers swing you across.
