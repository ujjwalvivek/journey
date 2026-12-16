use super::canvas::{Canvas, Rgb, fbm, linear, mix, rand01, rgb, scale, value_noise};
/**--------------------------------------------------------------------------------
 *!  Drawing the pour (pour.rs): a riveted iron ladle on a gantry that leans over its
 *?  own lip, the stream of white metal, and the steam vents. The metal standing in a
 *?  channel is drawn with the pools, in world.rs.
 *--------------------------------------------------------------------------------**/
use super::world::WorldArt;
use crate::input::JourneyAction;
use crate::pour::{Part, Pour, THROW};
use engine::{Context, RenderLayer, Vec2};
use std::sync::OnceLock;

const IRON: Rgb = rgb(58, 56, 62);
const IRON_HI: Rgb = rgb(140, 132, 136);
const IRON_DARK: Rgb = rgb(24, 22, 27);
const RUST: Rgb = rgb(112, 58, 36);
const WHITE_HOT: Rgb = rgb(255, 246, 206);
const YELLOW: Rgb = rgb(255, 206, 104);
const ORANGE: Rgb = rgb(255, 132, 40);

//? The ladle upright: its pouring lip is the top right corner.
const W: i32 = 64;
const H: i32 = 52;
//? How far it leans when it pours.
const LEANS: f32 = 0.95;

pub(super) fn ladle() -> &'static Canvas {
    static PICTURE: OnceLock<Canvas> = OnceLock::new();
    PICTURE.get_or_init(|| {
        let mut c = Canvas::new(W as u32, H as u32);
        for y in 0..H {
            //* Narrower at the foot, a spout drawn out at the top right.
            let left = 6 + y / 8;
            let right = match y {
                0..=4 => W,
                5..=12 => W - (y - 4),
                _ => W - 8 - y / 8,
            };
            for x in left..right {
                let u = (x - left) as f32 / (right - left) as f32;
                let pits = fbm(x as f32 * 0.3, y as f32 * 0.3, 811, 3) - 0.5;
                let mut col = scale(IRON, 1.35 - 0.9 * u + pits * 0.5);
                if pits > 0.12 {
                    col = mix(col, RUST, 0.5);
                }
                let band = (10..15).contains(&y) || (38..43).contains(&y);
                if band {
                    col = scale(IRON, 1.7 - 1.0 * u);
                    if x % 8 == 3 && (y == 12 || y == 40) {
                        col = IRON_HI;
                    }
                }
                if y == 15 || y == 43 || x == right - 1 || y == H - 1 {
                    col = IRON_DARK;
                }
                if x == left || y == 0 {
                    col = IRON_HI;
                }
                c.set(x, y, col, 1.0);
            }
        }
        c
    })
}

fn rect(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, c: Rgb) {
    ctx.draw_rect_layer(RenderLayer::World, at.round(), size, linear(c, 1.0));
}

//? Up to the dark: the chains it hangs by.
fn chain(ctx: &mut Context<JourneyAction>, foot: Vec2, long: f32) {
    let links = (long / 6.0) as i32;
    for k in 0..links {
        let y = foot.y - (k + 1) as f32 * 6.0;
        let fade = 1.0 - 0.6 * k as f32 / links as f32;
        let wide = if k % 2 == 0 { 4.0 } else { 2.0 };
        rect(
            ctx,
            Vec2::new(foot.x - wide / 2.0, y),
            Vec2::new(wide, 6.0),
            scale(IRON, 1.3 * fade),
        );
    }
}

//? The falling metal, two rows at a time: thrown off the lip in an arc, drawn thinner as it
//? falls, never the same width twice, in strands that part and close. Its head and its tail
//? come away in drops.
fn draw_stream(
    ctx: &mut Context<JourneyAction>,
    p: &Pour,
    top: f32,
    bottom: f32,
    time: f32,
    world: &WorldArt,
) {
    const FLOW: f32 = 9.0;
    let landed = p.surface().is_some_and(|y| bottom >= y - 2.0);
    let middle = |y: f32| {
        let down = (y - p.lip.y).max(0.0);
        let arc = THROW * (1.0 - (-down / 26.0).exp());
        let sway = value_noise(y * 0.018 - time * 2.6, 3.0, 841) - 0.5;
        p.lip.x + arc + sway * 9.0 * (down / 120.0).min(1.0)
    };
    let half = |y: f32| {
        let down = (y - p.lip.y).max(0.0);
        let thin = 7.5 - 4.0 * (down / 150.0).min(1.0);
        let lumps = value_noise(y * 0.045 - time * FLOW, 1.0, 842) - 0.45;
        //* Round at the head while it is still falling, and frayed at the tail.
        let head = if landed {
            1.0
        } else {
            ((bottom - y) / 10.0).clamp(0.0, 1.0).sqrt()
        };
        let tail = ((y - top) / 70.0).clamp(0.0, 1.0);
        let torn = if top > p.lip.y + 2.0 {
            let gap = value_noise(y * 0.09 - time * FLOW * 1.6, 8.0, 843);
            (tail * 1.9 - gap).clamp(0.0, 1.0)
        } else {
            1.0
        };
        (thin + lumps * 5.5) * head * torn
    };
    let mut y = top;
    while y < bottom {
        let (x, w) = (middle(y), half(y));
        if w > 0.7 {
            //* Each edge wanders on its own.
            let l = w + (value_noise(y * 0.11 - time * FLOW * 1.4, 21.0, 844) - 0.5) * 3.0;
            let r = w + (value_noise(y * 0.11 - time * FLOW * 1.4, 37.0, 844) - 0.5) * 3.0;
            let (from, to) = ((x - l).round(), (x + r).round());
            let row = |ctx: &mut Context<JourneyAction>, a: f32, b: f32, c: Rgb| {
                let (a, b) = (a.round().max(from), b.round().min(to));
                if b > a {
                    rect(ctx, Vec2::new(a, y), Vec2::new(b - a, 2.0), c);
                }
            };
            row(ctx, from, to, rgb(226, 88, 22));
            row(ctx, from + 1.0, to - 1.0, ORANGE);
            row(ctx, from + 2.0, to - 1.0, YELLOW);
            //* The white heart drifts from side to side; a darker thread runs by it.
            let drift = (value_noise(y * 0.03 - time * FLOW * 0.8, 5.0, 845) - 0.5) * w;
            let heart = w * 0.5;
            row(ctx, x + drift - heart, x + drift + heart, WHITE_HOT);
            if value_noise(y * 0.06 - time * FLOW, 11.0, 846) > 0.58 {
                let at = x - drift * 1.3;
                row(ctx, at, at + 1.0, ORANGE);
            }
        }
        y += 2.0;
    }
    //? Drops that have come away, falling beside it.
    for k in 0..14 {
        let clock = time * (1.5 + 0.6 * rand01(k, 1, 847)) + rand01(k, 2, 847);
        let (t, n) = (clock.fract(), clock as i32);
        let y = p.lip.y + 8.0 + 330.0 * t * t;
        if y < top || y > bottom {
            continue;
        }
        let side = (rand01(k, n, 848) - 0.5) * 2.0;
        let x = middle(y) + side.signum() * 5.0 + side * 16.0 * t;
        let tall = if t > 0.5 { 3.0 } else { 2.0 };
        let wide = if rand01(k, n, 849) > 0.6 { 2.0 } else { 1.0 };
        rect(ctx, Vec2::new(x, y), Vec2::new(wide, tall), YELLOW);
    }
    //? Ahead of the head, before it lands.
    if !landed {
        for k in 0..6 {
            let ahead = 4.0 + 22.0 * rand01(k, 3, 847);
            let x = middle(bottom) + (rand01(k, 4, 847) - 0.5) * 12.0;
            let size = if k % 2 == 0 { 2.0 } else { 3.0 };
            rect(ctx, Vec2::new(x, bottom + ahead), Vec2::splat(size), ORANGE);
        }
    } else {
        //? Thrown up where it lands: each bead its own arc, cooling as it goes.
        let x = middle(bottom);
        for k in 0..26 {
            let clock = time * (1.4 + 0.9 * rand01(k, 5, 847)) + rand01(k, 6, 847);
            let (t, n) = (clock.fract(), clock as i32);
            let side = (rand01(k, n, 850) - 0.5) * 2.0;
            let up = (26.0 + 70.0 * rand01(k, n, 851) * (1.0 - side.abs() * 0.5)) * 4.0;
            let rise = up * t * (1.0 - t) * 0.5;
            let at = Vec2::new(x + side * (6.0 + 52.0 * t), bottom + 2.0 - rise);
            let hot = match t {
                t if t < 0.3 => WHITE_HOT,
                t if t < 0.65 => YELLOW,
                _ => ORANGE,
            };
            rect(ctx, at, Vec2::splat(if t < 0.45 { 2.0 } else { 1.0 }), hot);
        }
        let beat = 0.9 + 0.2 * (value_noise(time * 9.0, 0.0, 852) - 0.5);
        world.glow(
            ctx,
            Vec2::new(x, bottom),
            84.0 * beat,
            [1.0, 0.6, 0.25, 0.5],
        );
    }
    let mut y = top;
    while y < bottom {
        world.glow(ctx, Vec2::new(middle(y), y), 58.0, [1.0, 0.5, 0.17, 0.17]);
        y += 24.0;
    }
}

pub fn draw(ctx: &mut Context<JourneyAction>, p: &Pour, time: f32, world: &WorldArt) {
    let (cam, screen) = (
        Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y),
        Vec2::new(ctx.screen_width, ctx.screen_height),
    );
    if p.area.max().x < cam.x - 100.0 || p.area.min().x > cam.x + screen.x + 100.0 {
        return;
    }
    let lean = p.lean();
    let eased = lean * lean * (3.0 - 2.0 * lean);
    let shake = if p.part == Part::Tipping {
        (time * 50.0).sin() * 0.008
    } else {
        0.0
    };
    let (sin, cos) = (eased * LEANS + shake).sin_cos();
    //? Turned about its lip, which stays where the stream leaves it.
    let turn = |v: Vec2| p.lip + Vec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos);

    if let Some(s) = p.stream() {
        draw_stream(ctx, p, s.min().y, s.max().y, time, world);
    }

    //? The gantry and the chains, then the ladle in front of them.
    let hinge = turn(Vec2::new(-W as f32 * 0.5, 14.0));
    let heel = turn(Vec2::new(-W as f32 + 8.0, H as f32 - 8.0));
    chain(ctx, hinge, 150.0);
    chain(ctx, heel, 190.0);
    let art = ladle();
    let far = (W + H) as f32;
    for y in -(far as i32)..far as i32 {
        let pixel = |x: i32| {
            let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let v = Vec2::new(d.x * cos + d.y * sin, -d.x * sin + d.y * cos);
            art.get((v.x + W as f32).floor() as i32, v.y.floor() as i32)
                .filter(|(_, a)| *a > 0.0)
                .map(|(c, _)| c)
        };
        let end = far as i32;
        let mut x = -end;
        while x < end {
            let Some(col) = pixel(x) else {
                x += 1;
                continue;
            };
            let from = x;
            while x < end && pixel(x) == Some(col) {
                x += 1;
            }
            rect(
                ctx,
                p.lip.round() + Vec2::new(from as f32, y as f32),
                Vec2::new((x - from) as f32, 1.0),
                col,
            );
        }
    }
    //? Full to the brim, and brighter as it goes over.
    if !matches!(p.part, Part::Draining) {
        let heat = 0.35 + 0.65 * eased;
        for k in 0..11 {
            let at = turn(Vec2::new(-4.0 - k as f32 * 5.0, 0.0));
            rect(
                ctx,
                at - Vec2::new(2.0, 2.0),
                Vec2::new(6.0, 3.0),
                mix(
                    ORANGE,
                    WHITE_HOT,
                    heat * rand01(k, (time * 8.0) as i32, 825),
                ),
            );
        }
        let glow = 0.10 + 0.25 * eased;
        let over = p.lip - Vec2::new(22.0, 4.0);
        world.glow(ctx, over, 62.0, [1.0, 0.5, 0.15, 2.0 * glow]);
    }
    //* The first drips, before the stream.
    if p.part == Part::Tipping {
        for k in 0..5 {
            let t = (p.through * 3.0 + rand01(k, 5, 826)).fract();
            let at = p.lip + Vec2::new(rand01(k, 6, 826) * 6.0 - 3.0, 260.0 * t * t);
            if p.through > 0.25 && at.y < p.area.max().y {
                rect(ctx, at, Vec2::new(2.0, 3.0), YELLOW);
            }
        }
    }
}

//? An iron grate in the floor and the steam standing over it.
pub fn draw_vent(ctx: &mut Context<JourneyAction>, foot: Vec2, time: f32) {
    let off = foot.x - ctx.camera_offset_x;
    if off < -40.0 || off > ctx.screen_width + 40.0 {
        return;
    }
    rect(
        ctx,
        foot - Vec2::new(16.0, 1.0),
        Vec2::new(32.0, 4.0),
        IRON_DARK,
    );
    for k in 0..8 {
        let x = foot.x - 15.0 + k as f32 * 4.0;
        rect(
            ctx,
            Vec2::new(x, foot.y - 1.0),
            Vec2::new(2.0, 3.0),
            IRON_HI,
        );
    }
    //? Rising puffs, fast and narrow at the grate, slowing and spreading as they go: each a
    //? lump of three squares that thins out. They drift together, so it reads as one plume.
    for k in 0..64 {
        let speed = 0.9 + 0.5 * rand01(k, 2, 831);
        let clock = time * speed + rand01(k, 1, 831);
        let (t, n) = (clock.fract(), clock as i32);
        let up = 1.0 - (1.0 - t) * (1.0 - t);
        let wide = 5.0 + 30.0 * up * up;
        let sway = (value_noise(up * 2.2 - time * 1.3, foot.x, 833) - 0.5) * 22.0 * up;
        let x = (rand01(k, n, 832) - 0.5) * wide + sway;
        let size = 3.0 + 9.0 * up + 3.0 * rand01(k, n, 834);
        let a = 0.17 * (1.0 - t).powf(1.4) * (t * 12.0).min(1.0);
        let at = foot + Vec2::new(x, -3.0 - 150.0 * up);
        for (dx, dy, part) in [(0.0, 0.0, 1.0), (0.45, 0.3, 0.7), (-0.4, 0.35, 0.6)] {
            let s = (size * part).round();
            ctx.draw_rect_layer(
                RenderLayer::Effects,
                (at + Vec2::new(dx, dy) * size - Vec2::splat(s / 2.0)).round(),
                Vec2::splat(s),
                [0.80, 0.76, 0.72, a],
            );
        }
    }
}
