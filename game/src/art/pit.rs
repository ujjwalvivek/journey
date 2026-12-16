/**--------------------------------------------------------------------------------
 *!  The founder's pit (step 15, LEVELS.md floor 6): the well the great bell hangs in.
 *?  Older than the foundry over it, and it shows. Round, lined with baked clay and bound
 *?  with iron hoops like a barrel; ring under ring of arched galleries run right round it,
 *?  a few lamps still burning in them, small enough to say how far off they are. Bricks
 *?  have dropped out, the rock shows through where the lining has come down, hoops have
 *?  rusted through and hang, and what ran out of them has run down the wall for years.
 *?  One fall of pale light comes down the middle from where the bell was let in.
 *?  Painted once into the same layers as the other floors (world.rs).
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, add, fbm, hash, mix, rand01, rgb, scale, value_noise};
use super::shafts::cracked;
use super::world::ramp;

const CLAY: Rgb = rgb(150, 92, 58);
const IRON: Rgb = rgb(44, 38, 40);
const RUST: Rgb = rgb(122, 58, 30);
const LIME: Rgb = rgb(176, 160, 138);
const ROCK: Rgb = rgb(62, 52, 50);
const LIGHT: Rgb = rgb(255, 226, 178);
const LAMP: Rgb = rgb(255, 178, 92);
const TIMBER: Rgb = rgb(78, 54, 38);
const DEEP: [Rgb; 6] = [
    rgb(9, 7, 9),
    rgb(17, 12, 13),
    rgb(29, 19, 18),
    rgb(44, 28, 24),
    rgb(62, 39, 31),
    rgb(84, 54, 40),
];

//? How much of the light is left at a point: a shaft that widens and fades going down.
fn shaft(n: f32, deep: f32, y: f32, s: u32) -> f32 {
    let wide = 0.17 + 0.20 * deep;
    let edge = 1.0 - ((n.abs() - wide) / 0.07).clamp(0.0, 1.0);
    let dust = 0.82 + 0.36 * (fbm(n * 6.0, y * 0.008, s + 5, 3) - 0.5);
    edge * edge * dust * (1.0 - deep * 1.10).clamp(0.0, 1.0)
}

const COURSE: f32 = 11.0;
//* A gallery every so many pixels down the wall, and how high one is.
const RING: f32 = 168.0;
const GALLERY: f32 = 62.0;
const ARCHES: f32 = 17.0;

pub(super) fn paint_far(w: u32, h: u32, seed: u32) -> Canvas {
    let s = seed.wrapping_add(211);
    let mut c = Canvas::new(w, h);
    let (wide, high) = (w as f32, h as f32);
    let mut lamps = Vec::new();
    for y in 0..h as i32 {
        let deep = y as f32 / high;
        for x in 0..w as i32 {
            let n = (x as f32 + 0.5) / wide * 2.0 - 1.0;
            let round = (n * 0.97).asin();
            let facing = round.cos();
            //* Seen from the middle of it: courses bow up overhead and down below.
            let bow = (0.42 - deep) * 150.0 * (1.0 - facing);
            let down = y as f32 + bow;
            let ring = (down / RING).floor() as i32;
            let into = down.rem_euclid(RING);
            let fade = 1.0 - 0.70 * deep.powf(1.3);
            let light = shaft(n, deep, y as f32, s);

            //? The wall: courses of clay.
            let row = (down / COURSE).floor() as i32;
            let iy = down.rem_euclid(COURSE);
            let around = round * 20.0 + if row % 2 == 0 { 0.0 } else { 0.5 };
            let col = around.floor() as i32;
            let ix = around.rem_euclid(1.0);
            let joint = iy < 1.3 || ix < 0.05 / facing.max(0.2);
            let mut t = (0.16 + 0.30 * facing) * (0.78 + 0.38 * rand01(col, row, s));
            t += (fbm(x as f32 * 0.05, y as f32 * 0.05, s + 1, 3) - 0.5) * 0.18;
            if joint {
                t *= 0.5;
            } else if iy < 2.4 {
                t += 0.05;
            }
            let mut px = ramp(&DEEP, t * 1.6 * fade, x, y);
            px = mix(px, scale(CLAY, 0.42 * facing * fade), 0.34);

            //? Where the lining has come away: the rock behind it, a broken edge of brick
            //? round that, and bricks gone here and there for some way out.
            let gone = fbm(round * 3.4 + 7.0, down * 0.0105, s + 21, 4)
                + 0.10 * (rand01(col, row, s + 22) - 0.5);
            if gone > 0.645 {
                let (crack, block) = cracked(round * 300.0, down, 17.0, s + 23);
                let k = 0.45 + 0.4 * (block % 89) as f32 / 89.0;
                let k = if crack < 1.2 { k * 0.45 } else { k };
                //* In the shade of the brick over it.
                let edge = ((gone - 0.645) / 0.03).clamp(0.35, 1.0);
                px = scale(ROCK, k * edge * facing * fade * 0.9);
            } else if gone > 0.56 && rand01(col, row, s + 24) < (gone - 0.55) * 6.0 {
                px = if iy > COURSE - 2.5 {
                    scale(CLAY, 0.5 * facing * fade)
                } else {
                    scale(DEEP[1], fade)
                };
            }

            //? What has run down it: lime in pale veils, rust under the iron, soot over all.
            let run = value_noise(round * 34.0, down * 0.006, s + 2);
            let veil = value_noise(round * 9.0, down * 0.004, s + 3);
            if veil > 0.60 {
                let k = ((veil - 0.60) / 0.25).min(1.0) * (0.35 + 0.65 * run);
                px = mix(px, scale(LIME, 0.36 * facing * fade), 0.55 * k);
            }
            let under = (into - GALLERY - 16.0).max(0.0);
            let drip = value_noise(round * 60.0, ring as f32 * 9.0, s + 4);
            if drip > 0.58 && under > 0.0 {
                let long = 90.0 * (drip - 0.5);
                let k = (1.0 - under / long.max(1.0)).max(0.0);
                px = mix(px, scale(RUST, 0.62 * facing * fade), 0.7 * k);
            }
            px = scale(
                px,
                1.0 - 0.45 * (fbm(round * 5.0, down * 0.01, s + 6, 3) - 0.45).max(0.0) * 2.0,
            );

            //? A gallery right round: arches on piers, dark behind, a ledge under them.
            if into < GALLERY {
                let a = round * ARCHES / std::f32::consts::FRAC_PI_2 + 0.5 * (ring % 2) as f32;
                let cell = a.floor() as i32;
                let ax = (a.rem_euclid(1.0) - 0.5).abs() * 2.0;
                let top = 15.0 + 15.0 * (1.0 - (1.0 - (ax / 0.72).min(1.0).powi(2)).sqrt());
                let fallen = rand01(cell, ring, s + 31) < 0.16;
                let open = ax < 0.72 && into > top && into < GALLERY - 8.0;
                if open {
                    //* A back wall, barely there, and the light from the well on its floor.
                    let floor = ((into - (GALLERY - 18.0)) / 10.0).clamp(0.0, 1.0);
                    px = scale(DEEP[2], (0.5 + 0.9 * floor) * facing * fade);
                    if fallen && into > 34.0 + 22.0 * rand01((a * 24.0) as i32, ring, s + 32) {
                        //* Choked with what came down.
                        let (crack, block) = cracked(round * 300.0, down, 9.0, s + 33);
                        let k = 0.4 + 0.5 * (block % 61) as f32 / 61.0;
                        px = scale(
                            CLAY,
                            k * 0.5 * facing * fade * if crack < 1.0 { 0.5 } else { 1.0 },
                        );
                    }
                    let mid = (ax < 0.04 && (into - 34.0).abs() < 0.6)
                        && !fallen
                        && hash(cell, ring, s + 34).is_multiple_of(4);
                    if mid {
                        lamps.push((x, y, facing));
                    }
                } else if ax < 0.80 && into > top - 4.0 && into < GALLERY - 8.0 {
                    px = mix(px, scale(CLAY, 0.72 * facing * fade), 0.6);
                }
                if into > GALLERY - 8.0 {
                    let broken = value_noise(round * 22.0, ring as f32 * 5.0, s + 35) > 0.74;
                    if !broken {
                        let k = if into < GALLERY - 6.0 { 1.25 } else { 0.62 };
                        px = scale(CLAY, k * 0.52 * facing * fade);
                    }
                }
            }

            //? An iron hoop under every gallery, rusted through in places and hanging.
            let sag = {
                let part = round * 5.0 + ring as f32 * 1.7;
                let torn = rand01(part.floor() as i32, ring, s + 41) < 0.22;
                let k = part.rem_euclid(1.0);
                if torn { 26.0 * k * k } else { 0.0 }
            };
            let hoop = into - GALLERY - 8.0 - sag;
            if (0.0..8.0).contains(&hoop) {
                let eaten = fbm(round * 40.0, down * 0.15, s + 42, 3) > 0.66;
                if !eaten {
                    let lit = if hoop < 1.3 {
                        1.9
                    } else if hoop > 6.6 {
                        0.4
                    } else {
                        1.0
                    };
                    let rivet = (round * 30.0).rem_euclid(1.0) < 0.2 && (3.0..5.5).contains(&hoop);
                    let k = lit * if rivet { 1.9 } else { 1.0 };
                    let rust = fbm(round * 14.0, down * 0.05, s + 43, 3);
                    let iron = mix(
                        IRON,
                        scale(RUST, 0.7),
                        ((rust - 0.42) * 3.0).clamp(0.0, 0.85),
                    );
                    px = scale(iron, k * (0.35 + 0.75 * facing) * fade);
                }
            }
            c.set(x, y, mix(px, LIGHT, 0.24 * light), 1.0);
        }
    }
    cracks(&mut c, s);
    for (x, y, facing) in lamps {
        lamplight(&mut c, x, y, 34);
        for dy in -2..=2 {
            for dx in -1..=1 {
                c.set(
                    x + dx,
                    y + dy,
                    scale(mix(LAMP, LIGHT, 0.4), facing.max(0.6)),
                    1.0,
                );
            }
        }
    }
    c
}

//? Long cracks down the lining, where the whole ring has moved.
fn cracks(c: &mut Canvas, s: u32) {
    let (w, h) = (c.w as f32, c.h as f32);
    for k in 0..15 {
        let mut x = rand01(k, 1, s + 51) * w;
        let mut y = rand01(k, 2, s + 51) * h * 0.8;
        let long = 90 + (rand01(k, 3, s + 51) * 170.0) as i32;
        for i in 0..long {
            let left = 1.0 - i as f32 / long as f32;
            x += (value_noise(i as f32 * 0.11, k as f32 * 3.0, s + 52) - 0.5) * 2.6;
            y += 1.0;
            let wide = 1 + i32::from(left > 0.55);
            for dx in 0..wide {
                c.set(x as i32 + dx, y as i32, rgb(10, 7, 8), 1.0);
            }
            if let Some((col, _)) = c.get(x as i32 + wide, y as i32) {
                c.set(x as i32 + wide, y as i32, scale(col, 1.35), 1.0);
            }
        }
    }
}

//? A lamp's light on what is round it.
fn lamplight(c: &mut Canvas, x: i32, y: i32, r: i32) {
    for dy in -r..=r {
        for dx in -r..=r {
            let d = (dx as f32).hypot(dy as f32) / r as f32;
            if d < 1.0
                && let Some((col, a)) = c.get(x + dx, y + dy)
                && a > 0.0
            {
                let k = (1.0 - d).powi(2);
                c.set(
                    x + dx,
                    y + dy,
                    add(scale(col, 1.0 + 1.2 * k), scale(LAMP, 0.22 * k)),
                    a,
                );
            }
        }
    }
}

//? The timbers the bell was lowered from, at the sides, and the chains that did it, each
//? link as tall as she is; the middle is the bell's.
pub(super) fn paint_back(w: u32, h: u32, seed: u32) -> Canvas {
    let s = seed.wrapping_add(212);
    let mut c = Canvas::new(w, h);
    let (wi, hi) = (w as i32, h as i32);
    for (k, at) in [0.205f32, 0.245, 0.655, 0.70].into_iter().enumerate() {
        let k = k as i32;
        let x0 = at * wi as f32;
        let end = hi as f32 * (0.34 + 0.40 * rand01(k, 1, s + 61));
        const LINK: f32 = 34.0;
        for y in 0..end as i32 {
            let sway = 5.0 * (y as f32 * 0.004 + k as f32).sin();
            let n = (y as f32 / LINK).floor() as i32;
            let v = y as f32 - (n as f32 + 0.5) * LINK;
            for dx in -12..=12i32 {
                let u = dx as f32;
                //* Links face-on and edge-on by turns, each running into the next.
                let face = n % 2 == 0;
                let on = if face {
                    let d = (u / 10.0).hypot(v / 21.0);
                    (0.52..1.0).contains(&d)
                } else {
                    u.abs() < 3.5
                };
                if !on {
                    continue;
                }
                let lit = if u < -4.0 || !face && u < -1.0 {
                    1.7
                } else {
                    0.9
                };
                let rust = fbm(u * 0.2, y as f32 * 0.06, s + 62, 3);
                let iron = mix(
                    IRON,
                    scale(RUST, 0.62),
                    ((rust - 0.4) * 3.0).clamp(0.0, 0.9),
                );
                let fade = 1.0 - 0.5 * y as f32 / hi as f32;
                c.set(
                    (x0 + sway) as i32 + dx,
                    y,
                    scale(iron, lit * fade * 0.85),
                    1.0,
                );
            }
        }
    }
    let mut beam = |x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, k: f32| {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let long = dx.hypot(dy);
        let (ux, uy) = (dx / long, dy / long);
        let pad = thick + 1.0;
        for y in (y0.min(y1) - pad) as i32..=(y0.max(y1) + pad) as i32 {
            for x in (x0.min(x1) - pad) as i32..=(x0.max(x1) + pad) as i32 {
                let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
                let (u, v) = (px * ux + py * uy, py * ux - px * uy);
                //* Edges chewed and split with age.
                let bite = 3.5 * (value_noise(u * 0.10, v.signum() * 5.0, s + 8) - 0.55).max(0.0);
                if !(0.0..long).contains(&u) || v.abs() > thick - bite * 2.0 {
                    continue;
                }
                let grain = value_noise(u * 0.05, v * 0.9, s + 3);
                let mut l = k * (0.6 + 0.4 * grain);
                if value_noise(u * 0.018, v * 0.6, s + 9) > 0.78 {
                    l *= 0.45;
                }
                if v.abs() > thick - 1.5 {
                    l *= if v < 0.0 { 1.5 } else { 0.45 };
                }
                let fade = 1.0 - 0.55 * y as f32 / hi as f32;
                c.set(x, y, scale(TIMBER, l * fade), 1.0);
            }
        }
    };
    const LIFT: f32 = 196.0;
    let floors = (hi as f32 / LIFT) as i32 + 1;
    let posts = [0.045f32, 0.15, 0.80, 0.94];
    for k in 0..floors {
        let y = k as f32 * LIFT + 40.0;
        for (n, pair) in posts.chunks(2).enumerate() {
            let (a, b) = (pair[0] * wi as f32, pair[1] * wi as f32);
            //* Braces first, each lift the other way; here and there one has dropped at an end.
            let (from, to) = if k % 2 == 0 { (a, b) } else { (b, a) };
            if hash(k, n as i32, s + 7).is_multiple_of(4) {
                beam(
                    from,
                    y,
                    from + (to - from) * 0.45,
                    y + LIFT * 0.95,
                    5.0,
                    0.62,
                );
            } else {
                beam(from, y, to, y + LIFT, 5.0, 0.62);
            }
            beam(a - 24.0, y, b + 24.0, y, 9.0, 0.95);
        }
    }
    for p in posts {
        let x = p * wi as f32;
        beam(x, 0.0, x, hi as f32, 11.0, 0.85);
    }
    //? Lamps hung from the cross beams, not from every one.
    for k in 0..floors {
        for (n, pair) in posts.chunks(2).enumerate() {
            if hash(k, n as i32, s).is_multiple_of(3) {
                continue;
            }
            let t = 0.3 + 0.4 * rand01(k, n as i32, s + 4);
            let x = ((pair[0] + (pair[1] - pair[0]) * t) * wi as f32) as i32;
            let y = (k as f32 * LIFT) as i32 + 49;
            for d in 0..26 {
                c.set(x, y + d, IRON, 1.0);
            }
            for dy in 0..13 {
                for dx in -5..=5i32 {
                    let frame = dx.abs() == 5 || dy == 0 || dy == 12 || dx == 0 && dy < 3;
                    let col = if frame { IRON } else { mix(LAMP, LIGHT, 0.5) };
                    c.set(x + dx, y + 26 + dy, col, 1.0);
                }
            }
            lamplight(&mut c, x, y + 32, 84);
        }
    }
    c
}

//? The rims and walls she walks by: big clay blocks, none of them whole any more.
pub(super) fn masonry(x: i32, y: i32, s: u32) -> Rgb {
    let s = s + 71;
    const HIGH: i32 = 16;
    const WIDE: i32 = 34;
    let row = y.div_euclid(HIGH);
    let off = (hash(0, row, s) % 17) as i32 + if row % 2 == 0 { 0 } else { WIDE / 2 };
    let (col, ix) = ((x + off).div_euclid(WIDE), (x + off).rem_euclid(WIDE));
    let iy = y.rem_euclid(HIGH);
    let (fx, fy) = (x as f32, y as f32);
    //* Corners knocked off: the joint eats into the block.
    let chip = 3.6 * (value_noise(fx * 0.17, fy * 0.17, s + 1) - 0.45).max(0.0) * 2.0;
    let edge = ix.min(WIDE - 1 - ix).min(iy).min(HIGH - 1 - iy) as f32;
    let tone = 0.74 + 0.36 * rand01(col, row, s + 2);
    let grain = (fbm(fx * 0.18, fy * 0.18, s + 3, 3) - 0.5) * 0.34;
    let mut px = if rand01(col, row, s + 4) < 0.055 {
        //* Gone: a hole, with the far side of it just showing.
        let shade = if iy < 5 || ix < 3 { 0.16 } else { 0.30 };
        scale(CLAY, shade + grain * 0.2)
    } else if edge < chip.max(1.0) {
        rgb(38, 25, 21)
    } else {
        let lit = if edge < chip + 2.0 && iy < HIGH / 2 {
            1.22
        } else {
            1.0
        };
        scale(rgb(118, 80, 58), (tone + grain) * lit)
    };
    //* The face of it spalled away: paler, rough, no joints left.
    let spall = fbm(fx * 0.018, fy * 0.030, s + 5, 4);
    if spall > 0.60 {
        let (crack, block) = cracked(fx, fy, 8.0, s + 6);
        let k = 0.62 + 0.36 * (block % 53) as f32 / 53.0;
        px = scale(rgb(104, 76, 62), if crack < 0.9 { k * 0.6 } else { k });
    } else if spall > 0.585 {
        px = scale(px, 0.45);
    }
    //* Soot, lime and rust, in runs.
    let run = value_noise(fx * 0.09, fy * 0.010, s + 7);
    if run > 0.68 {
        px = mix(px, scale(LIME, 0.62), ((run - 0.68) * 2.2).min(0.42));
    } else if run < 0.24 {
        px = mix(px, scale(RUST, 0.55), ((0.24 - run) * 3.0).min(0.5));
    }
    scale(
        px,
        1.0 - 0.5 * (fbm(fx * 0.008, fy * 0.012, s + 8, 3) - 0.5).max(0.0) * 2.0,
    )
}
