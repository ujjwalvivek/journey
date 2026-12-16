# Cast

Accepted 2026-12-15 (ADR D-010). The character and the enemies for the bell foundry (ADR D-009). Built so far: the tuner, Ringer, Caster, Bearer, Rigger and Warden.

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
| 2 | Dash, on the ground and once in the air | Greaves |
| 3 | Swing: hold the grapple to hang and swing | A longer cape |
| 4 | Down strike: stuns what is under her and bounces off it | A bronze pauldron |
| 5 | (none) | The rod's fork re-tuned: a brighter hum |

## Enemies

| Enemy | Role | Tell | When parried | As an anchor |
| ----- | ---- | ---- | ------------ | ------------ |
| Ringer | Basic melee, hammer | Hammer raised, handle creaks | Staggers, rings mid pitch | Pulls you level, slingshot forward |
| Caster | Ranged, ladle of molten bronze | Ladle dips into a glowing pot | Droplet goes back and staggers the caster | Same as Ringer |
| Bearer | Heavy, a small bell as a shield | Plants feet, shield lowers | Needs three parries in one phrase to break; its back is bare (steps/11) | Doesn't move: launches you straight up |
| Rigger | Hangs from chains, swings across shafts | Swing slows at the top | Staggers mid-air | A moving anchor: you swing with it |
| Stoker | A lit stove strapped to its chest; a sheet of fire along the floor that no parry answers | Feet planted, the grate goes white, the lid rattles | Nothing to parry; too hot to strike until a blow from above slams the lid | Same as Ringer, once its lid is down |
| Moulder | In a mould no blade goes through; burnt and quick once out of it | Iron overhead; flinch and it stops and waits. Only the blow that is meant glints | The mould bursts; the second time it staggers | Same as Ringer, once out |
| Warden | One per floor, a bell on a chain as a flail | The bell rings before each phrase | Parry a whole phrase to crack the bell | — |

Not enemies, but part of the fights: drop hammers that fall on the beat and can't be parried, ladles that fill their pits with metal and let them drain, steam vents that carry her up, and hanging bells that ring when you grapple, pass or strike them.

The anchor column is the level design vocabulary: light enemies carry you forward, heavy ones launch you up, Riggers swing you across.

## Playtest changes (2026-12-15)

- Ringers and Wardens walk a short stretch of their platform until they notice her, pausing at each end. They see ahead of them and hear her close behind. Once they notice, they chase; if she gets away, they go back to walking.
- At rest the Ringer's hammer hangs low. Only the tell raises it, so a raised hammer always means a blow is coming. The tell heats the outline orange, flashes on the hammer as it starts up, and glints at the top.
- A parried enemy is thrown back a step and flashes white, and its armour rings.
- The Warden is half again as big as a Ringer: dark iron plate with bronze trim, a helm cast like a small bell, a cloak, and a heavier bell on its chain.

## Fight pacing (second playtest, 2026-12-15)

This replaces the one-beat tell and the rhythm patterns above. Waiting for the beat made every fight a slow count to four.

- No beat is heard in a fight, and nobody waits for one. Blows still land on 16th notes, so they can sit inside the floor's music, but an enemy in reach starts its attack at once.
- Ringer: a tell of about half a second, stepping in while the hammer rises, then a fifth of a second before it comes again. Every third attack is two blows.
- Warden: its bell rings as each phrase starts. Still three blows, but their spacing changes from phrase to phrase, and it rests for under half a second between phrases.
- A stagger lasts a second and a half. A strike near a staggered enemy carries her to it.
- A parry catches blows from both sides, and she turns to face the enemy she parried.
- The parry holds for 7 ticks (117 ms) from the press, then recovers; 20 ticks in all. The move table says 8, but the tick of the press is spent starting it. Before the 2026-12-16 playtest it was two ticks shorter.
- She can parry and strike on the rope: one hand holds on, the swing goes on.
- A Rigger or the shafts' Warden hits with its whole body for the whole pass, in both directions.
- The Warden takes three blows. Answering a whole phrase staggers it and opens it to one blow; that blow cracks its bell and it is back on guard. Outside a stagger its armour turns the blade. (Before, parrying alone cracked the bell and only the last blow was hers.)

## Floor 5's two (2026-12-16, duel.rs)

- **The Moulder**, second version. Packed in the loam mould of a bell, hooped with iron, fire showing in its cracks; no blade goes through that. It watches her: a parry thrown before its blow glints stops the blow in the air, and it lands 17 ticks later, while that parry (20) is running out. It can be drawn twice in one attack. Once it has glinted, for the last 12 ticks, it is meant and a parry works. It also makes false drops of its own, always one in its first attack. A parry thrown at somebody else's blow or at a drop does not draw it, so a group can always be answered. One answer, or a blow from above, bursts the mould. What steps out is burnt, lean and three times as quick, slips a blade it sees coming, and is open only once parried or for a moment after its own swing.
- **The Listener**, floor 5's Warden. Catches every blade, from any side, and answers it. Parry the answer and strike again within 48 ticks; three answers in one breath open them, then four, then five. Every second one they step back and have to be followed. Parrying what they start themselves opens nothing, so waiting never wins. With one crack their answers have false drops in them, with two some are double, and the light goes out: what is left is a little round her rod, the glint, and the flash when bronze meets bronze.
- **The founder**, the last fight. Old, deaf, and the biggest person in the foundry: bald, white beard, linen round his ears, a long coat and a scorched apron, one arm cased in bronze. He swings a bell on a long chain, near or far, and slams it; slams can only be jumped. Every blow of a phrase parried opens him. Two blows on the rim, three on the great bell, and then only the rope is left. See [steps/15](steps/15-founder.md).
