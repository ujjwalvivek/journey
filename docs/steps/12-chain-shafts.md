# Step 12: the chain shafts

In progress, 2026-12-16. The move and the enemy come first, in bare test rooms; the floor follows once they feel right.

## The swing

Vivek's choice for floor 3's move. Tap the grapple and it pulls, as before. Keep hold and she hangs from the hook and swings: pushing with the swing builds it, up and down climb the rope, letting go (or a jump) throws her. Dash, strike and parry let go of the rope. No throws come back while she hangs. Approved in the test room ("perfect").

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

hammer.rs, art/hammer.rs. An iron head on a beam between two rails. One falls on the first beat of every bar, or a third or two thirds of the way through it, whatever she does: the floor's time, not hers. It shudders on its latch for 26 ticks first, with dust falling and the latch glowing. Nothing parries it, and it crushes workers as readily as her, so they can be lured under one. While it lies or rises it is solid: she can stand on it and ride up, about nine cells with its own height. It needs twelve cells of room over its plate for the full lift.

## Sinking bells

Bells let down a shaft at 48 px/s, over and over. They hook like any other. The second and third in line follow 96 px higher, so a row of them is a stair that sinks. A test player runs the real physics over the test room's row and gets across from about two seconds in every eleven; the same test can prove the floor's own crossings.

Holding the grapple now always means a swing, from above the bell too: she drops in under it and hauls herself up. It used to become a pull, which threw her down.

## Fixed on the way

- Standing on some tall blocks, a jump was swallowed: rounding left her a hair inside the stone and the sweep took leaving it for a hit (engine, physics.rs).
- Holding the stick away from a wall let go and caught it again in the same tick, over and over, with the sound each time. Now she steps off it.

## Test rooms

Test_Swing, Test_Rigger and Test_Hammers in game/assets/levels/dev.ldtk.

## Still to do

The long cape and its pickup, the shafts' look and music, the level, and a Warden off flat ground.
