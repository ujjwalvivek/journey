/**--------------------------------------------------------------------------------
 *!  The bell tower at night, behind the credits (LORE.md, the ending).
 *?  One small bell hangs for every worker in the foundry. Those she answered and left
 *?  alive have climbed up, taken their wraps off, and ring theirs; the others hang still.
 *?  A first version: the whole ending is step 16.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, fbm, mix, rand01, rgb, scale};
use super::ringer::{self, Freed};
use super::tuner::{fill_polygon, line, linear, outline};
use crate::input::JourneyAction;
use engine::{Context, Rect, RenderLayer, Vec2};

const W: u32 = 640;
const H: u32 = 360;
const BEAM_Y: f32 = 196.0;
const FLOOR_Y: f32 = 322.0;
//? Seconds between one bell and the next, and the pause before they go round again.
const RING_GAP: f32 = 0.6;
const ROUND_PAUSE: f32 = 1.8;
//? Before the first bell.
const LEAD_IN: f32 = 1.2;
//? The tune they ring, in the floor's scale; Wardens ring the two lowest.
const TUNE: [u8; 8] = [4, 2, 5, 3, 6, 4, 3, 2];

const BRONZE: Rgb = rgb(150, 104, 54);
const BRONZE_HI: Rgb = rgb(226, 176, 102);
const BRONZE_DARK: Rgb = rgb(84, 54, 30);
const ROPE: Rgb = rgb(120, 98, 70);

//? One worker's place in the tower.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub warden: bool,
    pub came: bool,
}

pub struct Tower {
    places: Vec<Place>,
    picture: usize,
    glow: usize,
    time: f32,
}

impl Tower {
    pub fn new(ctx: &mut Context<JourneyAction>, places: Vec<Place>) -> Self {
        let picture = paint();
        let mut glow = Canvas::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                let d =
                    (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - Vec2::splat(32.0)).length() / 32.0;
                glow.set(x, y, rgb(255, 255, 255), (1.0 - d).max(0.0).powf(2.2));
            }
        }
        Self {
            places,
            picture: ctx.create_texture_rgba(W, H, picture.px, "tower"),
            glow: ctx.create_texture_rgba(64, 64, glow.px, "tower glow"),
            time: 0.0,
        }
    }

    //? Nobody came: nothing sounds up here.
    pub fn is_empty(&self) -> bool {
        !self.places.iter().any(|p| p.came)
    }

    //? Moves the scene on; returns the note of the bell that rings now, if one does.
    pub fn update(&mut self, dt: f32) -> Option<u8> {
        let before = self.time;
        self.time += dt;
        let ringers = self.places.iter().filter(|p| p.came);
        ringers.enumerate().find_map(|(k, p)| {
            let was = since_ring(before, k, self.count());
            let now = since_ring(self.time, k, self.count())?;
            (was.is_none_or(|w| now < w)).then_some(if p.warden {
                (k % 2) as u8
            } else {
                TUNE[k % TUNE.len()]
            })
        })
    }

    fn count(&self) -> usize {
        self.places.iter().filter(|p| p.came).count()
    }

    pub fn draw(&self, ctx: &mut Context<JourneyAction>, camera: Vec2) {
        let size = Vec2::new(W as f32, H as f32);
        ctx.draw_sprite_from_sheet_layer(
            RenderLayer::Effects,
            camera,
            size,
            [1.0; 4],
            Rect::new(0.0, 0.0, size.x, size.y),
            false,
            self.picture,
        );
        draw_cat(ctx, camera + Vec2::new(514.0, 296.0), self.time);
        let n = self.places.len().max(1) as f32;
        let step = (W as f32 - 48.0) / n;
        let count = self.count();
        let mut k = 0;
        for (i, p) in self.places.iter().enumerate() {
            let x = (24.0 + step * (i as f32 + 0.5)).round();
            let since = if p.came {
                k += 1;
                since_ring(self.time, k - 1, count)
            } else {
                None
            };
            let swing = since.map_or(0.0, |t| (t * 9.0).sin() * 0.55 * (-t * 1.1).exp());
            let big = if p.warden { 1.35 } else { 1.0 };
            draw_bell(ctx, camera + Vec2::new(x, BEAM_Y + 8.0), swing, big, p.came);
            //? The rope: down to their hands, or hanging loose.
            let pull = since.map_or(0.0, |t| (1.0 - t / 0.5).max(0.0) * (t / 0.08).min(1.0));
            let end = if p.came {
                FLOOR_Y - ringer::FREED_HANDS * big + pull * 5.0
            } else {
                FLOOR_Y - 18.0
            };
            let top = BEAM_Y + 8.0;
            ctx.draw_rect_layer(
                RenderLayer::Debug,
                camera + Vec2::new(x + 9.0 * big, top),
                Vec2::new(1.0, (end - top).round()),
                linear(scale(ROPE, if p.came { 1.0 } else { 0.4 }), 1.0),
            );
            if !p.came {
                continue;
            }
            //? A lamp at their feet, and a little light on the bell.
            for (at, r, a) in [
                (Vec2::new(x, FLOOR_Y - 14.0), 44.0, 0.30),
                (Vec2::new(x, BEAM_Y + 18.0), 22.0, 0.10 + 0.25 * pull),
            ] {
                ctx.draw_sprite_from_sheet_additive_layer(
                    RenderLayer::Effects,
                    camera + at - Vec2::splat(r),
                    Vec2::splat(r * 2.0),
                    [1.0, 0.62, 0.30, a],
                    Rect::new(0.0, 0.0, 64.0, 64.0),
                    false,
                    self.glow,
                );
            }
            ringer::draw_freed(
                ctx,
                camera + Vec2::new(x, FLOOR_Y),
                &Freed {
                    warden: p.warden,
                    pull,
                    look: i,
                },
            );
        }
    }
}

//? The cat from the furnaces, on the parapet between two posts, looking out at the city.
fn draw_cat(ctx: &mut Context<JourneyAction>, foot: Vec2, time: f32) {
    const FUR: Rgb = rgb(62, 44, 38);
    const RIM: Rgb = rgb(132, 128, 146);
    const SITS: [&str; 13] = [
        "..r..r....",
        "..frrf....",
        "..fffr....",
        "..fffr....",
        "...ffr....",
        "..ffffr...",
        ".ffffffr..",
        ".ffffffr..",
        ".fffffffr.",
        ".fffffffr.",
        ".fffffffr.",
        "..ffffffr.",
        "..ffffffff",
    ];
    let mut put = |x: f32, y: f32, w: f32, c: Rgb| {
        let at = (foot + Vec2::new(x, y)).round();
        ctx.draw_rect_layer(RenderLayer::Debug, at, Vec2::new(w, 1.0), linear(c, 1.0));
    };
    //* An ear turns now and then.
    let ear = (time * 0.6).sin() > 0.93;
    for (y, row) in SITS.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let x = if ear && y == 0 && ch == b'r' && x > 3 {
                x + 1
            } else {
                x
            };
            match ch {
                b'f' => put(x as f32, y as f32 - 13.0, 1.0, FUR),
                b'r' => put(x as f32, y as f32 - 13.0, 1.0, RIM),
                _ => {}
            }
        }
    }
    //* Its tail hangs down the stone and swings a little.
    for i in 0..11 {
        let t = i as f32 / 11.0;
        let x = 9.0 + (time * 1.4 - t * 1.6).sin() * 3.0 * t;
        put(x.round(), i as f32, 2.0, if i > 8 { RIM } else { FUR });
    }
}

//? Seconds since ringer `k` of `count` last rang, `time` into the scene.
fn since_ring(time: f32, k: usize, count: usize) -> Option<f32> {
    let round = count as f32 * RING_GAP + ROUND_PAUSE;
    let t = time - LEAD_IN - k as f32 * RING_GAP;
    (t >= 0.0).then(|| t % round)
}

fn draw_bell(ctx: &mut Context<JourneyAction>, top: Vec2, swing: f32, k: f32, lit: bool) {
    const S: i32 = 36;
    let mut c = Canvas::new(S as u32, S as u32);
    let (sin, cos) = swing.sin_cos();
    let hung = Vec2::new(18.0, 4.0);
    let at = |x: f32, y: f32| hung + Vec2::new(x * cos - y * sin, x * sin + y * cos) * k;
    let half = [(0.0, 2.0), (1.5, 3.0), (6.0, 3.6), (9.0, 5.0), (11.0, 6.5)];
    let mut body: Vec<Vec2> = half.iter().map(|&(y, w)| at(-w, y + 3.0)).collect();
    body.extend(half.iter().rev().map(|&(y, w)| at(w, y + 3.0)));
    let tone = |c: Rgb| scale(c, if lit { 1.0 } else { 0.34 });
    line(&mut c, at(0.0, 0.0), at(0.0, 3.0), 1.2, tone(BRONZE_DARK));
    fill_polygon(&mut c, &body, tone(BRONZE));
    line(&mut c, at(-2.0, 5.0), at(-3.6, 12.0), 1.0, tone(BRONZE_HI));
    line(
        &mut c,
        at(-6.0, 14.0),
        at(6.0, 14.0),
        1.0,
        tone(BRONZE_DARK),
    );
    outline(&mut c);
    ringer::blit(ctx, &c, top - hung, RenderLayer::Debug);
}

//? The night, the city far below, and the belfry: posts, a beam, a parapet, a stone floor.
fn paint() -> Canvas {
    let mut c = Canvas::new(W, H);
    let moon = Vec2::new(566.0, 112.0);
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let (xf, yf) = (x as f32, y as f32);
            let t = (yf / 300.0).clamp(0.0, 1.0);
            let mut col = mix(rgb(8, 10, 22), rgb(34, 38, 62), t * t);
            let cloud = fbm(xf * 0.008, yf * 0.03, 41, 4);
            col = mix(col, rgb(44, 48, 72), ((cloud - 0.5) * 1.6).clamp(0.0, 0.5));
            if rand01(x, y, 5) < 0.0016 * (1.0 - t) + 0.0002 && cloud < 0.55 {
                col = rgb(170, 180, 206);
            }
            let d = (Vec2::new(xf, yf) - moon).length();
            col = mix(col, rgb(150, 166, 200), (0.35 - d / 220.0).clamp(0.0, 0.35));
            if d < 11.0 {
                col = mix(
                    rgb(214, 220, 232),
                    rgb(168, 178, 200),
                    fbm(xf * 0.2, yf * 0.2, 9, 3),
                );
            }
            c.set(x, y, col, 1.0);
        }
    }
    //? The city: roofs in two depths, a few windows still lit.
    for (layer, base, col) in [(0, 262.0, rgb(24, 26, 42)), (1, 280.0, rgb(15, 16, 27))] {
        let mut x = 0;
        while x < W as i32 {
            let r = |s: u32| rand01(x, layer, s);
            let w = 12 + (r(61) * 22.0) as i32;
            let top = (base - r(62) * 34.0) as i32;
            let peak = if r(63) > 0.5 { w / 2 } else { 0 };
            for xx in x..x + w {
                let slope = (xx - x).min(x + w - xx).min(peak);
                for y in top - slope..H as i32 {
                    c.set(xx, y, col, 1.0);
                }
            }
            for yy in (top + 5..296).step_by(7) {
                for xx in (x + 3..x + w - 3).step_by(5) {
                    if rand01(xx, yy, 64) < 0.07 {
                        c.fill_rect(xx, yy, 1, 2, rgb(178, 124, 62), 0.9);
                    }
                }
            }
            x += w;
        }
    }
    //? Parapet and floor, in courses of stone.
    for y in 296..H as i32 {
        for x in 0..W as i32 {
            let floor = y >= FLOOR_Y as i32;
            let (course, width) = if floor { (10, 34) } else { (9, 22) };
            let row = y / course;
            let joint = y % course == 0 || (x + row * width / 2) % width == 0;
            let n = fbm(x as f32 * 0.09, y as f32 * 0.12, 77, 3);
            let mut col = scale(
                if floor {
                    rgb(62, 58, 62)
                } else {
                    rgb(44, 42, 50)
                },
                0.7 + 0.5 * n,
            );
            if joint {
                col = scale(col, 0.6);
            }
            if y == FLOOR_Y as i32 || y == 296 {
                col = rgb(96, 98, 112);
            }
            c.set(x, y, col, 1.0);
        }
    }
    //? Timber: the beam the bells hang from, and its posts with braces.
    let timber = |x: i32, y: i32, along: f32| {
        let n = fbm(along * 0.04, (x + y) as f32 * 0.5, 31, 3);
        scale(rgb(64, 46, 34), 0.6 + 0.7 * n)
    };
    for post in [0, 206, 424, 630] {
        for y in BEAM_Y as i32..FLOOR_Y as i32 {
            for x in post..post + 10 {
                let edge = if x == post + 9 { 0.55 } else { 1.0 };
                c.set(x, y, scale(timber(x, 0, y as f32), edge), 1.0);
            }
        }
        for i in 0..22 {
            for k in 0..4 {
                for x in [post - i + 1, post + 8 + i] {
                    c.set(x, BEAM_Y as i32 + 28 - i + k, timber(k, 0, i as f32), 1.0);
                }
            }
        }
    }
    for y in BEAM_Y as i32 - 4..BEAM_Y as i32 + 8 {
        for x in 0..W as i32 {
            let edge = match y - BEAM_Y as i32 {
                -4 => 1.6,
                7 => 0.5,
                _ => 1.0,
            };
            c.set(x, y, scale(timber(0, y, x as f32), edge), 1.0);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_ringer_rings_once_a_round_in_turn() {
        let (count, dt) = (3, 1.0 / 60.0);
        let round = count as f32 * RING_GAP + ROUND_PAUSE;
        let mut rings = Vec::new();
        for i in 0..((LEAD_IN + round - 0.1) / dt) as i32 {
            let t = i as f32 * dt;
            for k in 0..count {
                let was = since_ring(t, k, count);
                if let Some(now) = since_ring(t + dt, k, count)
                    && was.is_none_or(|w| now < w)
                {
                    rings.push(k);
                }
            }
        }
        assert_eq!(rings, [0, 1, 2]);
    }
}
