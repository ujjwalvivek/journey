/**--------------------------------------------------------------------------------
 *!  The furnaces (step 13, LEVELS.md floor 4): the other way round from the shafts. Here
 *?  the light is behind everything: pale, dusty, near white at the furnace mouths, and
 *?  iron stands black against it. Far off, rows of blast furnaces and chimneys in the
 *?  glare. Nearer, riveted stanchions, girders and pipes, with open doors between them.
 *?  Underfoot, iron plate. Painted once into the same layers as the other floors.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, Steps, fbm, hash, mix, rand01, rgb, scale, value_noise};
use super::world::ramp;

//? The air, from soot under the roof to the open doors.
const GLARE: [Rgb; 10] = [
    rgb(30, 22, 22),
    rgb(52, 36, 32),
    rgb(86, 46, 34),
    rgb(126, 64, 38),
    rgb(172, 88, 44),
    rgb(212, 122, 58),
    rgb(238, 160, 84),
    rgb(250, 200, 128),
    rgb(255, 230, 180),
    rgb(255, 248, 226),
];
const IRON: Rgb = rgb(44, 36, 36);
const RIM: Rgb = rgb(255, 214, 150);
const RUST: Rgb = rgb(120, 62, 38);
const SOOT: Rgb = rgb(24, 19, 20);

const BAY: i32 = 310;
const STOREY: i32 = 292;

//? A furnace in the far row: how far (x, y) is inside its outline, as a tapering stack with
//? a belly and a collar; negative outside.
fn stack(dx: f32, up: f32, wide: f32, tall: f32) -> f32 {
    if !(0.0..=tall).contains(&up) {
        return -1.0;
    }
    let t = up / tall;
    let belly = 0.78 + 0.34 * (-((t - 0.24) / 0.17).powi(2)).exp();
    let taper = 1.0 - 0.55 * t.powf(1.4);
    let collar = if (0.60..0.64).contains(&t) || (0.955..0.99).contains(&t) {
        0.10
    } else {
        0.0
    };
    wide * (belly * taper + collar) - dx.abs()
}

pub(super) fn paint_far(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(171);
    let (w, h) = (c.w, c.h);
    let (wi, hi) = (w as i32, h as i32);
    const ROW: f32 = 210.0;
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        for x in 0..wi {
            let (fx, fy) = (x as f32, y as f32);
            let bend = fbm(fx * 0.008, fy * 0.012, s + 1, 3) * 80.0;
            let dust = fbm((fx + bend) * 0.011, (fy - bend) * 0.02, s + 2, 4) - 0.5;
            let mut t = 0.50 + dust * 0.42;
            //? Two ranks of furnaces, each standing on its own row; the nearer the darker.
            for (rank, apart, wide, tall, dark) in
                [(0, 104.0, 30.0, 150.0, 0.12), (1, 168.0, 48.0, 186.0, 0.27)]
            {
                let row = ((fy + rank as f32 * 90.0) / ROW).floor();
                let up = ROW - (fy + rank as f32 * 90.0).rem_euclid(ROW);
                let at = fx + rank as f32 * 53.0 + row * 37.0;
                let n = (at / apart).floor();
                let size = 0.8 + 0.4 * rand01(n as i32, row as i32 * 2 + rank, s + 4);
                let dx = at - (n + 0.5) * apart;
                let inside = stack(dx, up, wide * size * 0.8, tall * size);
                //* The glare stands behind the foot of each row.
                t += 0.16 * (1.0 - up / ROW).powi(3) * (1 - rank) as f32;
                if inside >= 0.0 {
                    t = t * (1.0 - dark * 1.5) - dark * 0.35;
                    if inside < 1.6 {
                        t += 0.10;
                    }
                    //* Its door, open.
                    let (u, v) = (dx / (7.0 * size), (up - 13.0) / (10.0 * size));
                    if u * u + v.max(0.0).powi(2) < 1.0 && up > 5.0 {
                        t = 1.0;
                    }
                } else if up < 6.0 {
                    t -= dark * 0.9;
                }
            }
            //* Soot gathers under the roof.
            let deep = fy / hi as f32;
            t -= 0.34 * (1.0 - deep * 7.0).max(0.0);
            c.set(x, y, ramp(&GLARE, t, x, y), 1.0);
        }
    }
    //? Smoke off the stacks, dark and slanting.
    for k in 0..(wi * hi / 26000) {
        if !st.take() {
            continue;
        }
        let (x0, y0) = (
            rand01(k, 1, s + 8) * w as f32,
            rand01(k, 2, s + 8) * h as f32,
        );
        let long = 60.0 + 70.0 * rand01(k, 3, s + 8);
        for d in 0..long as i32 {
            let t = d as f32 / long;
            let half = 3.0 + 13.0 * t;
            let cx =
                x0 + d as f32 * 0.75 + (value_noise(d as f32 * 0.06, k as f32, s) - 0.5) * 14.0;
            for dx in -(half as i32)..=half as i32 {
                let (x, y) = (cx as i32 + dx, y0 as i32 - (d as f32 * 0.6) as i32);
                let thin = fbm(x as f32 * 0.06, y as f32 * 0.06, s + 9, 3);
                let a = (1.0 - t) * (thin * 1.6 - 0.42).clamp(0.0, 0.5);
                c.blend(x, y, rgb(70, 48, 40), a);
            }
        }
    }
}

//? Iron plate with rivets: `x`, `y` in the layer's pixels.
fn plated(x: i32, y: i32, size: i32, s: u32) -> Rgb {
    let (px, py) = (x.div_euclid(size), y.div_euclid(size));
    let (lx, ly) = (x.rem_euclid(size), y.rem_euclid(size));
    let wear = fbm(x as f32 * 0.09, y as f32 * 0.12, s, 3);
    let mut col = scale(
        IRON,
        0.75 + 0.35 * rand01(px, py, s + 1) + (wear - 0.5) * 0.5,
    );
    if wear > 0.60 {
        col = mix(col, RUST, ((wear - 0.60) * 2.6).min(0.45));
    }
    if lx == 0 || ly == 0 {
        col = scale(col, 0.5);
    }
    if (lx == 3 || lx == size - 3) && ly % 7 == 3 {
        col = scale(IRON, 1.8);
    }
    col
}

pub(super) fn paint_back(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(172);
    let (wi, hi) = (c.w as i32, c.h as i32);
    let post = |n: i32| n * BAY + 70 + (rand01(n, 1, s) * 60.0) as i32;

    //? Furnace fronts: a brick face between two posts, its door open on the fire.
    for storey in 0..=hi / STOREY {
        for n in 0..=wi / BAY {
            if rand01(n, storey, s + 2) < 0.42 {
                continue;
            }
            let (left, right) = (post(n) + 24, post(n + 1) - 6);
            let floor = (storey + 1) * STOREY - 22;
            let tall = 118 + (rand01(n, storey, s + 3) * 50.0) as i32;
            let mid = (left + right) / 2;
            let (half, high) = (34.0 + 8.0 * rand01(n, storey, s + 4), 46.0);
            for y in floor - tall..floor {
                if !st.take() {
                    continue;
                }
                //* Shoulders sloping in to the flue.
                let up = floor - y;
                let inset = ((up - tall + 44).max(0) as f32 * 1.3) as i32;
                for x in left + inset..right - inset {
                    let (dx, dy) = ((x - mid) as f32, (floor - 14 - y) as f32);
                    let arch = {
                        let v = (dy - high * 0.35).max(0.0) / (high * 0.65);
                        (dx / half).powi(2) + v * v
                    };
                    let col = if arch < 1.0 && dy > 0.0 {
                        //* Straight into the fire: white, yellowing to the frame.
                        let lick = fbm(x as f32 * 0.07, y as f32 * 0.04, s + 5, 3);
                        let t = 1.0 - 0.42 * arch.powi(3) - 0.22 * (lick - 0.4).max(0.0);
                        ramp(&GLARE, t, x, y)
                    } else if arch < 1.34 && dy > -5.0 {
                        //* The iron frame, burning along its inner edge.
                        let k = (arch - 1.0) / 0.34;
                        mix(RIM, scale(IRON, 0.9), (k * 1.9).clamp(0.0, 1.0))
                    } else {
                        let row = y.div_euclid(7);
                        let off = if row % 2 == 0 { 0 } else { 8 };
                        let joint = (x + off).rem_euclid(16) == 0 || y.rem_euclid(7) == 0;
                        let k = 0.8 + 0.4 * rand01((x + off).div_euclid(16), row, s + 6);
                        let near = (1.0 - (arch - 1.0) / 3.2).clamp(0.0, 1.0);
                        let face = if joint {
                            rgb(22, 16, 16)
                        } else {
                            scale(rgb(62, 38, 32), k)
                        };
                        mix(face, rgb(214, 118, 58), 0.42 * near * near)
                    };
                    c.set(x, y, col, 1.0);
                }
            }
            //? The light the door throws on the floor before it.
            if !st.take() {
                continue;
            }
            for x in left..right {
                let a = (1.0 - ((x - mid) as f32 / (half * 2.2)).powi(2)).max(0.0);
                for y in floor..floor + 5 {
                    c.set(x, y, mix(scale(IRON, 0.6), RIM, 0.75 * a), 1.0);
                }
            }
        }
    }

    //? Girders, the whole width, at every storey.
    for storey in 1..=hi / STOREY + 1 {
        let y0 = storey * STOREY - 17;
        if !st.take() {
            continue;
        }
        for x in 0..wi {
            for dy in 0..17 {
                let flange = !(4..13).contains(&dy);
                let web = {
                    let z = x.rem_euclid(34);
                    let zig = if z < 17 { z } else { 34 - z };
                    (zig / 2 - (dy - 4)).abs() <= 1
                };
                if flange || web {
                    let k = if dy == 0 { 1.7 } else { 0.62 };
                    let col = scale(IRON, k + 0.2 * rand01(x / 9, dy, s + 7));
                    c.set(x, y0 + dy, col, 1.0);
                }
            }
        }
    }

    //? Pipes: along under the girders and down beside the posts, with flanges and valves.
    for k in 0..(hi / 150) {
        if !st.take() {
            continue;
        }
        let y = 40 + k * 150 + (rand01(k, 1, s + 10) * 60.0) as i32;
        let thick = 5 + (rand01(k, 2, s + 10) * 6.0) as i32;
        let x0 = (rand01(k, 3, s + 10) * wi as f32 * 0.6) as i32;
        let x1 = x0 + 260 + (rand01(k, 4, s + 10) * 620.0) as i32;
        for x in x0..x1.min(wi) {
            let joint = x.rem_euclid(88) < 4;
            let grow = if joint { 2 } else { 0 };
            for dy in -grow..thick + grow {
                let t = (dy + grow) as f32 / (thick + 2 * grow) as f32;
                let round = 1.5 - 1.25 * t;
                c.set(x, y + dy, scale(IRON, round), 1.0);
            }
        }
        //* A hand wheel.
        let (vx, vy) = (x0 + 130 + (rand01(k, 5, s + 10) * 100.0) as i32, y - 9);
        for dy in -8..=8i32 {
            for dx in -8..=8i32 {
                let r = (dx as f32).hypot(dy as f32);
                if (6.0..8.2).contains(&r) || r < 7.0 && (dx == 0 || dy == 0) {
                    c.set(vx + dx, vy + dy, scale(RUST, 0.8), 1.0);
                }
            }
        }
    }

    //? Posts in front of all of it, rim-lit from the doors to either side.
    for n in 0..=wi / BAY + 1 {
        let x0 = post(n);
        if !st.take() {
            continue;
        }
        for y in 0..hi {
            for dx in 0..24 {
                let edge = dx.min(23 - dx);
                let mut col = scale(plated(x0 + dx, y, 24, s + 11), 0.8);
                if edge == 0 {
                    let lit = 0.5 + 0.5 * value_noise(y as f32 * 0.013, n as f32, s + 12);
                    col = mix(col, RIM, 0.62 * lit);
                } else if edge == 1 {
                    col = mix(col, RIM, 0.16);
                }
                c.set(x0 + dx, y, col, 1.0);
            }
        }
    }
}

//? What she walks on: iron plate over the furnaces' brick, dark against the glare.
pub(super) fn plate(x: i32, y: i32, s: u32) -> Rgb {
    const WIDE: i32 = 48;
    const TALL: i32 = 32;
    let row = y.div_euclid(TALL);
    let off = if row % 2 == 0 { 0 } else { WIDE / 2 };
    let (px, lx) = ((x + off).div_euclid(WIDE), (x + off).rem_euclid(WIDE));
    let ly = y.rem_euclid(TALL);
    let kind = hash(px, row, s + 21);
    let wear = fbm(x as f32 * 0.06, y as f32 * 0.09, s + 22, 4);
    let grain = fbm(x as f32 * 0.4, y as f32 * 0.4, s + 23, 2) * 0.16 - 0.08;
    let base = mix(
        rgb(62, 54, 56),
        rgb(78, 62, 56),
        (kind % 100) as f32 / 100.0,
    );
    let mut col = scale(
        base,
        0.84 + 0.22 * ((kind >> 8) % 100) as f32 / 100.0 + grain,
    );
    //* Rust runs down from the seams.
    let run = value_noise(x as f32 * 0.35, row as f32 * 3.0, s + 24);
    let rust =
        ((wear - 0.47) * 2.2).max(0.0) + (run - 0.62).max(0.0) * (1.0 - ly as f32 / 26.0) * 2.4;
    col = mix(col, RUST, rust.clamp(0.0, 0.62));
    if lx == 0 || ly == 0 {
        return scale(SOOT, 0.9);
    }
    if lx == 1 || ly == 1 {
        col = scale(col, 1.35);
    }
    if lx == WIDE - 1 || ly == TALL - 1 {
        col = scale(col, 0.6);
    }
    //? Rivets along every seam, each with its light and its shadow.
    let near = |v: i32, size: i32| v == 5 || v == size - 6;
    let on_row = near(ly, TALL) && (lx - 5).rem_euclid(12) < 2;
    let on_row2 = near(ly - 1, TALL) && (lx - 5).rem_euclid(12) < 2;
    if on_row {
        col = scale(
            col,
            if (lx - 5).rem_euclid(12) == 0 {
                1.9
            } else {
                1.4
            },
        );
    } else if on_row2 {
        col = scale(col, 0.55);
    }
    col
}

//? Metal standing deep in a pit: the same five heats in slow folds as what is poured over it.
pub(super) fn melt(x: i32, y: i32, s: u32) -> Rgb {
    const HEATS: [Rgb; 5] = [
        rgb(148, 34, 10),
        rgb(186, 52, 12),
        rgb(220, 82, 20),
        rgb(246, 124, 36),
        rgb(255, 172, 70),
    ];
    let (x, y) = ((x / 2) as f32 * 2.0, (y / 2) as f32 * 2.0);
    let warp = value_noise(x * 0.02, y * 0.03, s + 31) * 46.0;
    let n = value_noise((x + warp) * 0.030, (y * 1.9 + warp) * 0.034, s + 32);
    HEATS[((n * 1.25 - 0.16) * 5.0).clamp(0.0, 4.0) as usize]
}

//? A grating she can drop through: a bright tread, the bars under it, and a black truss
//? that shows against the glare, its underside hot.
pub(super) fn grating(x: i32, ly: i32, s: u32) -> Option<Rgb> {
    let z = x.rem_euclid(12);
    let zig = if z < 6 { z } else { 12 - z };
    let col = match ly {
        0 => rgb(255, 232, 190),
        1 => rgb(176, 134, 100),
        2 | 3 => scale(IRON, 0.7 + 0.3 * rand01(x / 5, ly, s)),
        4..=9 if (zig - (ly - 4)).abs() <= 1 => scale(IRON, 0.6),
        10 => scale(IRON, 0.55),
        11 => mix(scale(IRON, 0.8), rgb(255, 130, 50), 0.6),
        _ => return None,
    };
    Some(col)
}
