/**--------------------------------------------------------------------------------
 *!  Chains hanging in the depth of the tower, behind the play space.
 *?  Each hangs from the top of the back wall and carries something on its end: a
 *?  hook, a pulley block, a small bell, a counterweight. They are ropes (rope.rs)
 *?  moved by the draught in the tower, so the background is never quite still.
 *?  They live in the back layer's coordinates and scroll with its parallax; where
 *?  the play space has a wall or floor in front, they are hidden behind it.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Rgb, linear, mix, rand01, rgb, scale};
use crate::input::JourneyAction;
use crate::rope::Rope;
use engine::{Context, RenderLayer, Vec2};

const IRON: Rgb = rgb(52, 50, 56);
const BRONZE: Rgb = rgb(150, 104, 54);
const BACK_FOG: Rgb = rgb(34, 38, 54);
const WARM_HAZE: Rgb = rgb(96, 48, 30);

#[derive(Debug, Clone, Copy)]
enum End {
    Hook,
    Pulley,
    Bell,
    Weight,
}

struct Hanging {
    bolt: Vec2,
    rope: Rope,
    end: End,
    phase: f32,
}

pub struct Hangings {
    items: Vec<Hanging>,
    parallax: f32,
    back_h: f32,
}

impl Hangings {
    //? Spread over a back layer `back_w` x `back_h` (pixels), one every 150 or so.
    pub fn new(back_w: f32, back_h: f32, parallax: f32, seed: u32) -> Self {
        let count = (back_w / 150.0) as i32;
        let items = (0..count)
            .map(|i| {
                let r = |k: i32| rand01(i, k, seed.wrapping_add(5));
                let x = ((i as f32 + 0.2 + 0.6 * r(0)) / count as f32 * back_w).round();
                let len = 70.0 + r(1) * 240.0;
                let end = match (r(2) * 4.0) as i32 {
                    0 => End::Hook,
                    1 => End::Pulley,
                    2 => End::Bell,
                    _ => End::Weight,
                };
                let weight = match end {
                    End::Hook => 2.0,
                    End::Pulley => 4.0,
                    End::Bell | End::Weight => 8.0,
                };
                let bolt = Vec2::new(x, 0.0);
                Hanging {
                    bolt,
                    rope: Rope::hanging(bolt, len, 5.0, weight),
                    end,
                    phase: r(3) * 40.0,
                }
            })
            .collect();
        Self {
            items,
            parallax,
            back_h,
        }
    }

    //? The draught: slow gusts, different for each chain.
    pub fn step(&mut self, dt: f32, gravity: f32, time: f32) {
        for h in &mut self.items {
            let gust = (time * 0.45 + h.phase).sin() + 0.5 * (time * 1.3 + h.phase * 1.7).sin();
            let force = Vec2::new(gust * 35.0, 0.0);
            h.rope.step(dt, gravity, force, h.bolt, None);
        }
    }

    //? Everything back there shaken at once, `dir` the way it came.
    pub fn shake(&mut self, dt: f32, gravity: f32, dir: f32) {
        for h in &mut self.items {
            let force = Vec2::new(dir * 2600.0, -500.0);
            h.rope.step(dt, gravity, force, h.bolt, None);
        }
    }

    //? Draw with the back layer's scroll. `solid` says whether a world point is behind a
    //? wall or floor of the play space.
    pub fn draw(
        &self,
        ctx: &mut Context<JourneyAction>,
        camera: Vec2,
        top: f32,
        solid: &dyn Fn(Vec2) -> bool,
    ) {
        let f = 1.0 - self.parallax;
        let origin = Vec2::new(camera.x * f, top + (camera.y - top) * f);
        let tone = |c: Rgb, y: f32| {
            let depth = (y / self.back_h).clamp(0.0, 1.0);
            let c = mix(c, BACK_FOG, 0.3 * (1.0 - depth));
            mix(c, WARM_HAZE, depth * depth * 0.25)
        };
        let px = |ctx: &mut Context<JourneyAction>, p: Vec2, c: Rgb| {
            let w = (origin + p).round();
            if !solid(w) {
                ctx.draw_rect_layer(RenderLayer::World, w, Vec2::ONE, linear(tone(c, p.y), 1.0));
            }
        };
        for h in &self.items {
            for (k, seg) in h.rope.points.windows(2).enumerate() {
                let (a, b) = (seg[0], seg[1]);
                let lit = if k % 2 == 0 { 1.3 } else { 0.8 };
                let steps = (b - a).length().ceil().max(1.0) as i32;
                for s in 0..steps {
                    px(
                        ctx,
                        a + (b - a) * (s as f32 / steps as f32),
                        scale(IRON, lit),
                    );
                }
                if k % 2 == 1 {
                    let m = (a + b) / 2.0;
                    px(ctx, m + Vec2::new(1.0, 0.0), scale(IRON, 0.55));
                    px(ctx, m - Vec2::new(1.0, 0.0), scale(IRON, 0.55));
                }
            }
            //? What hangs on the end, turned with the last link.
            let n = h.rope.points.len();
            let end = h.rope.end();
            let down = (end - h.rope.points[n.saturating_sub(2)]).normalize_or(Vec2::Y);
            let side = Vec2::new(down.y, -down.x);
            let at = |x: f32, y: f32| end + side * x + down * y;
            match h.end {
                End::Hook => {
                    //? A ring, a shank, and the hook curling up.
                    for t in 0..9 {
                        px(ctx, at(0.0, t as f32), scale(IRON, 1.4));
                    }
                    for k in 0..10 {
                        let a = k as f32 / 9.0 * std::f32::consts::PI;
                        px(
                            ctx,
                            at(-2.5 + 2.5 * a.cos(), 9.0 + 2.5 * a.sin()),
                            scale(IRON, 1.6),
                        );
                    }
                    px(ctx, at(-5.0, 7.0), scale(IRON, 1.6));
                }
                End::Pulley => {
                    for y in 0..8 {
                        for x in -3i32..=3 {
                            let edge = x.abs() == 3 || y == 0 || y == 7;
                            px(
                                ctx,
                                at(x as f32, y as f32 + 1.0),
                                scale(IRON, if edge { 0.7 } else { 1.2 }),
                            );
                        }
                    }
                    for k in 0..12 {
                        let a = k as f32 / 12.0 * std::f32::consts::TAU;
                        px(
                            ctx,
                            at(2.0 * a.cos(), 5.0 + 2.0 * a.sin()),
                            scale(IRON, 1.9),
                        );
                    }
                    //? The rope through it, running off to one side.
                    for y in 0..14 {
                        px(ctx, at(4.0, 4.0 + y as f32), rgb(110, 92, 70));
                    }
                }
                End::Bell => {
                    for y in 0..11 {
                        let t = y as f32 / 10.0;
                        let half = 2.0 + 1.0 * t + 3.0 * t.powi(4);
                        let hw = half.round() as i32;
                        for x in -hw..=hw {
                            let lit = if x < 0 { 1.15 } else { 0.8 };
                            let edge = x.abs() == hw || y == 10;
                            let c = if edge {
                                scale(BRONZE, 0.5)
                            } else {
                                scale(BRONZE, lit)
                            };
                            px(ctx, at(x as f32, y as f32 + 1.0), c);
                        }
                    }
                }
                End::Weight => {
                    for y in 0..9 {
                        let hw: i32 = if y < 2 { 2 } else { 4 };
                        for x in -hw..=hw {
                            let c = if x == -hw + 1 {
                                1.5
                            } else if x.abs() == hw {
                                0.6
                            } else {
                                1.0
                            };
                            px(ctx, at(x as f32, y as f32 + 1.0), scale(IRON, c));
                        }
                    }
                }
            }
        }
    }
}
