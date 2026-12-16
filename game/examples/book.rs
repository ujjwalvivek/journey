//! Writes the drawings of the Listener's book, without running the game:
//! `cargo run --release --example book -- out.ppm`
use game::art::book::{H, W, sheet};

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("book.ppm".into());
    let all = sheet();
    let mut out = format!("P6 {W} {} 255\n", all.h).into_bytes();
    for p in all.px.chunks(4) {
        out.extend(&p[..3]);
    }
    assert!(out.len() > (W * H) as usize);
    std::fs::write(path, out)
}
