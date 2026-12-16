/**--------------------------------------------------------------------------------
 *!  Drawing the drop hammers (hammer.rs): an iron head on a banded timber stem, running
 *?  between two guide rails, over a plate worn bright. It shudders and sheds dust
 *?  before it falls, and throws sparks and dust when it lands.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, fbm, linear, mix, rand01, rgb, scale};
use super::ringer::blit;
use crate::hammer::{HEAD, Hammer, Part, SHUDDERS};
use crate::input::JourneyAction;
use engine::{Context, RenderLayer, Vec2};
use std::sync::OnceLock;

const IRON: Rgb = rgb(62, 62, 70);
const IRON_HI: Rgb = rgb(138, 138, 150);
const IRON_DARK: Rgb = rgb(28, 28, 34);
const WORN: Rgb = rgb(188, 186, 190);
const BAND: Rgb = rgb(150, 102, 52);
const BAND_HI: Rgb = rgb(222, 170, 98);
const BEAM: Rgb = rgb(96, 68, 42);
const BEAM_HI: Rgb = rgb(140, 102, 62);
const BEAM_DARK: Rgb = rgb(52, 36, 24);

pub(super) fn head() -> &'static Canvas {
    static PICTURE: OnceLock<Canvas> = OnceLock::new();
    PICTURE.get_or_init(|| {
        let (w, h) = (HEAD.x as i32, HEAD.y as i32);
        let mut c = Canvas::new(w as u32, h as u32);
        for y in 0..h {
            //* Shoulders cut back at the top, a lip at the face.
            let inset = match y {
                0..=5 => 8 - y,
                _ if y >= h - 7 => 0,
                _ => 2,
            };
            for x in inset..w - inset {
                let u = x as f32 / w as f32;
                let pits = fbm(x as f32 * 0.35, y as f32 * 0.35, 901, 3) * 0.35 - 0.17;
                let mut col = scale(IRON, 1.25 - 0.75 * u + pits);
                let band = (12..17).contains(&y) || (25..28).contains(&y);
                if band {
                    col = scale(mix(BAND_HI, BAND, (u * 1.6).min(1.0)), 1.1 - 0.5 * u);
                    if y == 12 || y == 25 {
                        col = mix(col, BAND_HI, 0.5);
                    }
                    if (12..17).contains(&y) && (x % 9 == 4) && y == 14 {
                        col = BAND_HI;
                    }
                }
                if y >= h - 7 {
                    col = scale(mix(IRON, IRON_HI, 0.35), 1.15 - 0.6 * u + pits);
                }
                if y >= h - 2 {
                    col = mix(col, WORN, 0.6);
                }
                let edge = x == inset || x == w - inset - 1 || y == 0;
                if edge {
                    col = if x == inset { IRON_HI } else { IRON_DARK };
                }
                if y == h - 8 || y == 17 || y == 28 {
                    col = scale(col, 0.45);
                }
                c.set(x, y, col, 1.0);
            }
        }
        c
    })
}

pub fn draw(ctx: &mut Context<JourneyAction>, h: &Hammer, time: f32) {
    let rect = |ctx: &mut Context<JourneyAction>, x: f32, y: f32, w: f32, t: f32, col: Rgb| {
        if t > 0.0 {
            let size = Vec2::new(w, t);
            ctx.draw_rect_layer(
                RenderLayer::World,
                Vec2::new(x, y).round(),
                size,
                linear(col, 1.0),
            );
        }
    };
    let (x, floor) = (h.foot.x, h.foot.y);
    let shake = if h.part == Part::Shudder {
        ((time * 70.0).sin() * 1.4).round()
    } else {
        0.0
    };
    let top = h.face - HEAD.y;

    //? Guide rails from the plate to the stone above, set back behind everything.
    for side in [-1.0f32, 1.0] {
        let rx = x + side * 28.0 - 2.0;
        rect(
            ctx,
            rx,
            h.ceiling,
            4.0,
            floor - h.ceiling,
            scale(IRON, 0.62),
        );
        rect(ctx, rx, h.ceiling, 1.0, floor - h.ceiling, scale(IRON, 1.1));
        let mut y = h.ceiling + 18.0;
        while y < floor - 12.0 {
            rect(ctx, rx - 1.0, y, 6.0, 3.0, scale(IRON, 0.9));
            y += 40.0;
        }
    }
    //? The plate it strikes, let into the floor and beaten bright in the middle.
    rect(ctx, x - 33.0, floor, 66.0, 5.0, scale(IRON, 0.8));
    rect(ctx, x - 33.0, floor, 66.0, 1.0, IRON_HI);
    rect(ctx, x - 19.0, floor, 38.0, 1.0, WORN);

    //? The stem: a squared beam with iron bands that ride up with it.
    let stem = h.ceiling;
    rect(ctx, x - 7.0 + shake, stem, 14.0, top - stem + 2.0, BEAM);
    rect(ctx, x - 7.0 + shake, stem, 2.0, top - stem + 2.0, BEAM_HI);
    rect(ctx, x + 4.0 + shake, stem, 3.0, top - stem + 2.0, BEAM_DARK);
    let mut y = top - 10.0;
    while y > stem {
        rect(ctx, x - 8.0 + shake, y, 16.0, 4.0, scale(IRON, 1.1));
        rect(ctx, x - 8.0 + shake, y, 16.0, 1.0, IRON_HI);
        y -= 26.0;
    }
    //? The collar in the ceiling it runs through, and the latch that lets it go.
    rect(ctx, x - 14.0, h.ceiling, 28.0, 6.0, scale(IRON, 0.95));
    rect(ctx, x - 14.0, h.ceiling, 28.0, 1.0, IRON_HI);

    blit(
        ctx,
        head(),
        Vec2::new(x - HEAD.x / 2.0 + shake, top),
        RenderLayer::World,
    );

    if h.part == Part::Shudder {
        //? About to go: dust sifting out of the collar, the latch grinding hot.
        for k in 0..8 {
            let t = (time * (1.6 + rand01(k, 1, 5)) + rand01(k, 2, 5)).fract();
            let px = x - 20.0 + rand01(k, 3, 5) * 40.0;
            let at = Vec2::new(px, h.ceiling + 6.0 + t * t * 60.0).round();
            let col = [0.62, 0.52, 0.42, 0.7 * (1.0 - t)];
            ctx.draw_rect_layer(RenderLayer::World, at, Vec2::ONE, col);
        }
        let glow = 0.5 + 0.5 * (time * 50.0).sin();
        for side in [-1.0f32, 1.0] {
            ctx.draw_rect_additive_layer(
                RenderLayer::Effects,
                Vec2::new(x + side * 11.0 - 2.0, h.ceiling + 2.0).round(),
                Vec2::new(4.0, 3.0),
                [1.0, 0.55, 0.2, 0.5 + 0.4 * glow],
            );
        }
        //? Its shadow gathers on the plate.
        ctx.draw_rect_layer(
            RenderLayer::World,
            Vec2::new(x - 22.0, floor).round(),
            Vec2::new(44.0, 2.0),
            [0.0, 0.0, 0.0, 0.6],
        );
    }
    if h.since < SHUDDERS {
        //? The blow: sparks out along the floor, dust after them.
        let t = h.since as f32 / 60.0;
        let fade = 1.0 - h.since as f32 / SHUDDERS as f32;
        for k in 0..22 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let out = 60.0 + 150.0 * rand01(k, 1, 77);
            let up = 30.0 + 110.0 * rand01(k, 2, 77);
            let px = x + side * (HEAD.x / 2.0 + out * t);
            let py = floor - 2.0 - up * t + 330.0 * t * t;
            if py < floor {
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    Vec2::new(px, py).round(),
                    Vec2::splat(if k % 5 == 0 { 2.0 } else { 1.0 }),
                    [1.0, 0.66, 0.28, fade],
                );
            }
            let dust =
                x + side * (HEAD.x / 2.0 + (14.0 + 40.0 * rand01(k, 3, 77)) * (t * 2.2).min(1.0));
            let high = floor - 2.0 - 14.0 * rand01(k, 4, 77) * (t * 3.0).min(1.0);
            ctx.draw_rect_layer(
                RenderLayer::World,
                Vec2::new(dust, high).round(),
                Vec2::splat(2.0),
                [0.30, 0.25, 0.21, 0.5 * fade],
            );
        }
    }
}
