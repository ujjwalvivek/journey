/**--------------------------------------------------------------------------------
 *!  The founder's pit (step 15, LEVELS.md floor 6): the well the great bell hangs in.
 *?  Drawn like the floors above it: even blocks, few shapes and large ones, one colour of
 *?  its own (wine red, so that the bell is the only gold). Rings of arches run right round
 *?  the well; lamps burn behind some, and in a few of those somebody has stopped to look.
 *?  Between plain and real, at Vivek's word: the shapes stay clean and the stone has a
 *?  surface. Its age is drawn, not scattered: bricks gone in steps with the rock behind
 *?  them, a gallery fallen in, a hoop parted and hanging, runs under the ledges, cracks.
 *?  Painted once into the same layers as the other floors (world.rs).
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, add, fbm, hash, mix, rand01, rgb, scale, value_noise};
use super::shafts::cracked;
use super::world::ramp;

const IRON: Rgb = rgb(50, 42, 50);
const RUST: Rgb = rgb(150, 70, 38);
const LAMP: Rgb = rgb(255, 186, 96);
const TIMBER: Rgb = rgb(92, 62, 50);
const WINE: [Rgb; 7] = [
    rgb(13, 8, 13),
    rgb(25, 13, 20),
    rgb(41, 20, 28),
    rgb(60, 29, 36),
    rgb(84, 42, 45),
    rgb(116, 62, 56),
    rgb(158, 96, 74),
];
const GLOW: [Rgb; 4] = [
    rgb(120, 58, 36),
    rgb(190, 104, 48),
    rgb(240, 160, 76),
    rgb(255, 214, 140),
];

//* One course of brick, how far apart the galleries are, how high one is, and how many
//* arches there are in a quarter of the ring.
const COURSE: f32 = 12.0;
const RING: f32 = 204.0;
const GALLERY: f32 = 96.0;
const ARCHES: f32 = 8.0;

//? How light the wall is at a point, before its bricks: round, going dark below, and the
//? light coming down the middle of it in two clean steps.
fn light(n: f32, facing: f32, deep: f32) -> f32 {
    let round = 0.15 + 0.31 * facing;
    let fall = 1.0 - 0.62 * deep;
    let wide = 0.15 + 0.17 * deep;
    let left = (1.0 - deep * 1.15).max(0.0);
    let step = if n.abs() < wide {
        0.13
    } else if n.abs() < wide + 0.07 {
        0.06
    } else {
        0.0
    };
    round * fall + step * left
}

//? Whether a brick has dropped out: by whole bricks, a few together.
fn gone(col: i32, row: i32, s: u32) -> bool {
    value_noise(col as f32 * 0.37, row as f32 * 0.31, s + 11) > 0.825
}

pub(super) fn paint_far(w: u32, h: u32, seed: u32) -> Canvas {
    let s = seed.wrapping_add(211);
    let mut c = Canvas::new(w, h);
    let (wide, high) = (w as f32, h as f32);
    for y in 0..h as i32 {
        let deep = y as f32 / high;
        for x in 0..w as i32 {
            let n = (x as f32 + 0.5) / wide * 2.0 - 1.0;
            let round = (n * 0.97).asin();
            let facing = round.cos();
            //* Seen from the middle of it: courses bow up overhead and down below.
            let down = y as f32 + (0.42 - deep) * 150.0 * (1.0 - facing);
            let ring = (down / RING).floor() as i32;
            let into = down.rem_euclid(RING);
            let base = light(n, facing, deep);

            //? Brick, hardly more than its joints.
            let row = (down / COURSE).floor() as i32;
            let iy = down.rem_euclid(COURSE);
            let around = round * 16.0 + if row % 2 == 0 { 0.0 } else { 0.5 };
            let (col, ix) = (around.floor() as i32, around.rem_euclid(1.0));
            let joint = iy < 1.2 || ix < 0.045 / facing.max(0.25);
            let grain = fbm(round * 60.0, down * 0.16, s + 12, 2) - 0.5;
            let smoke = fbm(round * 2.6, down * 0.008, s + 13, 3) - 0.5;
            let mut t = base + 0.085 * (rand01(col, row, s) - 0.5) + 0.07 * grain + 0.16 * smoke;
            //? Buttresses, every fourth pier, from the vault to the bottom.
            let q = round * ARCHES / std::f32::consts::FRAC_PI_2 / 4.0;
            let post = (q.rem_euclid(1.0) - 0.5) * 4.0;
            if gone(col, row, s) && post.abs() > 0.26 {
                //* The rock the well was dug in, under the shade of the brick that is left.
                let (crack, block) = cracked(round * 360.0, down, 15.0, s + 14);
                let k = 0.40 + 0.42 * (block % 71) as f32 / 71.0;
                t = base * if crack < 1.3 { 0.22 } else { k };
                if !gone(col, row - 1, s) && iy < 4.0 {
                    t = base * 0.16;
                } else if !gone(col, row + 1, s) && iy > COURSE - 2.0 {
                    t = base * 1.35;
                }
            } else {
                if joint {
                    t -= 0.065;
                } else if iy < 2.4 {
                    t += 0.03;
                }
                if post.abs() < 0.20 {
                    t += 0.075 - 0.22 * post;
                    if (post + 0.185).abs() < 0.016 {
                        t += 0.10;
                    }
                } else if (0.20..0.27).contains(&post) {
                    t *= 0.55;
                }
                //? What has run down from the ledges: dark, and rust where the iron is.
                let under = into - GALLERY;
                let run = value_noise(round * 52.0, ring as f32 * 9.0, s + 15);
                if run > 0.60 && under > 0.0 {
                    let long = 150.0 * (run - 0.52);
                    t -= 0.10 * (1.0 - under / long).max(0.0);
                }
            }
            let mut px = ramp(&WINE, t, x, y);
            //* Thin, uneven, and narrower the further it has run.
            let drip = value_noise(round * 24.0, ring as f32 * 5.0, s + 16)
                * (0.80 + 0.35 * value_noise(round * 210.0, ring as f32 * 3.0, s + 17));
            let under = into - GALLERY - 20.0;
            if drip > 0.70 && under > 0.0 {
                let left = (1.0 - under / (330.0 * (drip - 0.58))).max(0.0);
                px = mix(px, scale(RUST, 0.3 + 1.6 * base), 0.27 * left);
            }

            if into < GALLERY {
                px = gallery(ring, into, round, base, px, (x, y), s);
            }

            //? The hoop under every gallery. One stretch in it has parted, and its end hangs.
            let part = round * 2.4 + 0.37 * ring as f32;
            let torn = hash(part.floor() as i32, ring, s + 41).is_multiple_of(5);
            let k = part.rem_euclid(1.0);
            let sag = if torn { 44.0 * k * k } else { 0.0 };
            let hoop = into - GALLERY - 12.0 - sag;
            if (0.0..8.0).contains(&hoop) && !(torn && k > 0.82) {
                let lit = if hoop < 1.5 {
                    1.75
                } else if hoop > 6.0 {
                    0.55
                } else {
                    1.0
                };
                let rivet = (round * 24.0).rem_euclid(1.0) < 0.16 && (2.5..5.0).contains(&hoop);
                let k = if rivet { 1.9 } else { lit };
                px = scale(IRON, k * (0.35 + 1.5 * base));
            }
            c.set(x, y, px, 1.0);
        }
    }
    cracks(&mut c, s);
    c
}

//? Long thin cracks down the lining, where the whole ring has moved.
fn cracks(c: &mut Canvas, s: u32) {
    let (w, h) = (c.w as f32, c.h as f32);
    for k in 0..11 {
        let mut x = (k as f32 + rand01(k, 1, s + 51)) / 11.0 * w;
        let mut y = rand01(k, 2, s + 51) * h * 0.8;
        let long = 60 + (rand01(k, 3, s + 51) * 110.0) as i32;
        for i in 0..long {
            x += (value_noise(i as f32 * 0.13, k as f32 * 3.0, s + 52) - 0.5) * 2.8;
            y += 1.0;
            let (px, py) = (x as i32, y as i32);
            let Some((col, _)) = c.get(px, py) else {
                break;
            };
            if col[0] < 150.0 {
                c.set(px, py, scale(col, 0.35), 1.0);
                if let Some((next, _)) = c.get(px + 1, py)
                    && next[0] < 150.0
                {
                    c.set(px + 1, py, scale(next, 1.3), 1.0);
                }
            }
        }
    }
}

//? A gallery right round the well: arches on piers with a ledge under them. Most are dark.
fn gallery(
    ring: i32,
    into: f32,
    round: f32,
    base: f32,
    wall: Rgb,
    (x, y): (i32, i32),
    s: u32,
) -> Rgb {
    let a = round * ARCHES / std::f32::consts::FRAC_PI_2 + 0.5 * (ring % 2) as f32;
    let cell = a.floor() as i32;
    let off = (a.rem_euclid(1.0) - 0.5) * 2.0;
    let sill = GALLERY - 11.0;
    //* Across an arch in the same measure as up it, whatever way it faces.
    let half = 0.66;
    let u = off / half;
    let arch = |u: f32| 22.0 + 24.0 * (1.0 - (1.0 - u.abs().min(1.0).powi(2)).sqrt());
    if into >= sill {
        //* The ledge: lit on top, a step, shade under it.
        let d = into - sill;
        let t = if d < 2.0 {
            base * 1.65
        } else if d < 7.0 {
            base * 1.18
        } else if (a * 9.0).rem_euclid(1.0) < 0.5 {
            //* Dentils under it, one lost here and there.
            let lost = hash((a * 9.0).floor() as i32, ring, s + 33).is_multiple_of(7);
            base * if lost { 0.4 } else { 1.0 }
        } else {
            base * 0.4
        };
        let chipped = value_noise(a * 14.0, ring as f32 * 7.0, s + 34);
        let t = if chipped > 0.80 && d < 7.0 {
            base * 0.5
        } else {
            t
        };
        return ramp(
            &WINE,
            t + 0.05 * (value_noise(a * 40.0, d, s + 35) - 0.5),
            x,
            y,
        );
    }
    let kind = hash(cell, ring, s + 31) % 16;
    let top = if kind == 5 {
        //* Fallen in: the head of it gone, in steps of brick.
        let bite = (value_noise((off * 4.0).floor() * 0.9, cell as f32, s + 32) * 4.0).floor();
        22.0 - 6.0 * bite
    } else {
        arch(u)
    };
    if u.abs() >= 1.0 || into < top {
        //* The stones of the arch, and the pier's lit edge.
        let ringed = kind != 5 && u.abs() < 1.12 && into > arch(u / 1.12) - 5.0 && into > 17.0;
        return if ringed {
            //* Cut stones, and a keystone standing proud of them.
            let key = u.abs() < 0.13 && into < 24.0;
            let seam = ((u * 4.5).rem_euclid(1.0) < 0.10) && !key;
            let inner = into > arch(u / 1.12) - 1.5 && u.abs() < 1.02;
            let k = if key {
                1.75
            } else if seam || inner {
                0.85
            } else {
                1.42
            };
            ramp(&WINE, base * k, x, y)
        } else {
            wall
        };
    }
    if kind == 5 {
        //* What came down lies in it.
        let pile = sill - 8.0 - 22.0 * (1.0 - u * u);
        let step = (pile / 6.0).floor() * 6.0 + 6.0 * ((off * 6.0).floor() % 2.0).abs();
        let t = if into > step {
            base * if into - step < 2.0 { 1.3 } else { 0.8 }
        } else {
            base * 0.22
        };
        return ramp(&WINE, t, x, y);
    }
    if kind % 4 != 1 {
        //* A back wall just to be made out, the thickness of the near pier, the floor of it.
        let row = (into / 9.0).floor();
        let brick = (off * 5.0 + 0.5 * (row % 2.0)).rem_euclid(1.0);
        let wall = if into.rem_euclid(9.0) < 1.0 || brick < 0.08 {
            0.17
        } else {
            0.27
        };
        let side = (u < -0.82 && into > arch(u) + 1.0) as i32 as f32 * 0.42;
        let chain = kind == 3 && (u - 0.2).abs() < 0.045 && into < sill - 26.0 && into % 6.0 < 4.0;
        let k = if into > sill - 5.0 {
            0.55
        } else if chain {
            0.06
        } else {
            wall + side
        };
        return ramp(&WINE, base * k, x, y);
    }

    //? A lamp burning behind it: flat gold, brightest low down, barred by a rail.
    let up = (sill - into) / (sill - 22.0);
    let rail = (sill - 13.0..sill - 11.0).contains(&into)
        || into > sill - 13.0 && (off * 7.0).rem_euclid(1.0) < 0.16;
    let shade = ramp(&WINE, base * 0.30, x, y);
    if rail {
        return shade;
    }
    let from_floor = sill - into;
    let seen = match kind {
        //* Somebody at the rail, head wrapped.
        1 => {
            let d = u - 0.18;
            let body = d.abs() < 0.20 - 0.002 * from_floor && from_floor < 27.0;
            let head = (d / 0.15).hypot((from_floor - 31.0) / 5.0) < 1.0;
            body || head
        }
        //* A bell nobody has taken yet.
        9 => {
            let d = into - 34.0;
            let wide = 0.16 + 0.20 * (d / 22.0).clamp(0.0, 1.0).powi(3);
            (0.0..22.0).contains(&d) && u.abs() < wide || d < 0.0 && u.abs() < 0.03
        }
        _ => false,
    };
    if seen {
        return scale(shade, 0.8);
    }
    let lit = ramp(&GLOW, 0.92 - 0.75 * up - 0.16 * u.abs(), x, y);
    mix(shade, lit, (0.35 + 1.5 * base).min(1.0))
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
                let lit = add(scale(col, 1.0 + 1.2 * k), scale(LAMP, 0.22 * k));
                c.set(x + dx, y + dy, lit, a);
            }
        }
    }
}

//? The timbers the bell was lowered from, at the sides, and the chains that did it, each
//? link as tall as she is. The middle is the bell's.
pub(super) fn paint_back(w: u32, h: u32, seed: u32) -> Canvas {
    let s = seed.wrapping_add(212);
    let mut c = Canvas::new(w, h);
    let (wi, hi) = (w as i32, h as i32);
    let fade = |y: i32| 1.0 - 0.5 * y as f32 / hi as f32;
    for (k, at) in [0.215f32, 0.70].into_iter().enumerate() {
        let x0 = (at * wi as f32) as i32;
        let end = (hi as f32 * (0.42 + 0.22 * k as f32)) as i32;
        const LINK: i32 = 40;
        for y in 0..end {
            let face = y.div_euclid(LINK) % 2 == 0;
            let v = (y.rem_euclid(LINK) - LINK / 2).abs();
            for dx in -11..=11i32 {
                //* Links face-on and edge-on by turns, square-shouldered.
                let on = if face {
                    dx.abs() > 5 || v > LINK / 2 - 7
                } else {
                    dx.abs() < 4
                };
                if !on || face && dx.abs() > 9 && v > LINK / 2 - 3 {
                    continue;
                }
                let lit = if dx < -8 || !face && dx < -1 {
                    1.6
                } else {
                    0.95
                };
                c.set(x0 + dx, y, scale(IRON, lit * fade(y)), 1.0);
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
                if !(0.0..long).contains(&u) || v.abs() > thick {
                    continue;
                }
                //* Three tones and a line of grain.
                let grain = (v + thick * 0.2).abs() < 0.6 && (u * 0.03).fract() < 0.7;
                let l = if v < -thick + 2.0 {
                    1.45
                } else if v > thick - 2.0 {
                    0.5
                } else if grain {
                    0.72
                } else {
                    0.95
                };
                c.set(x, y, scale(TIMBER, l * k * fade(y)), 1.0);
            }
        }
    };
    const LIFT: f32 = 204.0;
    let floors = (hi as f32 / LIFT) as i32 + 1;
    let posts = [0.045f32, 0.15, 0.80, 0.94];
    for k in 0..floors {
        let y = k as f32 * LIFT + 40.0;
        for (n, pair) in posts.chunks(2).enumerate() {
            let (a, b) = (pair[0] * wi as f32, pair[1] * wi as f32);
            let (from, to) = if k % 2 == 0 { (a, b) } else { (b, a) };
            //* Braces, each lift the other way; here and there one has come away at an end.
            if hash(k, n as i32, s + 7).is_multiple_of(4) {
                beam(
                    from,
                    y,
                    from + (to - from) * 0.45,
                    y + LIFT * 0.95,
                    5.0,
                    0.6,
                );
            } else {
                beam(from, y, to, y + LIFT, 5.0, 0.6);
            }
            beam(a - 24.0, y, b + 24.0, y, 9.0, 0.85);
        }
    }
    for p in posts {
        let x = p * wi as f32;
        beam(x, 0.0, x, hi as f32, 11.0, 0.78);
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
                    let col = if frame { IRON } else { GLOW[3] };
                    c.set(x + dx, y + 26 + dy, col, 1.0);
                }
            }
            lamplight(&mut c, x, y + 32, 84);
        }
    }
    c
}

//? The rims and walls she walks by: long even blocks, like the other floors'. Once in a while
//? one is missing, or has lost a corner.
pub(super) fn masonry(x: i32, y: i32, s: u32) -> Rgb {
    const HIGH: i32 = 16;
    const WIDE: i32 = 36;
    let s = s + 71;
    let row = y.div_euclid(HIGH);
    let off = (hash(0, row, s) % 13) as i32 + if row % 2 == 0 { 0 } else { WIDE / 2 };
    let (col, ix) = ((x + off).div_euclid(WIDE), (x + off).rem_euclid(WIDE));
    let iy = y.rem_euclid(HIGH);
    let mortar = rgb(36, 20, 26);
    if ix == 0 || iy == 0 {
        return mortar;
    }
    let kind = hash(col, row, s + 1) % 36;
    if kind == 0 {
        //* Gone: dark, with the light on the sill of it.
        return if iy < HIGH - 2 {
            rgb(24, 13, 19)
        } else {
            rgb(84, 48, 46)
        };
    }
    //* A corner off, cut straight.
    let corner = match kind {
        1 | 2 => ix + iy < 8,
        3 | 4 => WIDE - ix + iy < 8,
        _ => false,
    };
    if corner {
        return mortar;
    }
    let (fx, fy) = (x as f32, y as f32);
    //? Where the face has come off: the small old brick behind it, in a clean-edged hollow.
    //* In steps, half a block at a time: it broke along its joints.
    let off_at = |x: i32, y: i32| {
        let (cx, cy) = (x.div_euclid(WIDE / 2), y.div_euclid(HIGH / 2));
        value_noise(cx as f32 * 0.43, cy as f32 * 0.40, s + 5) > 0.80
    };
    if off_at(x + off, y) {
        if !off_at(x + off, y - 3) || !off_at(x + off - 2, y) {
            return rgb(28, 16, 22);
        }
        let r2 = y.div_euclid(6);
        let x2 = x + if r2 % 2 == 0 { 0 } else { 7 };
        if x2.rem_euclid(14) == 0 || y.rem_euclid(6) == 0 {
            return rgb(42, 23, 28);
        }
        let k = 0.62 + 0.26 * rand01(x2.div_euclid(14), r2, s + 6);
        return scale(rgb(122, 62, 54), k);
    }
    //? Split right through: one thin line, corner to corner.
    if matches!(kind, 5 | 6) {
        let at = 8.0 + 19.0 * iy as f32 / HIGH as f32;
        let at = at + 5.0 * (value_noise(fy * 0.4, col as f32, s + 7) - 0.5);
        let d = ix as f32 - at;
        if (0.0..1.0).contains(&d) {
            return mortar;
        }
    }
    let tone = 0.84 + 0.26 * rand01(col, row, s + 2);
    let lit = if iy == 1 || ix == 1 && iy < HIGH - 2 {
        1.18
    } else if iy == HIGH - 1 {
        0.80
    } else {
        1.0
    };
    //* A tooled face: three flat tones of it, not a haze.
    let face = fbm(fx * 0.13, fy * 0.22, s + 8, 3) - 0.5;
    let face = (face * 7.0).round() / 7.0 * 0.42;
    let mut px = scale(rgb(112, 66, 62), (tone + face) * lit);
    //* Runs of damp from the top down.
    let run = value_noise(fx * 0.11, fy * 0.009, s + 9);
    if run > 0.72 {
        px = scale(px, 0.82);
    } else if run < 0.20 {
        px = mix(px, scale(RUST, 0.72), 0.28);
    }
    px
}
