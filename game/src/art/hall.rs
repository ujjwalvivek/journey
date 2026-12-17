/**--------------------------------------------------------------------------------
 *!  The tuning hall's walls and tools (step 11, LEVELS.md floor 2).
 *?  Indoors, by lamplight: brick piers and wide arches, and through them the rest of the
 *?  works, bench after bench of bells. Between the arches stand racks of small bells and
 *?  the line shaft's wheels and belts, stopped. Lathes and carts on the floors are
 *?  decor placed in the level. Painted once into the same layers as floor 1 (world.rs).
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, Steps, add, fbm, mix, rand01, rgb, scale, value_noise};
use super::world::{BELL_OUTLINE, BRONZE_RAMP, paint_bell, ramp};

const WALL: Rgb = rgb(84, 60, 44);
const JOINT: Rgb = rgb(30, 23, 19);
const DRESSED: Rgb = rgb(112, 96, 72);
const IRON: Rgb = rgb(58, 60, 58);
const IRON_HI: Rgb = rgb(134, 138, 128);
const BELT: Rgb = rgb(92, 62, 40);
const WOOD: Rgb = rgb(98, 70, 44);
const WOOD_DARK: Rgb = rgb(50, 35, 24);
const WOOD_HI: Rgb = rgb(150, 112, 70);
const LAMP: Rgb = rgb(255, 188, 98);
const FLAME: Rgb = rgb(255, 238, 188);

const BAY: i32 = 216;
const PIER: i32 = 36;
const STOREY: i32 = 250;
//? Where in a storey things are, from its top.
const SHAFT_Y: i32 = 34;
const ARCH_TOP: i32 = 74;
const LEDGE: i32 = 232;
const ARCH_HALF: f32 = 66.0;

//? Amber haze, from the dark under a ceiling to the light over the benches.
const HAZE: [Rgb; 6] = [
    rgb(24, 18, 18),
    rgb(38, 27, 22),
    rgb(60, 40, 27),
    rgb(90, 60, 34),
    rgb(126, 86, 44),
    rgb(162, 114, 58),
];

//? What a bay of the wall holds.
#[derive(Clone, Copy, PartialEq)]
enum Bay {
    Arch,
    Rack,
    Wheel,
}

fn bay_at(bay: i32, storey: i32, s: u32) -> Bay {
    //* Every other bay is open, staggered by storey; the rest take turns.
    if (bay + storey).rem_euclid(2) == 0 {
        Bay::Arch
    } else if rand01(bay, storey, s + 5) < 0.5 {
        Bay::Rack
    } else {
        Bay::Wheel
    }
}

//? The far hall, seen through the arches: floors of benches with bells on them, going
//? off into the haze. It repeats up and down, so any arch has something behind it.
pub(super) fn paint_far(c: &mut Canvas, seed: u32, st: &mut Steps) {
    const FLOOR: i32 = 118;
    let s = seed.wrapping_add(71);
    let (w, h) = (c.w as i32, c.h as i32);
    for y in 0..h {
        if !st.take() {
            continue;
        }
        let ly = y.rem_euclid(FLOOR);
        for x in 0..w {
            //? Pools of light under the far lamps, one every 74 px.
            let lx = (x - 37).rem_euclid(74) - 37;
            let pool = (1.0 - lx.abs() as f32 / 46.0).max(0.0);
            let t = ly as f32 / FLOOR as f32;
            let lit = 0.16 + 0.42 * t + 0.34 * pool * (0.35 + t);
            let smoke = fbm(x as f32 * 0.03, y as f32 * 0.05, s, 3) * 0.16 - 0.08;
            c.set(x, y, ramp(&HAZE, lit + smoke, x, y), 1.0);
        }
    }
    for storey in 0..=h / FLOOR {
        let top = storey * FLOOR;
        let floor = top + FLOOR - 1;
        //? Slim iron columns, the near row darker than the far.
        for (step, half, k) in [(37, 1, 0.75), (74, 2, 0.45)] {
            for x in (step / 2..w).step_by(step as usize) {
                if !st.take() {
                    continue;
                }
                for y in top + 6..floor {
                    for dx in -half..=half {
                        let base = c.get(x + dx, y).map_or(HAZE[1], |p| p.0);
                        let edge = if dx == -half { 1.25 } else { 1.0 };
                        c.set(x + dx, y, scale(base, k * edge), 1.0);
                    }
                }
            }
        }
        //? Lamps on cords.
        for (i, x) in (37..w).step_by(74).enumerate() {
            if !st.take() {
                continue;
            }
            let drop = 24 + (rand01(i as i32, storey, s) * 12.0) as i32;
            c.fill_rect(x, top + 6, 1, drop, HAZE[0], 1.0);
            c.fill_rect(x - 3, top + 6 + drop, 7, 2, HAZE[0], 1.0);
            c.fill_rect(x - 1, top + 8 + drop, 3, 2, FLAME, 1.0);
            for dy in -9..=9i32 {
                for dx in -9..=9i32 {
                    let d = ((dx * dx + dy * dy) as f32).sqrt() / 9.0;
                    let a = 0.5 * (1.0 - d).max(0.0).powi(2);
                    c.blend(x + dx, top + 9 + drop + dy, LAMP, a);
                }
            }
        }
        //? Bells on a bench, big and small: dark against the light, rimmed by it.
        let mut x = 4 - (rand01(storey, 3, s) * 20.0) as i32;
        let mut n = 0;
        while x < w {
            let size = 10 + (rand01(n, storey, s + 1) * 17.0) as i32;
            if rand01(n, storey, s + 2) > 0.2 && st.take() {
                let high = (size as f32 * 1.12) as i32;
                paint_bell(c, x, floor - 9 - high, size, high, 0.40);
            }
            x += size + 5 + (rand01(n, storey, s + 3) * 9.0) as i32;
            n += 1;
        }
        if !st.take() {
            continue;
        }
        for x in 0..w {
            c.set(x, floor - 9, mix(WOOD_DARK, LAMP, 0.25), 1.0);
            c.set(x, floor - 8, WOOD_DARK, 1.0);
            if x % 31 < 2 {
                c.fill_rect(x, floor - 7, 1, 7, scale(WOOD_DARK, 0.7), 1.0);
            }
            //? The next floor down: a beam.
            for dy in 0..6 {
                c.set(x, floor + dy, scale(HAZE[0], 1.0 - 0.08 * dy as f32), 1.0);
            }
        }
    }
}

fn brick(x: i32, y: i32, s: u32) -> Rgb {
    let row = y.div_euclid(7);
    let off = if row % 2 == 0 { 0 } else { 8 };
    let (ix, iy) = ((x + off).rem_euclid(16), y.rem_euclid(7));
    if ix == 0 || iy == 0 {
        return scale(JOINT, 0.75);
    }
    let k = 0.36 + 0.12 * rand01((x + off).div_euclid(16), row, s);
    let soot = fbm(x as f32 * 0.018, y as f32 * 0.022, s + 9, 3);
    let grain = fbm(x as f32 * 0.3, y as f32 * 0.3, s, 2) * 0.10 - 0.05;
    let mut c = scale(WALL, (k + grain) * (1.18 - 0.55 * soot));
    if iy == 1 {
        c = scale(c, 1.12);
    }
    c
}

//? How far outside the arch's opening a point is (under 0: inside it).
fn arch(lx: i32, ly: i32) -> f32 {
    let cx = PIER as f32 + (BAY - PIER) as f32 / 2.0;
    let dx = (lx as f32 + 0.5 - cx).abs();
    let spring = ARCH_TOP as f32 + ARCH_HALF * 0.62;
    let y = ly as f32 + 0.5;
    if y < spring {
        //* A flattened round: wider than it is high.
        let dy = (spring - y) / 0.62;
        (dx * dx + dy * dy).sqrt() - ARCH_HALF
    } else {
        dx - ARCH_HALF
    }
}

//* `light` is somewhere to work out the lamps' light in, as big as `c`.
pub(super) fn paint_back(c: &mut Canvas, light: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(72);
    let (wi, hi) = (c.w as i32, c.h as i32);
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        let (storey, ly) = (y.div_euclid(STOREY), y.rem_euclid(STOREY));
        for x in 0..wi {
            let (bay, lx) = (x.div_euclid(BAY), x.rem_euclid(BAY));
            let mut col = brick(x, y, s);
            if lx < PIER {
                //? Piers of dressed stone, long and short blocks down their edges.
                let course = ly.div_euclid(12);
                let quoin = if course % 2 == 0 { 11 } else { 7 };
                let side = lx.min(PIER - 1 - lx);
                if side < quoin {
                    let joint = ly.rem_euclid(12) == 0 || side == quoin - 1;
                    let k = 0.42 + 0.08 * rand01(bay * 2 + i32::from(lx > 18), course, s + 3);
                    col = scale(DRESSED, if joint { 0.16 } else { k });
                } else {
                    col = scale(col, 1.12);
                }
                if lx == 0 {
                    col = scale(col, 1.3);
                } else if lx >= PIER - 2 {
                    col = scale(col, 0.6);
                }
            } else if ly < LEDGE && bay_at(bay, storey, s) == Bay::Arch {
                let out = arch(lx, ly);
                if out < 0.0 {
                    if out > -5.0 && (lx > PIER + 90 || ly < ARCH_TOP + 30) {
                        //? The wall's thickness, on the side turned to us.
                        c.set(x, y, scale(DRESSED, 0.17), 1.0);
                    }
                    continue; //* open to the hall beyond
                }
                if out < 9.0 {
                    let angle = (ARCH_TOP as f32 + ARCH_HALF * 0.62 - ly as f32)
                        .max(0.0)
                        .atan2(lx as f32 - PIER as f32 - 90.0);
                    let joint = if ly as f32 > ARCH_TOP as f32 + ARCH_HALF * 0.62 {
                        ly % 10 == 0
                    } else {
                        (angle * 7.0).fract() < 0.12
                    };
                    let k = if out < 1.0 || joint {
                        0.16
                    } else {
                        0.46 - 0.02 * out
                    };
                    col = scale(DRESSED, k);
                }
            }
            //? The ledge under each storey.
            match ly - LEDGE {
                0 => col = scale(DRESSED, 0.62),
                1..=5 => col = scale(DRESSED, 0.40),
                6 | 7 => col = scale(DRESSED, 0.14),
                8.. => col = scale(col, 0.72 + 0.02 * (ly - LEDGE) as f32),
                _ => {}
            }
            c.set(x, y, col, 1.0);
        }
    }

    for storey in 0..=hi / STOREY {
        let top = storey * STOREY;
        for bay in 0..=wi / BAY {
            let x = bay * BAY + PIER;
            if !st.take() {
                continue;
            }
            match bay_at(bay, storey, s) {
                Bay::Rack => paint_rack(c, x + 22, top + 92, storey * 31 + bay, s),
                Bay::Wheel => paint_wheel(c, x + 90, top + SHAFT_Y, top + LEDGE, s),
                Bay::Arch => {}
            }
        }
        if st.take() {
            paint_shaft(c, top + SHAFT_Y, s);
        }
    }

    //? Lamps on the piers, and the light they throw down the wall.
    let mut lamps = Vec::new();
    for storey in 0..=hi / STOREY {
        for bay in 0..=wi / BAY {
            if rand01(bay, storey, s + 8) < 0.22 {
                continue; //* one that has gone out
            }
            let (x, y) = (bay * BAY + PIER / 2, storey * STOREY + 108);
            lamps.push((x, y));
            if !st.take() {
                continue;
            }
            const R: i32 = 112;
            for dy in -R..=R {
                for dx in -R..=R {
                    //* More of it falls than rises.
                    let reach = if dy > 0 { 0.8 } else { 1.5 };
                    let d = (dx as f32 / R as f32).hypot(dy as f32 * reach / R as f32);
                    let a = 0.26 * (1.0 - d).max(0.0).powi(2);
                    let Some((_, before)) = light.get(x + dx, y + dy) else {
                        continue;
                    };
                    if a > 0.004 {
                        light.set(x + dx, y + dy, LAMP, (before + a).min(0.5));
                    }
                }
            }
        }
    }
    //* Laid into the wall itself: an additive layer is drawn last, and would light the stone
    //* of the floors in front from lamps hidden behind it.
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        for x in 0..wi {
            if let (Some((col, a)), Some((_, l))) = (c.get(x, y), light.get(x, y))
                && a > 0.0
                && l > 0.0
            {
                c.set(
                    x,
                    y,
                    add(scale(col, 1.0 + l * 1.6), scale(LAMP, l * 0.62)),
                    1.0,
                );
            }
        }
    }
    for (x, y) in lamps {
        if st.take() {
            paint_lamp(c, x, y);
        }
    }
}

fn paint_lamp(c: &mut Canvas, x: i32, y: i32) {
    c.fill_rect(x - 1, y - 16, 2, 8, scale(IRON, 0.9), 1.0);
    c.fill_rect(x - 1, y - 16, 1, 8, IRON_HI, 1.0);
    for (row, half) in [(0, 2), (1, 4), (2, 6)] {
        c.fill_rect(x - half, y - 8 + row, half * 2, 1, scale(IRON, 1.2), 1.0);
    }
    c.fill_rect(x - 4, y - 5, 8, 9, mix(LAMP, WOOD, 0.3), 1.0);
    c.fill_rect(x - 2, y - 3, 4, 6, LAMP, 1.0);
    c.fill_rect(x - 1, y - 2, 2, 4, FLAME, 1.0);
    for dx in [-4, 3] {
        c.fill_rect(x + dx, y - 5, 1, 9, scale(IRON, 0.8), 1.0);
    }
    c.fill_rect(x - 5, y + 4, 10, 1, scale(IRON, 1.2), 1.0);
}

//? Three shelves of small bells, each a set going up the scale: large to small. Some
//? places are empty.
fn paint_rack(c: &mut Canvas, x: i32, y: i32, n: i32, s: u32) {
    const WIDE: i32 = 136;
    for post in [0, WIDE - 4] {
        for dy in 0..LEDGE - 92 {
            c.fill_rect(x + post, y + dy, 4, 1, scale(DRESSED, 0.2), 1.0);
            c.set(x + post, y + dy, scale(DRESSED, 0.32), 1.0);
        }
    }
    for shelf in 0..3 {
        let sy = y + 34 + shelf * 45;
        for dx in 0..WIDE {
            let grain = value_noise((x + dx) as f32 * 0.3, sy as f32, s) * 0.3;
            c.set(x + dx, sy, scale(DRESSED, 0.46), 1.0);
            c.set(x + dx, sy + 1, scale(DRESSED, 0.24 + grain * 0.3), 1.0);
            c.set(x + dx, sy + 2, scale(DRESSED, 0.12), 1.0);
            for dy in 3..7 {
                c.blend(x + dx, sy + dy, BELL_OUTLINE, 0.5 - 0.1 * (dy - 3) as f32);
            }
        }
        let mut bx = x + 7;
        for k in 0..6 {
            let size = 25 - k * 3;
            if rand01(n * 7 + k, shelf, s + 14) > 0.34 {
                let high = (size as f32 * 1.1) as i32;
                paint_bell(c, bx, sy - high, size, high, 0.50);
            }
            bx += size + 3;
        }
    }
}

//? The line shaft: an iron bar the length of the hall, on brackets. It drove the lathes.
fn paint_shaft(c: &mut Canvas, y: i32, s: u32) {
    for x in 0..c.w as i32 {
        for (dy, k) in [(0, 1.25), (1, 0.95), (2, 0.7), (3, 0.42)] {
            c.set(x, y + dy, scale(IRON, k), 1.0);
        }
        if x.rem_euclid(BAY) == PIER / 2 {
            c.fill_rect(x - 5, y - 5, 10, 13, scale(IRON, 0.75), 1.0);
            c.fill_rect(x - 5, y - 5, 10, 1, scale(IRON_HI, 0.8), 1.0);
            c.fill_rect(x - 2, y - 16, 4, 11, scale(IRON, 0.6), 1.0);
        } else if rand01(x / 9, y, s + 20) < 0.03 && x % 9 == 0 {
            c.fill_rect(x, y - 2, 5, 8, scale(IRON, 0.9), 1.0);
        }
    }
}

//? A spoked wheel on the shaft, its belt running down to a pulley at the ledge.
fn paint_wheel(c: &mut Canvas, x: i32, shaft: i32, floor: i32, s: u32) {
    let (cy, r) = (shaft + 2, 27.0f32);
    let (low, lr) = (floor - 20, 12.0f32);
    for y in cy..low {
        let t = (y - cy) as f32 / (low - cy) as f32;
        let half = r + (lr - r) * t;
        for (side, k) in [(-1.0, 0.75), (1.0, 0.5)] {
            let bx = (x as f32 + side * half).round() as i32;
            let worn = value_noise(y as f32 * 0.2, side, s) * 0.2;
            c.fill_rect(bx - 2, y, 4, 1, scale(BELT, k + worn - 0.1), 1.0);
            c.set(bx - 2, y, scale(BELT, k + 0.2), 1.0);
        }
    }
    for (wy, r) in [(cy, r), (low, lr)] {
        let n = r as i32 + 2;
        for dy in -n..=n {
            for dx in -n..=n {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                let angle = (dy as f32).atan2(dx as f32);
                let spoke = (angle / std::f32::consts::TAU * 6.0 + 0.2).rem_euclid(1.0);
                let on_spoke = (spoke - 0.5).abs() * d < 1.6 && d < r;
                let rim = d < r && d > r - 4.0;
                if rim || on_spoke || d < 4.5 {
                    let lit = 0.85 - 0.5 * (dx + dy) as f32 / (2.0 * r);
                    let edge = if d > r - 1.0 || rim && d < r - 3.0 {
                        0.6
                    } else {
                        1.0
                    };
                    c.set(x + dx, wy + dy, scale(IRON, lit * edge), 1.0);
                }
            }
        }
    }
    c.fill_rect(x - 3, low, 6, floor - low, scale(IRON, 0.5), 1.0);
    c.fill_rect(x - 12, floor - 4, 24, 4, scale(IRON, 0.62), 1.0);
}

//? A tuning lathe standing on (x, floor): the bell sits mouth up on the turntable while a
//? cutter on a post shaves it from inside. Stopped half way: only its upper wall is bright.
pub(super) fn paint_lathe(c: &mut Canvas, x: i32, floor: i32) {
    let back = 0.82;
    let iron = |k: f32| scale(IRON, k * back);
    //? The post and arm behind the bell, and the bar going down into it.
    c.fill_rect(x - 27, floor - 58, 5, 52, iron(0.8), 1.0);
    c.fill_rect(x - 27, floor - 58, 1, 52, iron(1.7), 1.0);
    c.fill_rect(x - 27, floor - 60, 34, 5, iron(0.95), 1.0);
    c.fill_rect(x - 27, floor - 60, 34, 1, scale(IRON_HI, back), 1.0);
    c.fill_rect(x - 1, floor - 55, 3, 24, iron(1.3), 1.0);
    c.fill_rect(x - 1, floor - 55, 1, 24, scale(IRON_HI, back), 1.0);
    //? A hand wheel on the arm.
    for k in 0..24 {
        let a = k as f32 / 24.0 * std::f32::consts::TAU;
        let (dx, dy) = (
            (a.cos() * 6.0).round() as i32,
            (a.sin() * 6.0).round() as i32,
        );
        c.set(x + 10 + dx, floor - 58 + dy, iron(1.5), 1.0);
    }
    c.fill_rect(x + 5, floor - 58, 11, 1, iron(1.2), 1.0);
    c.fill_rect(x + 10, floor - 63, 1, 11, iron(1.2), 1.0);

    //? The bell, mouth up: painted the right way and turned over.
    const W: i32 = 36;
    const H: i32 = 34;
    let mut bell = Canvas::new(W as u32, H as u32);
    paint_bell(&mut bell, 0, 0, W, H, 0.74);
    for y in 0..H {
        for dx in 0..W {
            if let Some((col, a)) = bell.get(dx, H - 1 - y)
                && a > 0.0
            {
                //* Cut metal at the lip, bright as a new coin.
                let col = if (3..6).contains(&y) && col != BELL_OUTLINE {
                    mix(col, BRONZE_RAMP[5], 0.55)
                } else {
                    col
                };
                c.set(x - W / 2 + dx, floor - 11 - H + y, scale(col, back), 1.0);
            }
        }
    }
    //? The turntable on its bed.
    for (dy, half, k) in [(0, 15, 1.5), (1, 16, 1.0), (2, 16, 0.8), (3, 16, 0.55)] {
        c.fill_rect(x - half, floor - 11 + dy, half * 2, 1, iron(k), 1.0);
    }
    c.fill_rect(x - 5, floor - 7, 10, 3, iron(0.6), 1.0);
    c.fill_rect(x - 30, floor - 5, 54, 5, iron(0.75), 1.0);
    c.fill_rect(x - 30, floor - 5, 54, 1, iron(1.4), 1.0);
    for k in 0..7 {
        c.set(x - 27 + k * 8, floor - 3, iron(1.6), 1.0);
    }
    //? Shavings swept to one side.
    for k in 0..16 {
        let dx = 24 + (rand01(k, x, 91) * 12.0) as i32;
        let dy = 1 + (rand01(k, x, 92) * (14 - (dx - 24)) as f32 * 0.25) as i32;
        let col = BRONZE_RAMP[3 + (k % 3) as usize];
        c.set(x + dx, floor - dy, scale(col, back), 1.0);
    }
}

//? A bell roped to a flat cart, standing on the rails at (x, floor).
pub(super) fn paint_cart(c: &mut Canvas, x: i32, floor: i32) {
    let back = 0.86;
    let mut bell = Canvas::new(38, 40);
    paint_bell(&mut bell, 0, 0, 38, 40, 0.78);
    for y in 0..40 {
        for dx in 0..38 {
            if let Some((col, a)) = bell.get(dx, y)
                && a > 0.0
            {
                c.set(x - 19 + dx, floor - 54 + y, scale(col, back), 1.0);
            }
        }
    }
    //? Ropes from the crown to the corners of the bed.
    for side in [-1.0f32, 1.0] {
        for k in 0..=44 {
            let t = k as f32 / 44.0;
            let sag = (t * std::f32::consts::PI).sin() * 3.0;
            let px = x as f32 + side * (4.0 + 21.0 * t - sag);
            let py = floor as f32 - 50.0 + 36.0 * t;
            let col = if k % 3 == 0 {
                WOOD_DARK
            } else {
                rgb(168, 140, 98)
            };
            c.set(px as i32, py as i32, scale(col, back), 1.0);
        }
    }
    for dx in -27..27 {
        let joint = (dx + 27) % 18 == 0;
        for (dy, k) in [(0, 1.0), (1, 0.8), (2, 0.65), (3, 0.5), (4, 0.35)] {
            let k = if joint { k * 0.6 } else { k };
            c.set(x + dx, floor - 14 + dy, scale(WOOD_HI, k * back), 1.0);
        }
    }
    for wx in [-17, 17] {
        for dy in -5..=4i32 {
            for dx in -5..=5i32 {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d < 5.2 {
                    let k = if d > 3.8 {
                        1.5
                    } else if d < 1.5 {
                        1.8
                    } else {
                        0.6
                    };
                    c.set(x + wx + dx, floor - 5 + dy, scale(IRON, k * back), 1.0);
                }
            }
        }
    }
}

//? One cell of rail along the top of a floor: sleepers with a bright bar over them.
pub(super) fn paint_rail(c: &mut Canvas, x: i32, floor: i32) {
    for dx in 0..16 {
        c.set(x + dx, floor, mix(IRON_HI, LAMP, 0.25), 1.0);
        c.set(x + dx, floor + 1, scale(IRON, 0.6), 1.0);
        if (x + dx).rem_euclid(12) < 6 {
            for dy in 2..5 {
                c.set(
                    x + dx,
                    floor + dy,
                    scale(WOOD, 1.0 - 0.2 * (dy - 2) as f32),
                    1.0,
                );
            }
        }
    }
}

//? One cell of the iron handrail along the back of a gallery, standing on `floor`.
pub(super) fn paint_handrail(c: &mut Canvas, x: i32, floor: i32) {
    let under = |c: &mut Canvas, x: i32, y: i32, col: Rgb| {
        if c.get(x, y).is_some_and(|(_, a)| a < 1.0) {
            c.set(x, y, col, 1.0);
        }
    };
    for dx in 0..16 {
        under(c, x + dx, floor - 15, scale(IRON, 1.25));
        under(c, x + dx, floor - 14, scale(IRON, 0.6));
        under(c, x + dx, floor - 8, scale(IRON, 0.75));
    }
    if (x / 16) % 2 == 0 {
        for y in floor - 18..floor {
            under(c, x + 7, y, scale(IRON, 1.15));
            under(c, x + 8, y, scale(IRON, 0.6));
        }
        under(c, x + 7, floor - 19, scale(IRON, 1.5));
        under(c, x + 8, floor - 19, scale(IRON, 1.2));
    }
}
