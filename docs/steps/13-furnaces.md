# Step 13: the furnaces

Started 2026-12-16. As with floor 3, the move and the hazards come first, in a bare test room; the level, its art and its Warden follow once the feel is approved.

## Agreed

- **The down strike** staggers and bounces, and never kills: crossing on workers' heads must not cost their lives.
- **The floor's idea is the pour**: a ladle tips, the channel fills, stands full and drains, always the same. Steam is only a lift, not a second hazard on a timer.
- **The Warden stands in the melt.** Armoured from the front; his run is parried, then his helm is cracked from above. Not built.
- White heat and black iron, not more red rock. Not built; the test room borrows the shafts' look.
- The tower's dented bell goes into the melt while she watches. Not built.
- "Two beats layered" is dropped: nothing in a fight waits for a beat, and none is heard. The pressure comes from mixed groups, three at most at once, and no pour starts out of sight.

The test room passed on 2026-12-16 ("chef's kiss" for the down strike on bells: hard, and done).

## The down strike

Down and strike in the air. The blade reaches 16 px under her feet for six ticks. What it meets throws her up 5 cells, the same whether or not jump is held, and gives back her dash. It works on workers, molten drops, hanging bells and hammer heads. She steers on the way down. A miss leaves ten ticks of recovery, cut short by landing.

A rung helm stuns for 34 ticks, two less than it takes to come back down on it, so it is no free opening. A parry's longer stagger is not cut short by it. A Warden's helm only rings.

Vivek, after playing: the bounce is good, because she can hook the stunned worker at the top of it and strike at once. That kills a Bearer without a parry too. A Warden's helm does not stun, so it is no way round one.

## The pour

pour.rs, art/pour.rs. One round is four bars: dry 38%, the ladle leans 12%, fills 16%, full 16%, drains 18%. The stream kills too. The metal runs out from where it lands as a wave, and kills only where it has got to. Standing metal covers the low way for a little under half the time. Every pit has its own ladle and its own turn, a third of the round apart. One ladle filling several pits ran its metal through the stone between them; Vivek: "weird and glitchy". It kills workers as well, so over a channel they keep to their islands.

Vivek on the first version: "very rectangle and looks like a bar". The stream is now thrown off the lip in an arc, thins as it falls, wanders, and comes apart in drops at its head and tail; the surface heaps up under it and sends out rings; the metal in the channel turns over in folds.

## Steam

A vent takes her twelve cells up: slow off the grate, gathering speed for half a second, then it lets go. Her steering comes back as she rises. (The first version kicked like a jump; too fast.) It keeps her way through the air and gives back her dash. Covered by metal, it does nothing. Pressing into a wall on the way up makes her grab it, as with any jump, so a ledge over a vent needs a few cells of room.

## Test room

Test_Strike in game/assets/levels/dev.ldtk, made by tools/ldtk/test_strike.py: a Ringer alone; four bells over standing metal; three pits with a ladle each, 13 cells wide, with a Ringer and a Caster on the islands between; a vent; a Ringer, a Bearer and a Caster at once.

## Found on the way

- Workers on floors 1 to 3 were not held to the ledge they start on, though the code meant them to be: the check looked 4 px too high and found no floor. Fixed on every floor at Vivek's word; none of them steps off after her now. Every ledge they keep to is at least 14 cells wide.
- Which way she faces at a start is now tested against the maps, for the start and every shrine of all three floors.
- The test room's first pit had metal 4 cells under the bells, and hanging from one killed her. A bell over metal needs the longest rope (9 cells) and her height clear under it; a test hangs from every bell in the room.

## Not checked

- How it sounds. The bounce, pour and steam borrow existing sounds.
- The web build in a browser.
