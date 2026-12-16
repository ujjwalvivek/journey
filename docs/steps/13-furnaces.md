# Step 13: the furnaces

Started 2026-12-16. As with floor 3, the move and the hazards come first, in a bare test room; the level, its art and its Warden follow once the feel is approved.

## Agreed

- **The down strike** staggers and bounces, and never kills: crossing on workers' heads must not cost their lives.
- **The floor's idea is the pour**: a ladle tips, the channel fills, stands full and drains, always the same. Steam is only a lift, not a second hazard on a timer.
- **The Warden stands in the melt.** Armoured from the front; his run is parried, then his helm is cracked from above.
- White heat and black iron, not more red rock.
- The tower's dented bell goes into the melt while she watches.
- A new enemy, the Stoker. Vivek asked whether this floor had none; the roadmap promises one a floor.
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

## The Stoker

Vivek's question, Claude's enemy. It walks up slowly to seven cells, plants its feet for 42 ticks or so while the grate goes white, and lets out a sheet of fire that runs thirteen cells along the floor (surge.rs). There is nothing to parry: jump it, with a third of a second to do it in. Its stove turns a blade from both sides. A down strike slams the lid: 84 ticks stunned, 36 of them spent in the air. The first one stands alone, right after the pauldron.

## The floor

124 x 116 cells, built by tools/ldtk/floor4_furnaces.py; the .ldtk file is the source now. 11 workers and the Warden, 9 shrines. Floor 3 got a hole under its exit.

| Part | What |
| ---- | ---- |
| Landing | A shrine, the pauldron, and a ledge too high to jump to with a bell under it to bounce from; its face is bronze, nothing to climb |
| Along the top | A Stoker alone, then two ladles with a Caster and a Ringer on the islands |
| The standing pit | The tower's dented bell goes in. Then a long drop |
| Three at once | Stoker, Ringer, Bearer |
| Four bells | As in the test room, the other way round |
| Steam | A vent up to a Stoker and a Rigger |
| Ladles again | Two, a Bearer between them, a Caster beyond |
| The Warden's pit | A shrine, iron plates over the metal, his ladle, the exit (no shaft yet) |

Pits are 13 cells wide: a plain jump falls short, a jump and a dash makes it. A test crosses every one on the real physics, and the four bells, where 13 of 20 strike heights work.

## The Furnace Warden

wader.rs, art/wader.rs. He wades after her to a hammer's length, waist deep, and rises and sinks with the metal.

- Phrases of three blows, then four, then five as his helm cracks, with long and uneven waits between them.
- A whole phrase answered bows him over for 112 ticks, helm out in front, low over the metal. A down strike on it cracks it. Nothing else bites him, and the hook finds no hold. Upright, the helm only rings, but she can bounce off it.
- After every second phrase, and as he comes up from a crack, he brings both fists down: waves run out both ways and go over the low plates. Jump. Two of them one after the other from the second crack on.
- Out of his reach she gets balls of metal. Sent back, they do nothing to him.
- His ladle floods the low plates every round. The two high ones stay clear, and then they are in his reach.

Beaten by script on 2026-12-16: a bot that watches him and presses the buttons won four fights out of four without dying, in 42 to 44 seconds each, with every helm earned by a whole phrase. It starts at the shrine by his pit and fights on the left plates only. It found four faults, all fixed:

- His metal took its height from any ladle in line with him, whatever the storey. The second one along the top of the floor hangs over the left end of his pit, and while that one was full he was lifted out of his own, some 80 cells up.
- Standing on a high plate right over him, the ball could be on her the tick it left his hand. He now throws it from behind his back there, and it takes 19 ticks or more from anywhere.
- A ball sent back counted as an answered blow, and after a crack it opened him by itself. It does nothing to him now, as written above.
- The few ticks the game holds when she parries a ball came off the gap between his first two blows: 22 ticks, where a parry needs 25. His blows now keep their times.

A phrase answered on a high plate while the metal drains bows him with his helm out of reach under the plate. The bot found no strike from there. The fifth blow of the last phrase usually comes that late, so the last crack is easiest from the low plates.

### How he looks

As first drawn: a chest like a boiler with a grate, a bell for a helm, one iron arm with the maul and one bare. Two redraws were tried and thrown out on 2026-12-16: an iron giant with chimneys and layered plates ("too heavy", "like a Japanese general from sekiro"), then a lean half-machine ("his anatomy is all over the place", the hands looked broken). Vivek: "The first warden was much better. Restore that but fix his bottoms." What changed on the first one:

- He was cut off a few pixels over the metal, so nothing showed below his chest as it rose and sank. He now has hips and legs, and is drawn before the metal, which covers him with its own moving surface and heaps up a little round him. A test looks for him under the surface in every pose.
- What he throws is seen in his hand, round, growing as he winds up, and leaves from there. With her right over him the arm is cocked behind his shoulder. A test holds the hand to where the ball starts.

`cargo run --release --example wader -- out.ppm` writes his poses.

## The look

The shafts turned inside out: the light stands behind everything and iron is black against it. Rows of blast furnaces in the glare, brick fronts with their doors open on white, girders, pipes, riveted posts; iron plate underfoot and gratings over the Warden's pit. A first pass in sand colours looked like a desert; it was pushed to orange.

The first shrine in the tower now has a dent in its bell, so that the frame going into the metal here is known again. Those few pixels are the only change to floor 1's look.

## The music

100 BPM, F minor: short cries on a few notes over chords that do not rest. It shares its tempo with floor 1, against the rule that each floor has its own. The tempos left that divide into whole ticks are either too slow for these fights or put blows closer together than a parry.

## Test room

Test_Strike in game/assets/levels/dev.ldtk, made by tools/ldtk/test_strike.py: a Ringer alone; four bells over standing metal; three pits with a ladle each, 13 cells wide, with a Ringer and a Caster on the islands between; a vent; a Ringer, a Bearer and a Caster at once.

## Found on the way

- Workers on floors 1 to 3 were not held to the ledge they start on, though the code meant them to be: the check looked 4 px too high and found no floor. Fixed on every floor at Vivek's word; none of them steps off after her now. Every ledge they keep to is at least 14 cells wide.
- Which way she faces at a start is now tested against the maps, for the start and every shrine of all three floors.
- The test room's first pit had metal 4 cells under the bells, and hanging from one killed her. A bell over metal needs the longest rope (9 cells) and her height clear under it; a test hangs from every bell in the room.

## Not checked

- The Furnace Warden fought to the end by hand. Vivek played the floor down to his pit on 2026-12-16 and passed it ("all good", and the four bells "were fine"); none of his phrases was answered in that run.
- His right-hand plates, by anyone.
- How the music sounds, and the sounds borrowed for the bounce, pour, steam, fire and waves.
- The web build in a browser; it now paints a fourth floor before it is needed.
