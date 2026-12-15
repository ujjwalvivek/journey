# Step 10: kept and killed

First pass 2026-12-15. Goal: a run that spares everyone and one that kills everyone end differently. Nothing on screen says so during play.

## The rules (agreed 2026-12-15)

- **Spared:** she answered one of their blows with a parry and left them alive. The parry is the note they feel through the wraps. Running or dashing past someone counts as nothing: they never heard it.
- **Killed:** by her blade, the grapple strike or a falling bell.
- **Coming back:** workers return to their places when she dies and when she rings a shrine for the first time. After a shrine each one returns once its place is out of sight, so nobody appears in view.
- **The last meeting counts.** Someone killed, who has come back, can still be spared, and the other way round.
- **Wardens** go down on one knee when the third blow breaks their bell. That counts as spared and opens the way down. A beaten Warden stays beaten, through death and CONTINUE. The great bell still kills one, kneeling or not.

## The tower

The End screen shows the bell tower at night with one small bell for every worker in the floors built so far. Those she spared stand under theirs, wraps off, and ring them in turn. The other bells hang dark. With nobody spared it is empty and the music stops. The whole ending is step 16; more floors will need more than one row of bells.

## Changes

| Where | Change |
| ----- | ------ |
| game/src/met.rs (new) | Who was met, on which floor, and how it ended |
| game/src/art/tower.rs (new) | The tower at night, the bells, who rings when |
| game/src/enemy.rs | `Kneeling`, `answered` |
| game/src/art/ringer.rs | The kneeling Warden, the freed workers |
| game/src/lib.rs | `bring_back`, `tower_places`; a beaten Warden is put back as she left it |
| game/src/save.rs | `spared=` and `killed=`, as floor:worker pairs |

## Checks

- Tests: the last meeting counts; a Warden counts once beaten; the record survives saving; each ringer rings once a round.
- Played by script: the End screen with all, some and none spared; a Ringer killed, the next shrine rung, the Ringer back and the kill still on record; a whole Warden fight won with parries, after which the hatch opens.

## Not checked

- How the tower's bells sound together.
- A descent from the top of floor 1 to the end by hand.
