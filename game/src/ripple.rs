/**--------------------------------------------------------------------------------
 *!  The long note (step 20): the rod planted, a hum drawn up out of it, and a ring of
 *?  sound let go in front of her. It runs along the floor through walls and workers
 *?  alike; whoever it passes reels, a Warden as if his whole phrase had been answered,
 *?  and fire and flung metal in its way go out. One to a shrine.
 *--------------------------------------------------------------------------------**/
use crate::art::canvas::rand01;
use crate::art::canvas::value_noise;
use crate::art::world::{TUNER_BLUE, WorldArt, bayer};
use crate::input::JourneyAction;
use engine::{Context, RenderLayer, Vec2};

//? How far it goes, how far each tick, and how far above and below her it is felt.
const FAR: f32 = 480.0;
const STEP: f32 = 12.0;
const HIGH: f32 = 110.0;
//? How high the wall of it is drawn.
const TALL: i32 = 176;

#[derive(Debug, Clone)]
pub struct Ripple {
    from: Vec2,
    dir: f32,
    reach: f32,
}

impl Ripple {
    pub fn new(from: Vec2, right: bool) -> Self {
        Self {
            from,
            dir: if right { 1.0 } else { -1.0 },
            reach: 0.0,
        }
    }

    pub fn dir(&self) -> f32 {
        self.dir
    }

    //? One tick. False once it has died away.
    pub fn step(&mut self) -> bool {
        self.reach += STEP;
        self.reach < FAR
    }

    //? Whether its front goes over a place this tick.
    pub fn passes(&self, at: Vec2) -> bool {
        let d = at - self.from;
        let ahead = d.x * self.dir;
        //* Who stands right against her is in front of her too.
        let first = self.reach <= STEP && ahead.abs() < 14.0;
        d.y.abs() < HIGH && (first || ahead > self.reach - STEP && ahead <= self.reach)
    }

    //? Whether the front goes over a place however high up it is.
    pub fn crosses(&self, x: f32) -> bool {
        let ahead = (x - self.from.x) * self.dir;
        ahead > self.reach - STEP && ahead <= self.reach
    }

    //? A wall of it, floor to vault, leaning forward at the top, the air behind it still
    //? shivering; dust and grit torn off the floor as it goes.
    pub fn draw(&self, ctx: &mut Context<JourneyAction>, art: Option<&WorldArt>) {
        let left = (1.0 - self.reach / FAR).powf(0.7);
        let [r, g, b] = TUNER_BLUE;
        let floor = self.from.y + 12.0;
        let behind_her = |x: f32| (x - self.from.x) * self.dir < 4.0;
        for (back, wide, bright) in [
            (0.0, 4.0, 1.0),
            (7.0, 3.0, 0.5),
            (17.0, 2.0, 0.34),
            (31.0, 2.0, 0.22),
            (50.0, 1.0, 0.16),
            (74.0, 1.0, 0.10),
        ] {
            for k in 0..TALL / 2 {
                let up = k as f32 * 2.0;
                let t = up / TALL as f32;
                let shiver = (up * 0.19 + self.reach * 0.21 + back).sin() * back * 0.05;
                let x = self.from.x + self.dir * (self.reach - back - 26.0 * t * t + shiver);
                if behind_her(x) {
                    continue;
                }
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    Vec2::new(x, floor - up - 2.0).round(),
                    Vec2::new(wide, 2.0),
                    [r, g, b, bright * left * (1.0 - t * t)],
                );
            }
        }
        for i in 0..70 {
            let (one, two) = (rand01(i, 3, 77), rand01(i, 4, 77));
            let back = one * one * 110.0;
            let x = self.from.x + self.dir * (self.reach - back);
            if behind_her(x) {
                continue;
            }
            //* Thrown up by the front, and coming down behind it.
            let t = back / 110.0;
            let high = (30.0 + 46.0 * two) * 4.0 * t * (1.0 - t) * left;
            let grey = 0.10 + 0.16 * two;
            ctx.draw_rect_layer(
                RenderLayer::Effects,
                Vec2::new(x, floor - 1.0 - high).round(),
                Vec2::splat(if i % 4 == 0 { 2.0 } else { 1.0 }),
                [grey, grey * 0.9, grey * 0.8, (1.0 - t) * left],
            );
        }
        if let Some(art) = art {
            let front = |up: f32| Vec2::new(self.from.x + self.reach * self.dir, floor - up);
            art.glow(ctx, front(20.0), 58.0, [r, g, b, 0.6 * left]);
            art.glow(ctx, front(80.0), 52.0, [r, g, b, 0.3 * left]);
        }
    }
}

//? How long the burst takes to cross the room, in seconds.
pub const BURST: f32 = 0.34;

//? The moment it goes off: light bursting out from the rod in hard pixels, its front torn
//? and uneven, white, and breaking up into blue behind until nothing is left of it. `most`
//? thins it out for who wants less of it.
pub fn draw_burst(
    ctx: &mut Context<JourneyAction>,
    camera: Vec2,
    size: Vec2,
    from: Vec2,
    t: f32,
    most: f32,
) {
    const CELL: f32 = 3.0;
    const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    const PALE: [f32; 4] = [0.48, 0.74, 1.0, 1.0];
    const BLUE: [f32; 4] = [0.12, 0.30, 0.74, 1.0];
    const DEEP: [f32; 4] = [0.03, 0.08, 0.28, 1.0];
    let k = t / BURST;
    if k >= 1.0 {
        return;
    }
    //* Off like a shot, then slowing.
    let front = 30.0 + 640.0 * (1.0 - (1.0 - k).powi(2));
    let deep = 60.0 + 170.0 * (1.0 - k);
    let (cols, rows) = ((size.x / CELL) as i32 + 3, (size.y / CELL) as i32 + 3);
    let corner = (camera / CELL).floor() - 1.0;
    for j in 0..rows {
        let mut run: Option<(i32, [f32; 4])> = None;
        for i in 0..=cols {
            let (cx, cy) = (corner.x as i32 + i, corner.y as i32 + j);
            let d = Vec2::new(cx as f32 + 0.5, cy as f32 + 0.5) * CELL - from;
            let far = d.length();
            //* Long tongues and short ones round it, a different ring of them as it goes.
            let angle = d.y.atan2(d.x) * 5.0;
            let torn = value_noise(angle + 40.0, t * 9.0, 101) * 0.6
                + value_noise(angle * 3.1 + 90.0, t * 14.0, 103) * 0.4;
            let edge = front * (0.66 + 0.52 * torn);
            let behind = (edge - far) / deep;
            let light = if behind < 0.0 {
                //* Sparks ahead of it.
                0.16 + behind * 1.6
            } else {
                1.15 - behind
            } * most
                * (1.0 - k * k * 0.7);
            let here = (i < cols && light > bayer(cx, cy)).then_some(match light {
                l if l > 0.97 => WHITE,
                l if l > 0.66 => PALE,
                l if l > 0.32 => BLUE,
                _ => DEEP,
            });
            if run.map(|r| r.1) == here {
                continue;
            }
            if let Some((start, colour)) = run {
                ctx.draw_rect_layer(
                    RenderLayer::Effects,
                    Vec2::new((corner.x + start as f32) * CELL, cy as f32 * CELL),
                    Vec2::new((i - start) as f32 * CELL, CELL),
                    colour,
                );
            }
            run = here.map(|c| (i, c));
        }
    }
}

//? The hum drawn up out of the floor, `t` 0 to 1: grit and stones come loose and rise,
//? light runs in along the floor and down out of the air to the rod, and a thread of it
//? stands up from the fork. Full, all of it hangs where it is and shakes.
pub fn draw_gathering(
    ctx: &mut Context<JourneyAction>,
    foot: Vec2,
    t: f32,
    time: f32,
    art: Option<&WorldArt>,
) {
    let [r, g, b] = TUNER_BLUE;
    let full = t >= 1.0;
    let shake = |seed: f32, much: f32| (time * 70.0 + seed * 37.0).sin() * much;
    let light = |ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, a: f32| {
        ctx.draw_rect_additive_layer(RenderLayer::Effects, at.round(), size, [r, g, b, a]);
    };
    //? Stones.
    for i in 0..34 {
        let (one, two, three) = (rand01(i, 1, 91), rand01(i, 2, 91), rand01(i, 3, 91));
        let begins = three * 0.6;
        let k = ((t - begins) / (1.0 - begins)).clamp(0.0, 1.0);
        if k <= 0.0 {
            continue;
        }
        let x = foot.x + (one - 0.5) * 190.0;
        let y = foot.y - 1.0 - k * k * (14.0 + 62.0 * two);
        let jitter = shake(one, 0.4 + 1.1 * t);
        let size = if i % 5 == 0 {
            3.0
        } else {
            1.0 + f32::from(i % 2 == 0)
        };
        let grey = 0.07 + 0.13 * two;
        ctx.draw_rect_layer(
            RenderLayer::Effects,
            Vec2::new(x + jitter, y).round(),
            Vec2::splat(size),
            [grey, grey * 0.94, grey, 1.0],
        );
        //* Lit from her side.
        let toward = if x > foot.x { 0.0 } else { size - 1.0 };
        let lit = Vec2::new(x + jitter + toward, y);
        light(ctx, lit, Vec2::new(1.0, size), 0.7 * t);
    }
    //? Streaks falling in to the rod from all round, faster as it fills.
    let quick = 0.9 + 3.4 * t * t;
    for i in 0..22 {
        let (one, two) = (rand01(i, 5, 93), rand01(i, 6, 93));
        let p = if full {
            one
        } else {
            (time * quick + one).fract()
        };
        let angle = -std::f32::consts::PI * (0.04 + 0.92 * two);
        let dir = Vec2::new(angle.cos(), angle.sin());
        let far = 22.0 + 118.0 * (1.0 - p * p) * (0.55 + 0.45 * t);
        let long = 3 + (9.0 * t * p) as i32;
        for s in 0..long {
            let at = foot - Vec2::new(0.0, 6.0) + dir * (far + s as f32);
            let a = p * (0.22 + 0.7 * t) * (1.0 - s as f32 / long as f32);
            light(ctx, at, Vec2::ONE, a);
        }
    }
    //? Light in the cracks of the floor, out both ways.
    let out = 12.0 + 92.0 * t * t;
    for i in 0..out as i32 {
        for side in [-1.0, 1.0] {
            let d = i as f32;
            let jag = (rand01(i / 4, side as i32, 95) * 3.0).floor();
            let a = (1.0 - d / out) * (0.25 + 0.75 * t);
            light(ctx, foot + Vec2::new(side * d, jag), Vec2::ONE, a);
        }
    }
    //? And the thread.
    let high = 24.0 + 150.0 * t * t * t;
    let wide = if full { 3.0 } else { 1.0 + (t * 1.6).floor() };
    for i in 0..(high / 2.0) as i32 {
        let up = i as f32 * 2.0;
        let sway = shake(up * 0.02, 0.8 * t);
        let at = foot - Vec2::new((wide / 2.0).floor() - sway, up + 2.0);
        light(
            ctx,
            at,
            Vec2::new(wide, 2.0),
            (1.0 - up / high) * (0.15 + 0.75 * t),
        );
    }
    if let Some(art) = art {
        let beat = if full {
            0.12 * (time * 60.0).sin()
        } else {
            0.0
        };
        let at = foot - Vec2::new(0.0, 8.0);
        art.glow(
            ctx,
            at,
            22.0 + 40.0 * t,
            [r, g, b, 0.10 + 0.55 * t * t + beat],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passed(right: bool, at: Vec2) -> usize {
        let mut r = Ripple::new(Vec2::ZERO, right);
        let mut n = 0;
        loop {
            let more = r.step();
            n += usize::from(r.passes(at));
            if !more {
                return n;
            }
        }
    }

    #[test]
    fn it_passes_everyone_in_front_once_and_nobody_behind() {
        for x in [3.0, 40.0, 163.0, 440.0] {
            assert_eq!(passed(true, Vec2::new(x, 10.0)), 1, "{x}");
            assert_eq!(passed(false, Vec2::new(-x, 10.0)), 1, "{x}");
        }
        assert_eq!(passed(true, Vec2::new(-40.0, 0.0)), 0);
        assert_eq!(passed(true, Vec2::new(600.0, 0.0)), 0);
        assert_eq!(passed(true, Vec2::new(60.0, 130.0)), 0);
    }
}
