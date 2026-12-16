# Step 19: tuning

The skills page works: the four moves are bought and undone on the bell, as laid out in [PROGRESSION](../PROGRESSION.md).

## What happens

- A point lies where the move used to, a tuning fork, the same for every move. Walking into it adds one to the forks beside her moves, bottom left, with a +1 rising off them, and that floor's move now costs one. She need not take it: the point can go to something else, or be kept.
- A popup says SKILL POINT and which button to hold for the skill page. It stays until she has looked. A tap of the same button opens whatever page was open last. Until she has tuned something she can do it wherever she is.
- The page opens on the move whose point she has and has not used.
- The first version showed the move's own kit, opened the tree by itself and left the mark on the greaves (Vivek asked for the fork, the +1, the popup and the mark).
- A Warden's point shows the same +1.
- A cold move shows its price as marks under it, bright when she can pay. What she has to spend stands as tuning forks at the foot of the right hand side.
- At any shrine she has rung, the same button tunes a move or undoes it, free. Elsewhere the page says TUNED AT A SHRINE and does nothing.
- For a third of a second after it opens nothing can be chosen, so a jump meant for the floor does not buy anything.
- Tuning a move stamps its name and button when she is back in play, as finding it used to.

## Points

Every needed move found and every Warden beaten, killed or spared, gives one. The founder gives none. No floor can be left without both, so the points are counted from the floor she is on and nothing about them is saved; only what she has tuned is (`tuned=`). A save from before this has every move it had found.

A floor started from the floors page comes with the moves of the floors above tuned and the Wardens' points to spend.

## Where

tuning.rs: prices and points, with the tests of what can be afforded when, and the one that looks for traps. pages.rs: the tree. lib.rs: `tree`, `at_a_shrine`, `tune`. With a bot playing, a found move is tuned at once.

## Open

- Not tried with a pad held down.
- The wait on the third floor and later is thin until the optional skills are there: after the swing there is nothing left to spend on but the down strike.
