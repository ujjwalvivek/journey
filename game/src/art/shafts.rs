/**--------------------------------------------------------------------------------
 *!  The chain shafts (step 12, LEVELS.md floor 3): no building any more, a drop cut
 *?  through raw rock, open on every side and lit only from below.
 *?  Far off, smoke over the furnaces with the other shafts standing in it. Nearer, black
 *?  against that: pillars of rock left by the cutting, iron gantries between them, and
 *?  chains as thick as she is tall. Nothing here is brick or lamplight; that is the hall.
 *?  Painted once into the same layers as the other floors (world.rs).
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, Steps, fbm, hash, mix, rand01, rgb, scale, value_noise};
use super::world::ramp;

const ROCK: Rgb = rgb(58, 54, 60);
const IRON: Rgb = rgb(40, 38, 44);
const EMBER: Rgb = rgb(255, 88, 34);

//? The smoke from the dark overhead to the fires underneath.
const SMOKE: [Rgb; 9] = [
    rgb(12, 11, 15),
    rgb(20, 17, 23),
    rgb(33, 23, 30),
    rgb(54, 28, 34),
    rgb(86, 34, 34),
    rgb(126, 44, 32),
    rgb(170, 62, 30),
    rgb(214, 92, 36),
    rgb(246, 140, 58),
];

//? The air up where no fire reaches: stale, the grey-green of old stone.
const COLD: [Rgb; 5] = [
    rgb(10, 11, 13),
    rgb(17, 19, 21),
    rgb(27, 30, 31),
    rgb(40, 43, 42),
    rgb(56, 58, 54),
];
const BRICK: Rgb = rgb(92, 62, 48);
const TIMBER: Rgb = rgb(84, 60, 40);

//? How much of the foundry's own building is left at a depth of `y` pixels from the top of
//? the floor (1 all of it, 0 bare rock), `x` breaking it up unevenly.
pub(super) fn built(x: f32, y: f32, s: u32) -> f32 {
    let ragged = fbm(x * 0.013, y * 0.016, s + 61, 4) - 0.5;
    let bite = value_noise(x * 0.11, y * 0.13, s + 62) - 0.5;
    ((BUILT_TO - y) / 150.0 + ragged * 2.6 + bite * 0.7).clamp(0.0, 1.0)
}
const BUILT_TO: f32 = 420.0;
const LINED_TO: f32 = 350.0;

//? Coursed brick, the hall's, gone cold and grey with damp.
pub(super) fn old_brick(x: i32, y: i32, s: u32) -> Rgb {
    let row = y.div_euclid(6);
    let off = if row % 2 == 0 { 0 } else { 7 };
    let (ix, iy) = ((x + off).rem_euclid(14), y.rem_euclid(6));
    if ix == 0 || iy == 0 {
        return rgb(34, 28, 26);
    }
    let k = 0.72 + 0.34 * rand01((x + off).div_euclid(14), row, s + 63);
    let grain = fbm(x as f32 * 0.3, y as f32 * 0.3, s + 64, 2) * 0.2 - 0.1;
    let lit = if iy == 1 { 1.12 } else { 1.0 };
    mix(scale(BRICK, (k + grain) * lit), rgb(84, 80, 78), 0.22)
}

//? Rough stone as cracked blocks of no two sizes: how near a crack a point is (0 on it),
//? and which block it belongs to.
pub(super) fn cracked(x: f32, y: f32, size: f32, s: u32) -> (f32, u32) {
    let (gx, gy) = ((x / size).floor() as i32, (y / size).floor() as i32);
    let (mut first, mut second, mut block) = (f32::MAX, f32::MAX, 0);
    for cy in gy - 1..=gy + 1 {
        for cx in gx - 1..=gx + 1 {
            let px = (cx as f32 + 0.15 + 0.7 * rand01(cx, cy, s)) * size;
            let py = (cy as f32 + 0.15 + 0.7 * rand01(cx, cy, s + 1)) * size;
            let d = ((x - px) * 0.8).hypot((y - py) * 1.15);
            if d < first {
                second = first;
                first = d;
                block = hash(cx, cy, s + 2);
            } else if d < second {
                second = d;
            }
        }
    }
    (second - first, block)
}

//? Smoke, and the far shafts' edges and chains standing in it.
pub(super) fn paint_far(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(131);
    let (wi, hi) = (c.w as i32, c.h as i32);
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        let deep = y as f32 / hi as f32;
        for x in 0..wi {
            let (fx, fy) = (x as f32, y as f32);
            //* Billows: the noise is bent by more noise, so it curls.
            let bend = fbm(fx * 0.010, fy * 0.014, s + 3, 3) * 70.0;
            let smoke = fbm((fx + bend) * 0.013, (fy - bend) * 0.022, s, 4);
            //* Cold and near black at the top; the fires only tell lower down.
            let mut t = 0.05 + 0.70 * deep.powf(1.7) + (smoke - 0.5) * (0.22 + 0.5 * deep);
            //? Two ranks of rock behind it, each nearer one darker.
            for (rank, apart, wide, dark) in [(0, 148.0, 34.0, 0.17), (1, 226.0, 60.0, 0.34)] {
                let at = fx + rank as f32 * 71.0;
                let n = (at / apart).floor();
                let edge = fbm(fy * 0.02, n * 7.0 + rank as f32, s + 11, 4) * 34.0;
                let half = wide * (0.6 + 0.5 * rand01(n as i32, rank, s + 12)) + edge - 17.0;
                let d = (at - (n + 0.5) * apart).abs();
                if d < half {
                    t = t * (1.0 - dark) - 0.05 * (rank + 1) as f32;
                    //* Fire catches its side.
                    if d > half - 2.5 {
                        t += 0.10 * deep + 0.03;
                    }
                }
            }
            let warm = ramp(&SMOKE, t, x, y);
            let cold = ramp(&COLD, t * 1.9 + 0.12, x, y);
            c.set(
                x,
                y,
                mix(cold, warm, ((deep - 0.16) / 0.40).clamp(0.0, 1.0)),
                1.0,
            );
        }
    }
    //? Chains hanging in the smoke, dozens of them, and what they carry.
    for (i, x) in (9..wi).step_by(29).enumerate() {
        if !st.take() {
            continue;
        }
        let k = i as i32;
        let x = x + (rand01(k, 4, s) * 14.0) as i32;
        let thick = 1 + i32::from(rand01(k, 5, s) > 0.7);
        let mut load = (rand01(k, 6, s) * 90.0) as i32;
        for y in 0..hi {
            if y % 6 < 4 {
                for dx in 0..thick {
                    if let Some((col, _)) = c.get(x + dx, y) {
                        c.set(x + dx, y, scale(col, 0.36), 1.0);
                    }
                }
            }
            if y == load {
                //* A bell in outline, nothing more.
                let size = 5 + (rand01(k, y, s + 7) * 6.0) as i32;
                for dy in 0..size + 3 {
                    let t = dy as f32 / (size + 3) as f32;
                    let half = (size as f32 * (0.34 + 0.16 * t + 0.42 * t.powi(5))).round() as i32;
                    for dx in -half..=half {
                        if let Some((col, _)) = c.get(x + dx, y + dy) {
                            let k = if dx == half || dy == size + 2 {
                                0.62
                            } else {
                                0.26
                            };
                            c.set(x + dx, y + dy, scale(col, k), 1.0);
                        }
                    }
                }
                load = y + size + 46 + (rand01(k, y, s + 8) * 80.0) as i32;
            }
        }
    }
}

//? What stands close behind her, black against the smoke; the rest is left open.
pub(super) fn paint_back(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(132);
    let (wi, hi) = (c.w as i32, c.h as i32);
    const APART: i32 = 430;

    for n in 0..=wi / APART {
        let mid = (n as f32 + 0.5 + 0.34 * (rand01(n, 1, s) - 0.5)) * APART as f32;
        let wide = 52.0 + 44.0 * rand01(n, 2, s);
        for y in 0..hi {
            if !st.take() {
                continue;
            }
            let deep = y as f32 / hi as f32;
            let side = |k: i32| {
                let slow = fbm(y as f32 * 0.009, (n * 2 + k) as f32 * 9.0, s + 3, 3) - 0.5;
                //* Cut by hand: it steps rather than curves.
                let step = value_noise((y / 13) as f32 * 0.9, (n * 2 + k) as f32, s + 4) - 0.5;
                wide + slow * 70.0 + step * 16.0
            };
            let (left, right) = ((mid - side(0)) as i32, (mid + side(1)) as i32);
            for x in left..=right {
                let (crack, block) = cracked(x as f32, y as f32, 25.0, s + 5);
                let facet = 0.72 + 0.4 * (block % 97) as f32 / 97.0;
                let grain = fbm(x as f32 * 0.2, y as f32 * 0.2, s + 6, 2) * 0.2 - 0.1;
                let mut col = scale(ROCK, (facet + grain) * 0.42);
                if crack < 1.3 {
                    col = scale(col, 0.45);
                }
                //* The pillars near the top are still faced with the foundry's brick.
                if built(x as f32, y as f32, s) > 0.5 {
                    col = scale(old_brick(x, y, s), 0.40);
                }
                //* The fires redden its edges, more the lower it goes.
                let edge = (x - left).min(right - x);
                let hot =
                    (1.0 - edge as f32 / 9.0).max(0.0) * (0.60 * (deep - 0.12).max(0.0)).min(0.5);
                col = mix(col, scale(EMBER, 0.62), hot);
                c.set(x, y, mix(col, scale(EMBER, 0.35), 0.16 * deep * deep), 1.0);
            }
        }
    }

    //? Gantries: bare iron lattice from pillar to pillar.
    for row in 0..=hi / 300 {
        for n in 0..=wi / APART {
            if rand01(n, row, s + 20) < 0.45 || !st.take() {
                continue;
            }
            let y = row * 300 + 90 + (rand01(n, row, s + 21) * 120.0) as i32;
            let from = n * APART + APART / 2;
            for x in from..from + APART {
                let mut bar = |dy: i32, k: f32| {
                    if c.get(x, y + dy).is_some_and(|(_, a)| a == 0.0) {
                        c.set(x, y + dy, scale(IRON, k), 1.0);
                    }
                };
                for dy in [0, 1, 2, 20, 21] {
                    bar(dy, if dy == 0 { 0.9 } else { 0.5 });
                }
                bar(22, 1.0);
                let z = (x - from).rem_euclid(36);
                let zig = if z < 18 { z } else { 36 - z };
                for t in 0..2 {
                    bar(2 + zig + t, 0.55);
                }
            }
        }
    }

    //? What is left of the building overhead: timbers across from pillar to pillar, whole at
    //? first, then snapped, then none.
    for k in 0..(wi / 150) {
        if !st.take() {
            continue;
        }
        let y = 30 + (rand01(k, 1, s + 40) * 430.0) as i32;
        let x0 = (rand01(k, 2, s + 40) * wi as f32) as i32;
        let long = 90 + (rand01(k, 3, s + 40) * 190.0) as i32;
        let hang = if y > 170 {
            0.10 + 0.5 * rand01(k, 4, s + 40)
        } else {
            0.0
        };
        for d in 0..long {
            let at = y + (d as f32 * hang) as i32;
            //* The broken end is splintered.
            let left = long - d;
            let thick = if y > 170 && left < 12 {
                2 + (left * 9 / 14)
            } else {
                10
            };
            for t in 0..thick {
                let (px, py) = (x0 + d, at + t);
                if c.get(px, py).is_none() {
                    continue;
                }
                let grain = value_noise(d as f32 * 0.22, t as f32 * 1.4 + k as f32, s + 41) * 0.3;
                let k = if t == 0 { 0.62 } else { 0.30 + grain * 0.6 };
                c.set(px, py, scale(TIMBER, k), 1.0);
            }
        }
    }

    //? The great chains, the whole way down.
    for n in 0..=wi / 350 {
        if !st.take() {
            continue;
        }
        let x = n * 350 + 60 + (rand01(n, 1, s + 30) * 190.0) as i32;
        great_chain(c, x, hi, s + n as u32);
    }
}

//? Links half as long as she is tall, face-on and edge-on by turns, with the fires on
//? their undersides.
fn great_chain(c: &mut Canvas, x: i32, h: i32, s: u32) {
    const LINK: i32 = 38;
    for y in 0..h {
        let (n, ly) = (y.div_euclid(LINK), y.rem_euclid(LINK));
        let deep = y as f32 / h as f32;
        for dx in -13..=13i32 {
            let on = if n % 2 == 0 {
                let (u, v) = (dx as f32 / 13.0, (ly as f32 - 18.5) / 21.5);
                let d = (u.powi(4) + v.powi(4)).powf(0.25);
                (0.58..=1.0).contains(&d)
            } else {
                dx.abs() <= 4
            };
            if !on || c.get(x + dx, y).is_none() {
                continue;
            }
            let wear = fbm(dx as f32 * 0.3, y as f32 * 0.12, s, 2) * 0.4;
            let mut col = scale(IRON, 0.95 - wear);
            if ly > LINK - 7 {
                col = mix(
                    col,
                    scale(EMBER, 0.7),
                    (0.75 * (deep - 0.1).max(0.0)).min(0.6) * (ly - LINK + 7) as f32 / 7.0,
                );
            }
            if dx == 13 || dx == 4 && n % 2 != 0 {
                col = mix(
                    col,
                    scale(EMBER, 0.55),
                    (0.8 * (deep - 0.1).max(0.0)).min(0.5),
                );
            }
            c.set(x + dx, y, col, 1.0);
        }
    }
}

//? The rock she walks on: cracked blocks, ash grey.
pub(super) fn rock(x: i32, y: i32, s: u32, stone: Rgb, joint: Rgb) -> Rgb {
    //* The foundry's brick lines the rock at the top of the shafts, down to a broken edge
    //* that steps by whole bricks: no islands of it, they read as holes.
    let row = y.div_euclid(6);
    let off = if row % 2 == 0 { 0 } else { 7 };
    let brick = (x + off).div_euclid(14) * 14;
    let wave = fbm(brick as f32 * 0.009, 3.0, s + 65, 3) - 0.5;
    let tooth = rand01(brick.div_euclid(14), 5, s + 66) - 0.5;
    let left = LINED_TO + wave * 260.0 + tooth * 26.0 - (row * 6) as f32;
    if left > 0.0 {
        return old_brick(x, y, s);
    }
    if left > -6.0 {
        //* Its broken edge throws a shadow on the rock.
        return joint;
    }
    let (crack, block) = cracked(x as f32, y as f32, 19.0, s);
    let grain = fbm(x as f32 * 0.24, y as f32 * 0.24, s, 3) * 0.26 - 0.13;
    if crack < 1.1 {
        return scale(joint, 0.9 + 0.3 * rand01(x, y, s));
    }
    //* Each block is tilted its own way and catches the light differently.
    let tilt = ((block >> 8) % 100) as f32 / 100.0 - 0.5;
    let lean = value_noise(
        x as f32 * 0.09 + (block % 31) as f32,
        y as f32 * 0.09,
        s + 3,
    ) - 0.5;
    let mut k = 0.86 + 0.26 * (block % 89) as f32 / 89.0 + tilt * lean * 0.8 + grain;
    if crack < 2.4 {
        k *= 1.16;
    }
    scale(stone, k)
}
