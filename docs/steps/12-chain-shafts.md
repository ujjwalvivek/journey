# Step 12: the chain shafts

First pass 2026-12-16. The move, the enemy and the hammers were tried in bare test rooms first; the floor was built from what was approved there.

## The swing

Vivek's choice for floor 3's move. Tap the grapple and it pulls, as before. Keep hold and she hangs from the hook and swings: pushing with the swing builds it, up and down climb the rope, letting go (or a jump) throws her. A dash lets go of the rope. A parry or a strike does not: she does it one-handed and swings on. No throws come back while she hangs. Approved in the test room ("perfect").

- The bells are weights on chains (anchor_bell.rs), not fixed points. Her pull moves the bell, the bell moves her, and it swings on after she has gone. The hook sits in its lip.
- She swings about the point the bell would hang from without its own rocking; otherwise the rocking soaks up her speed.
- The line is braided rope with an iron hook. The blue glow only marks the bell she is aiming at.

## The Rigger

- Hangs on a chain (rigger.rs) and sets its length to her height.
- A real weight on a chain at all times. It pumps itself higher swing by swing, turns only at the top of an arc, and its chain runs out at a limited speed. A test checks every tick of an attack for a jump or a jerk. (First version moved along a script; Vivek saw it stretch in a snap and turn in mid-air.)
- It winds up away from her first, whatever way it was drifting, and does not start down until its chain is long enough, so its first pass always comes at her.
- High enough, it holds on at the top: the tell. Then down through where she is, billhook out. The hold is stretched a little so that the pass meets her on a 16th.
- Every third pass it turns straight round at the far side, with a much shorter stop.
- Parried, it hangs stunned for two seconds and swings loose. Pull in and strike it, leap at it with the sword from below, sling past it, or hold the grapple and swing from it. Riding it carries her across and down, so the far side should be lower.
- Its chain is at most 15 cells. Placed higher than that above a floor it cannot reach her, so every one needs its ceiling checked.
- A fallen Rigger leaves its chain swinging.

## Drop hammers

hammer.rs, art/hammer.rs. An iron head on a beam between two rails. One falls on the first beat of every bar, or a third or two thirds of the way through it, whatever she does: the floor's time, not hers. It shudders on its latch for 26 ticks first, with dust falling and the latch glowing. Nothing parries it, and it crushes workers as readily as her, so they can be lured under one. While it lies or rises it is solid: she can stand on it and ride up. It falls from 14 cells where there is room (20 cells from floor to ceiling); on this floor a bar is 3.2 seconds.

## Counterweights

rigging.rs, art/wheels.rs. Two bells on one chain over a pair of wheels. Hang from one and it goes down while the other goes up by as much; let go and they settle level, slowly. So waiting costs: the next bell climbs out of reach. They took the place of bells that sank on their own, which simply vanished at the bottom.

Holding the grapple now always means a swing, from above the bell too: she drops in under it and hauls herself up. It used to become a pull, which threw her down.

## The floor

112 x 126 cells, built by tools/ldtk/floor3_shafts.py; the .ldtk file is the source now. 10 workers, 8 shrines. Floor 2 got a hole under its exit and more rock below it; nothing else there changed.

| Part | What |
| ---- | ---- |
| Landing | A shrine, the long cape (the swing), one bell over molten metal |
| First Rigger | Alone, over solid ground |
| Hammer hall | Three tall hammers with a Ringer among them, a Caster at the end, and a hammer to ride up to the way on |
| Counterweights | A pit 24 cells wide |
| The Rigger's bells | Two bells over 28 cells, a Rigger swinging through them |
| The platform | A Bearer, a Ringer and a Rigger |
| Counterweights again | The other way, with a Caster and a Ringer on the far side |
| The Warden's bowl | A shrine, the Warden, the exit (no shaft yet) |

Molten metal kills at a touch. A test player (`cross` in player.rs) runs the real physics over the real level and tries every gap 36 ways; the floor's hardest has 13 that work. The bells were placed by searching with it.

## The Shaft Warden

Hangs from a great chain over a bowl of stone with molten metal at the bottom; the bowl follows the arc of the swing, so there is no safe place to stand. It does not stop between passes. Answer three to break its stance, then four, then five. A pass that goes away from her, or that she dodges, neither counts nor sets her back. After every second pass it stops at the top, its bell comes up full of molten metal, and it throws a ball of it; two, once its bell is cracked. A ball bursts into four where it lands. Parried, it goes straight back and counts as an answer. The next pass waits until both can be parried.

Stunned, it hangs out over the metal: hook it and strike. The blow kicks her back off it toward the side she came from.

## The look

The building ends here. The top still has the hall's brick and timber, cold and dark; the brick breaks off in courses and the beams are snapped, and from the hammer hall down it is raw rock, open on all sides, ash grey and lit only from below. The red grows with depth, so the furnaces keep the full heat for floor 4. Smoke over the fires, other shafts and their chains standing in it, black pillars and links as tall as she is nearer by, the stolen bells going down behind everything. The first version had brick walls and looked like the tuning hall; Vivek turned it down. The molten surface is drawn live, two pixels at a time: lumps, drifting slag, bubbles that swell and burst.

## The music

75 BPM, D minor: long held notes with wide steps down between them, drums placed where the hammers are not.

## Fixed on the way

- Standing on some tall blocks, a jump was swallowed: rounding left her a hair inside the stone and the sweep took leaving it for a hit (engine, physics.rs).
- Holding the stick away from a wall let go and caught it again in the same tick, over and over, with the sound each time. Now she steps off it.

## Test rooms

Test_Swing, Test_Rigger and Test_Hammers in game/assets/levels/dev.ldtk.

## Not checked

- The whole floor played through by hand.
- How the music and the hammer's blow sound. Claude cannot listen.
- The web build in a browser; it now paints a third floor before it is needed.
