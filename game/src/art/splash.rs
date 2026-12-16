/**--------------------------------------------------------------------------------
 *!  The two screens before the title: what has happened, and half a question that the
 *?  title finishes. The words are pressed into the black sand a foundry casts in, and
 *?  the metal is poured: it runs from letter to letter and sets.
 *?  Each lasts three swings of the title's clapper, and comes up on a note of its tune.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, fbm, linear, mix, rand01, rgb};
use super::font::Font;
use super::logo::{Cast, Heat};
use super::title::{H, W};
use crate::input::JourneyAction;
use engine::{Context, Rect, RenderLayer, Vec2};

//? Seconds each is up.
pub const EACH: f32 = crate::overture::LEAD as f32 / 2.0;
const FADE: f32 = 0.28;
//? When the metal starts to run, and how long it takes to the last letter.
const POUR: f32 = 0.12;
const RUNS: f32 = 1.35;
const SAYS: [[&str; 2]; 2] = [["THE FOUNDRY", "HAS GONE DEAF"], ["WOULD YOU", "DARE TO"]];
//? How far each line is from the middle.
const APART: f32 = 31.0;
const MIDDLE: Vec2 = Vec2::new(W as f32 / 2.0, H as f32 / 2.0);

pub struct Splash {
    sand: usize,
    //* The same sand with the metal's light on it.
    lit: usize,
    says: [[Cast; 2]; 2],
    bare: bool,
}

//? Black sand, rammed flat: grain, a few brighter ones, soft swells, dark at the sides.
fn paint_sand() -> Canvas {
    let mut c = Canvas::new(W, H);
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let off = (Vec2::new(x as f32, y as f32) - MIDDLE) / MIDDLE;
            let side = (1.0 - (off * Vec2::new(0.9, 1.0)).length()).clamp(0.0, 1.0);
            let swell = fbm(x as f32 * 0.018, y as f32 * 0.03, 71, 4);
            let grain = rand01(x, y, 72);
            let mut l = side * (0.35 + 0.5 * swell) * (0.65 + 0.5 * grain);
            if rand01(x, y, 73) < 0.012 {
                l += 0.5 * side;
            }
            //* A few flat steps and dither between them, like every other surface here.
            let l = ((l * 6.0 + rand01(x, y, 74) - 0.5).round() / 6.0).clamp(0.0, 1.0);
            c.set(x, y, mix(rgb(5, 4, 6), rgb(44, 33, 30), l), 1.0);
        }
    }
    c
}

//? The grains that catch the metal's light: all of them close by, fewer and fewer further up
//? and down, so the light has no edge.
fn paint_lit() -> Canvas {
    let mut c = Canvas::new(W, H);
    for y in 0..H as i32 {
        let away = (y as f32 - MIDDLE.y).abs() / 62.0;
        let near = (-away * away).exp();
        for x in 0..W as i32 {
            let swell = fbm(x as f32 * 0.03, y as f32 * 0.05, 71, 3);
            let catch = near * (0.45 + 0.8 * swell);
            if rand01(x, y, 77) < catch {
                let warm = (catch * (0.5 + 0.7 * rand01(x, y, 72)) * 4.0).round() / 4.0;
                let colour = mix(rgb(74, 28, 14), rgb(206, 96, 36), warm.min(1.0));
                c.set(x, y, colour, 0.9 * catch.min(1.0));
            }
        }
    }
    c
}

impl Splash {
    pub fn new(ctx: &mut Context<JourneyAction>) -> Self {
        let (sand, lit) = (paint_sand(), paint_lit());
        Self {
            sand: ctx.create_texture_rgba(sand.w, sand.h, sand.px, "splash sand"),
            lit: ctx.create_texture_rgba(lit.w, lit.h, lit.px, "splash lit sand"),
            says: Self::words().map(|lines| lines.map(|l| Cast::word(&l))),
            bare: crate::bare(),
        }
    }

    //? JOURNEY_SAYS=a/b/c/d pours other lines, for films (tools/teaser).
    fn words() -> [[String; 2]; 2] {
        let mut words = SAYS.map(|lines| lines.map(String::from));
        if let Ok(other) = std::env::var("JOURNEY_SAYS") {
            for (line, new) in words.iter_mut().flatten().zip(other.split('/')) {
                *line = new.into();
            }
        }
        words
    }

    //? Draw whichever is up `t` seconds after the first came, its top left at `camera`.
    pub fn draw(&self, ctx: &mut Context<JourneyAction>, font: &Font, camera: Vec2, t: f32) {
        let (says, t) = if t < EACH {
            (&self.says[0], t)
        } else {
            (&self.says[1], t - EACH)
        };
        let size = Vec2::new(W as f32, H as f32);
        ctx.draw_sprite_from_sheet_layer(
            RenderLayer::Effects,
            camera,
            size,
            [1.0, 1.0, 1.0, 1.0],
            Rect::new(0.0, 0.0, size.x, size.y),
            false,
            self.sand,
        );
        let whole = says[0].wide + says[1].wide;
        let mut run = 0.0;
        for (i, cast) in says.iter().enumerate() {
            let middle = camera + MIDDLE + Vec2::new(0.0, APART * (2.0 * i as f32 - 1.0));
            //* Seconds since the metal came to a place; below 0 before it.
            let since = |x: f32| t - POUR - RUNS * (run + x) / whole;
            self.line(ctx, cast, (camera, middle), since);
            run += cast.wide;
        }

        let text = if self.bare {
            ""
        } else {
            "MADE WITH JOURNEY ENGINE"
        };
        let at = Vec2::new(MIDDLE.x - Font::width(text, 1.0) / 2.0, H as f32 - 22.0);
        font.draw(ctx, text, (camera + at).round(), 1.0, rgb(112, 80, 50), 1.0);

        //? Up out of the dark and back into it.
        let up = (t / FADE).min((EACH - t) / FADE).clamp(0.0, 1.0);
        ctx.draw_rect_layer(
            RenderLayer::Overlay,
            camera,
            size,
            [0.0, 0.0, 0.0, 1.0 - up],
        );
    }

    fn line(
        &self,
        ctx: &mut Context<JourneyAction>,
        cast: &Cast,
        (camera, middle): (Vec2, Vec2),
        since: impl Fn(f32) -> f32,
    ) {
        let origin = cast.origin(middle);
        //? Its light on the sand goes a little ahead of it, and past the ends of the line.
        const STRIP: f32 = 4.0;
        const AHEAD: f32 = 0.11;
        let size = Vec2::new(STRIP, H as f32);
        for i in 0..(W as f32 / STRIP) as i32 {
            let left = i as f32 * STRIP;
            let x = camera.x + left + STRIP / 2.0 - origin.x;
            let inside = x.clamp(0.0, cast.wide);
            let (s, off) = (since(inside), (x - inside) / 100.0);
            let come = ((s + AHEAD) / AHEAD).clamp(0.0, 1.0);
            let a = come * come * (-1.5 * s.max(0.0)).exp() * (1.0 - off * off).max(0.0).powi(4);
            if a > 0.01 {
                ctx.draw_sprite_from_sheet_layer(
                    RenderLayer::Effects,
                    Vec2::new(camera.x + left, middle.y - size.y / 2.0),
                    size,
                    [1.0, 1.0, 1.0, a],
                    Rect::new(left, 0.0, size.x, size.y),
                    false,
                    self.lit,
                );
            }
        }
        let light = |dx: f32| 0.50 - 0.10 * (dx / 220.0).powi(2);
        cast.draw(ctx, origin, 1.0, (|_| 0.0, light), |x, y| {
            //* The front of it is not straight.
            let ragged = (rand01(x / 3, y / 3, 75) - 0.5) * 5.0;
            let s = since(x as f32 + ragged);
            (s >= 0.0).then(|| Heat {
                glow: 0.14 + 0.86 * (-1.9 * s).exp(),
                molten: (1.15 - s * 1.7).clamp(0.0, 1.0),
            })
        });

        //? Sparks off the front of it as it runs.
        for i in 0..60 {
            let r = |k: u32| rand01(i, k as i32, 76 + cast.wide as u32);
            let from = cast.wide * r(0);
            let (age, life) = (since(from), 0.35 + 0.55 * r(1));
            if !(0.0..life).contains(&age) {
                continue;
            }
            let speed = Vec2::new(40.0 + (r(2) - 0.5) * 120.0, -50.0 - 120.0 * r(3));
            let drag = (1.0 - (-2.5 * age).exp()) / 2.5;
            let at = Vec2::new(from, 46.0 + (r(4) - 0.5) * 24.0)
                + speed * drag
                + Vec2::new(0.0, 210.0 * age * age);
            let left = 1.0 - age / life;
            let colour = mix(rgb(220, 70, 24), rgb(255, 232, 170), left);
            let size = Vec2::splat(if left > 0.6 { 2.0 } else { 1.0 });
            let colour = linear(colour, left.sqrt());
            ctx.draw_rect_layer(RenderLayer::Debug, (origin + at).round(), size, colour);
        }
    }
}
