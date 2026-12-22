/**--------------------------------------------------------------------------------
 *!  The game's pixel font (step 6, UI.md).
 *?  5 x 7 capitals, digits and a little punctuation, designed here as bitmaps and
 *?  baked into one texture as stamped metal: lit top edges, shaded bottoms and a
 *?  dark outline. Drawn tinted, so one texture gives bronze, pale or dim text.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, linear, rgb};
use crate::input::JourneyAction;
use engine::{Context, Rect, RenderLayer, Vec2};

const GLYPH_W: i32 = 5;
const GLYPH_H: i32 = 7;
//? Each glyph sits in a cell with a one-pixel border for its outline.
const CELL_W: i32 = GLYPH_W + 2;
const CELL_H: i32 = GLYPH_H + 2;
const PER_ROW: i32 = 16;
//? Horizontal advance per character, in glyph pixels.
const ADVANCE: i32 = 6;

#[rustfmt::skip]
const GLYPHS: &[(char, [&str; 7])] = &[
    ('+', [".....", "..#..", "..#..", "#####", "..#..", "..#..", "....."]),
    ('A', [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"]),
    ('B', ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."]),
    ('C', [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."]),
    ('D', ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."]),
    ('E', ["#####", "#....", "#....", "####.", "#....", "#....", "#####"]),
    ('F', ["#####", "#....", "#....", "####.", "#....", "#....", "#...."]),
    ('G', [".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####"]),
    ('H', ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"]),
    ('I', [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."]),
    ('J', ["..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##.."]),
    ('K', ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"]),
    ('L', ["#....", "#....", "#....", "#....", "#....", "#....", "#####"]),
    ('M', ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"]),
    ('N', ["#...#", "#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#"]),
    ('O', [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."]),
    ('P', ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."]),
    ('Q', [".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#"]),
    ('R', ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"]),
    ('S', [".####", "#....", "#....", ".###.", "....#", "....#", "####."]),
    ('T', ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."]),
    ('U', ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."]),
    ('V', ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."]),
    ('W', ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "#.#.#", ".#.#."]),
    ('X', ["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#"]),
    ('Y', ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."]),
    ('Z', ["#####", "....#", "...#.", "..#..", ".#...", "#....", "#####"]),
    ('0', [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."]),
    ('1', ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."]),
    ('2', [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"]),
    ('3', ["#####", "...#.", "..#..", "...#.", "....#", "#...#", ".###."]),
    ('4', ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."]),
    ('5', ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."]),
    ('6', ["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."]),
    ('7', ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."]),
    ('8', [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."]),
    ('9', [".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."]),
    ('.', [".....", ".....", ".....", ".....", ".....", ".##..", ".##.."]),
    (',', [".....", ".....", ".....", ".....", ".##..", "..#..", ".#..."]),
    (':', [".....", ".##..", ".##..", ".....", ".##..", ".##..", "....."]),
    ('-', [".....", ".....", ".....", "#####", ".....", ".....", "....."]),
    ('!', ["..#..", "..#..", "..#..", "..#..", "..#..", ".....", "..#.."]),
    ('?', [".###.", "#...#", "....#", "...#.", "..#..", ".....", "..#.."]),
    ('<', ["...#.", "..#..", ".#...", "#....", ".#...", "..#..", "...#."]),
    ('>', [".#...", "..#..", "...#.", "....#", "...#.", "..#..", ".#..."]),
    ('/', ["....#", "...#.", "...#.", "..#..", ".#...", ".#...", "#...."]),
    ('%', ["##..#", "##.#.", "...#.", "..#..", ".#...", ".#.##", "#..##"]),
    ('\'', ["..#..", "..#..", ".#...", ".....", ".....", ".....", "....."]),
];

pub struct Font {
    texture: usize,
}

//? Whether a letter has a dot there, for casting words into things.
pub(crate) fn dot(c: char, x: i32, y: i32) -> bool {
    glyph_index(c).is_some_and(|i| {
        let row = GLYPHS[i].1.get(y as usize);
        row.and_then(|r| r.as_bytes().get(x as usize))
            .is_some_and(|b| !matches!(b, b'.' | b' '))
    })
}

#[cfg(test)]
pub(crate) fn known(c: char) -> bool {
    glyph_index(c).is_some()
}

//? A letter's rows, for painting straight on to stone.
pub(super) fn glyph(c: char) -> Option<&'static [&'static str; 7]> {
    glyph_index(c).map(|i| &GLYPHS[i].1)
}

fn glyph_index(c: char) -> Option<usize> {
    let c = c.to_ascii_uppercase();
    GLYPHS.iter().position(|(g, _)| *g == c)
}

impl Font {
    //? Bake the glyphs into a texture as stamped metal, in white, to be tinted.
    pub fn new(ctx: &mut Context<JourneyAction>) -> Self {
        let canvas = bake();
        Self {
            texture: ctx.create_texture_rgba(canvas.w, canvas.h, canvas.px, "font"),
        }
    }

    //? Width in screen pixels of `text` at `scale`.
    pub fn width(text: &str, scale: f32) -> f32 {
        let n = text.chars().count() as f32;
        if n == 0.0 {
            0.0
        } else {
            (n * ADVANCE as f32 - 1.0) * scale
        }
    }

    pub fn height(scale: f32) -> f32 {
        GLYPH_H as f32 * scale
    }

    //? Draw text with its top-left at `pos` (world pixels), tinted `colour`.
    pub fn draw(
        &self,
        ctx: &mut Context<JourneyAction>,
        text: &str,
        pos: Vec2,
        scale: f32,
        colour: Rgb,
        alpha: f32,
    ) {
        self.draw_stretched(ctx, text, pos, Vec2::splat(scale), colour, alpha);
    }

    //? Like `draw`, with separate horizontal and vertical scales (letters on a curve).
    pub fn draw_stretched(
        &self,
        ctx: &mut Context<JourneyAction>,
        text: &str,
        pos: Vec2,
        scale: Vec2,
        colour: Rgb,
        alpha: f32,
    ) {
        let tint = linear(colour, alpha);
        for (i, c) in text.chars().enumerate() {
            let Some(g) = glyph_index(c) else {
                continue;
            };
            let (gx, gy) = ((g as i32 % PER_ROW) * CELL_W, (g as i32 / PER_ROW) * CELL_H);
            let at = Vec2::new(
                (pos.x + (i as i32 * ADVANCE) as f32 * scale.x - scale.x).round(),
                (pos.y - scale.y).round(),
            );
            ctx.draw_sprite_from_sheet_layer(
                RenderLayer::Debug,
                at,
                Vec2::new(CELL_W as f32 * scale.x, CELL_H as f32 * scale.y),
                tint,
                Rect::new(gx as f32, gy as f32, CELL_W as f32, CELL_H as f32),
                false,
                self.texture,
            );
        }
    }
}

fn bake() -> Canvas {
    let rows = (GLYPHS.len() as i32 + PER_ROW - 1) / PER_ROW;
    let mut c = Canvas::new((PER_ROW * CELL_W) as u32, (rows * CELL_H) as u32);
    for (g, (_, bitmap)) in GLYPHS.iter().enumerate() {
        let (ox, oy) = (
            (g as i32 % PER_ROW) * CELL_W + 1,
            (g as i32 / PER_ROW) * CELL_H + 1,
        );
        let on = |x: i32, y: i32| {
            (0..GLYPH_W).contains(&x)
                && (0..GLYPH_H).contains(&y)
                && bitmap[y as usize].as_bytes()[x as usize] == b'#'
        };
        for y in -1..=GLYPH_H {
            for x in -1..=GLYPH_W {
                if on(x, y) {
                    //? Stamped metal: lit where the stroke has an open top, shaded at the bottom.
                    let v = if !on(x, y - 1) {
                        255.0
                    } else if !on(x, y + 1) {
                        158.0
                    } else {
                        208.0
                    };
                    c.set(ox + x, oy + y, rgb(v as u8, v as u8, v as u8), 1.0);
                } else if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| on(x + dx, y + dy))
                {
                    c.set(ox + x, oy + y, rgb(26, 26, 26), 1.0);
                }
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_five_by_seven_and_unique() {
        for (c, rows) in GLYPHS {
            for row in rows {
                assert_eq!(row.len(), 5, "{c}: {row}");
            }
        }
        for (i, (c, _)) in GLYPHS.iter().enumerate() {
            assert_eq!(glyph_index(*c), Some(i), "duplicate {c}");
        }
    }

    #[test]
    fn text_width_counts_advances() {
        assert_eq!(Font::width("AB", 1.0), 11.0);
        assert_eq!(Font::width("", 2.0), 0.0);
        assert!(glyph_index('a').is_some());
    }
}
