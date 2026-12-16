# Step 20: three more skills

Through, the sling and the long note, as set out in [PROGRESSION](../PROGRESSION.md).

## How they work

Vivek on the first version: Through "should have a better different moveset", the sling "looks like a web line attaching to the ball", the long note "very meh while activating". Each is its own move now.

- **Through.** A blow that lands within about four cells while she dashes counts; mostly she is past him before it comes down. Time catches for a moment in the dark, the dash comes back, and she spins out on the far side of him, facing him. A strike out of the spin, or within 26 ticks after, is the cut: back through him in one line. It bites if he is open to it. If not, it answers that blow as a parry would have, and counts toward his phrase. A dash too early gets nothing.
- **The sling.** Flung metal within twelve cells glows blue, and the hook goes for it when it is nearer than the bell she could take. The rope runs out and bites; the metal burns up and comes round her head on it, faster and faster, about one and a third turns in half a second; then it is let go, at whoever flung it or, if they are down, whoever is nearest. A worker it meets on the way round reels. She can walk meanwhile. A worker already reeling comes first for the hook.
- **The long note.** Hold E, or Y on the pad, on the ground. It gathers for 80 ticks: the view closes in on her, the room goes dark, stones come up off the floor, light runs in to the rod and stands up from it, and the notes climb the scale, each sooner than the last. Let go after that: a held breath of 11 ticks with nothing lit but her, then it goes off. Light tears out from the rod in hard pixels, a wall of sound as high as the room runs 30 cells ahead, and all that hangs is thrown swinging. A first flash was one sheet of see-through white over the screen, and looked like that.
- Let go of the note sooner, or dash, strike, parry or jump, and it is only broken off, not spent. It is felt seven cells up and down. The Moulder's mould bursts, the furnaces' Warden bows so that his helm can be cracked, the founder is opened as by a whole phrase. A Warden who is not fighting yet does not hear it, nor does the founder in his leap.
- With SCREEN SHAKE off the burst of light is thinned out too.

## Where

ripple.rs: the gathering, the burst and the wall. whirl.rs: the way round on the hook. player.rs: `handle_note`, `go_through`, `handle_through`. molten.rs: `catch`, `carry`, `let_fly`. enemy.rs: `hear_note`. lib.rs: `ring_note`, `cut_through`, `swing_metal`. foley.rs: `boom`.

## Checked

In the test rooms, frame by frame: a Ringer and the tower's Warden caught by the note, the Warden mid-swing; a Caster staggered by its own drop; the spin and the cut back through the Warden, counted in his phrase. Tests: the note opens every kind of worker and boss and nobody beaten or asleep, it passes everyone in front once, metal on the hook burns nobody and goes home, all seven skills take exactly nine points.

## Open

- The bots do not use any of the three.
- How strong the long note is against each boss has only been tried on the tower's Warden.
- Not tried on a pad.
