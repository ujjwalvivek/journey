# Step 24: the Listener's book

As set out in [UI](../UI.md) and [LORE](../LORE.md). The words are [BOOK.md](../BOOK.md), approved by Vivek without a change, and a test holds the game to them letter for letter.

## How it works

- **The pages.** 29, a row to a part on the left leaf: places, workers, bosses, creatures, things with her at the end. The right leaf has the drawing, the name and the words of the one chosen. A page not open is an empty place, and says nothing.
- **What opens them.** A place by being there; a worker, an animal, a hammer or a ladle by being close; a shrine by ringing one; the great bell by being out on its face; a Warden once beaten. Hers opens with the Listener's. The founder's opens as the credits begin, so the book can also be read from the title.
- **Kept for good.** A new descent does not shut them (`book=` in the save). A save from before this has open what its finished floors would have opened.
- **Nothing points at it.** No message when a page opens.
- **The drawings.** Scratched light into dark plate, all in one bronze. People and things are posed from the game's own figures, the animals are drawn larger for it. Only she is blue.

## Where

book.rs: the words, what opens a page. art/book.rs: the drawings; `cargo run --release --example book -- out.ppm` writes them all. pages.rs: `draw_book`. lib.rs: `read_on`.

## Open

- Whether every page opens in one ordinary descent has been worked out, not played.
