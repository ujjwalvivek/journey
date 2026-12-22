/**--------------------------------------------------------------------------------
 *!  The drawing floor: the workshop's tuning room.
 *?  Where the foundry drew its bells, full size, before it cast them. The walls are plates
 *?  of dark bronze with the drawings scratched into them, one over another; the openings
 *?  look out on the yard, where the bells brought in to be melted lie in heaps. The floor has the foundry's own
 *?  measures cut in it: a notch each cell, a longer one every fifth, and the width of a gap
 *?  under it. Those are read off the level, so they stay true when the room is changed.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, Steps, add, fbm, mix, rand01, rgb, scale, value_noise};
use super::font::glyph;
use super::world::{TILE, bayer, ramp};

const PLATE: Rgb = rgb(92, 66, 38);
const GREEN: Rgb = rgb(70, 92, 70);
const CHALK: Rgb = rgb(222, 214, 192);
const IRON: Rgb = rgb(62, 60, 56);
const WOOD: Rgb = rgb(116, 84, 52);
const LAMP: Rgb = rgb(255, 206, 138);
const FLAME: Rgb = rgb(255, 242, 206);
const DARK: Rgb = rgb(14, 11, 9);

//? The scrap: old bronze under soot.
const BRONZE: [Rgb; 4] = [
    rgb(20, 16, 14),
    rgb(44, 34, 25),
    rgb(80, 60, 38),
    rgb(126, 92, 52),
];
//? Soot, and the fires' light in it.
const SMOKE: [Rgb; 6] = [
    rgb(15, 13, 13),
    rgb(30, 25, 23),
    rgb(50, 40, 34),
    rgb(78, 56, 41),
    rgb(120, 76, 45),
    rgb(172, 108, 56),
];
const EMBER: [Rgb; 5] = [
    rgb(48, 20, 12),
    rgb(122, 48, 18),
    rgb(206, 92, 28),
    rgb(246, 164, 66),
    rgb(255, 230, 160),
];

const BAY: i32 = 264;
const STOREY: i32 = 262;
const LEDGE: i32 = 246;
const PLATE_W: i32 = 88;
const PLATE_H: i32 = 82;
//? The window in every third bay: its left edge, width, top and sill.
const OPEN: (i32, i32, i32, i32) = (62, 140, 44, 194);

fn is_open(bay: i32, storey: i32) -> bool {
    (bay + storey * 2).rem_euclid(3) == 1
}

//? Half a bell's width at `t` of the way down it (0 crown, 1 lip), as a part of its height.
fn profile(t: f32) -> f32 {
    if t < 0.10 {
        return 0.30 * (t / 0.10).sqrt();
    }
    0.30 + 0.07 * t + 0.21 * t.powi(5)
}

//? The foundry's yard at night, through the openings: chimneys under their own smoke, sheds
//? with the fires in them, and the bells that were brought in, in heaps under the crane.
pub(super) fn paint_far(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(171);
    let (w, h) = (c.w as i32, c.h as i32);
    //* The room's floor is 112 above the bottom, wherever the camera is.
    let ground = h - 196;
    let fires: Vec<i32> = (0..=w / 170)
        .map(|n| n * 170 + 40 + (rand01(n, 1, s) * 80.0) as i32)
        .collect();
    let glow = |x: i32, y: i32| -> f32 {
        fires
            .iter()
            .map(|f| {
                let (dx, dy) = ((x - f) as f32 / 105.0, (y - ground) as f32 / 90.0);
                (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0)
            })
            .fold(0.0, f32::max)
    };

    //* The sky: soot in torn layers, lit from under by the fires.
    for y in 0..h {
        if !st.take() {
            continue;
        }
        let low = (y as f32 / ground as f32).clamp(0.0, 1.0);
        for x in 0..w {
            let torn = fbm(
                x as f32 * 0.014 + y as f32 * 0.01,
                y as f32 * 0.045,
                s + 2,
                4,
            );
            let lit = 0.17 + 0.26 * low.powi(3) + 0.42 * glow(x, y);
            let k = lit + (torn - 0.5) * (0.35 + 0.5 * low);
            c.set(x, y, ramp(&SMOKE, k, x, y), 1.0);
        }
    }

    //* Two rows of chimneys, the far one half lost in the haze.
    for (row, every, body) in [(0, 46, SMOKE[2]), (1, 78, SMOKE[0])] {
        for n in 0..=w / every {
            if !st.take() {
                continue;
            }
            let r = |k: i32| rand01(n, k + row * 10, s + 5);
            let x = n * every + (r(0) * every as f32 * 0.6) as i32;
            let high = 52 + row * 26 + (r(1) * 62.0) as i32;
            let wide = 5 + row * 4 + (r(2) * 3.0) as i32;
            let top = ground - high;
            if r(3) < 0.75 {
                plume(
                    c,
                    x + wide / 2,
                    top,
                    4 + row * 2,
                    glow(x, top),
                    s + n as u32 * 7,
                );
            }
            for y in top..ground {
                //* Wider to the foot, with a collar at the top and iron bands.
                let half = wide / 2 + (y - top) / 34;
                let collar = i32::from((2..5).contains(&(y - top)));
                for dx in -half - collar..=half + collar {
                    let mut col = body;
                    if (y - top) % 17 == 9 {
                        col = scale(col, 0.6);
                    }
                    let edge = half + collar - dx.abs();
                    if edge == 0 && glow(x, y) * 1.6 > bayer(x + dx, y) {
                        col = mix(col, SMOKE[4], 0.5);
                    }
                    c.set(x + wide / 2 + dx, y, col, 1.0);
                }
            }
        }
    }

    //* The sheds: saw-toothed roofs, and the furnace mouths under them.
    for n in 0..=w / 30 {
        if !st.take() {
            continue;
        }
        let tall = 24 + (rand01(n / 4, 3, s + 8) * 20.0) as i32;
        for lx in 0..30 {
            let x = n * 30 + lx;
            let top = ground - tall - lx * 9 / 30;
            for y in top..ground {
                let mut col = SMOKE[0];
                if y == top {
                    col = mix(col, SMOKE[4], 0.25 + 0.4 * glow(x, y));
                } else if lx >= 27 && y < ground - tall + 1 {
                    //* The glazed side of each tooth, lit from inside.
                    col = scale(EMBER[1], 0.8);
                } else if value_noise(x as f32 * 0.4, y as f32 * 0.12, s + 9) > 0.7 {
                    col = scale(SMOKE[1], 0.85);
                }
                c.set(x, y, col, 1.0);
            }
        }
    }
    for f in &fires {
        if !st.take() {
            continue;
        }
        for dy in 0..17 {
            let half = if dy < 5 { 4 + dy } else { 9 };
            for dx in -half..=half {
                let (x, y) = (f + dx, ground - 17 + dy);
                let deep = 1.0 - (dx.abs() as f32 / 11.0) - (12 - dy).abs() as f32 / 26.0;
                let bar = dx.rem_euclid(5) == 0;
                let k = deep + rand01(x, y, s + 3) * 0.15;
                let col = ramp(&EMBER, if bar { k * 0.4 } else { k }, x, y);
                c.set(x, y, col, 1.0);
            }
        }
    }

    //* The yard: trodden slag, wet, with the fires lying in the puddles.
    for y in ground..h {
        if !st.take() {
            continue;
        }
        let near = (y - ground) as f32 / 34.0;
        for x in 0..w {
            let wet = fbm(x as f32 * 0.035, y as f32 * 0.22, s + 11, 3);
            let grit = rand01(x, y, s + 12) * 0.10;
            let mut k = 0.16 + grit - near.min(1.0) * 0.08;
            if wet > 0.56 {
                let mirrored = glow(x, 2 * ground - y);
                k = 0.30 + 0.55 * mirrored * (1.2 - near).max(0.3);
            }
            c.set(x, y, ramp(&SMOKE, k, x, y), 1.0);
        }
    }

    //* The crane along the yard, a leg to each stretch, and what it has on its hook.
    let beam = ground - 74;
    if st.take() {
        c.fill_rect(0, beam, w, 7, DARK, 1.0);
        c.fill_rect(0, beam, w, 1, SMOKE[3], 0.7);
        for x in 0..w {
            //* Lattice under the beam.
            let z = (x % 14 - 7).abs();
            c.set(x, beam + 7 + z, DARK, 1.0);
            c.set(x, beam + 15, DARK, 1.0);
        }
    }
    for n in 0..=w / 210 {
        if !st.take() {
            continue;
        }
        let x = n * 210 + 14;
        for y in beam..ground + 22 {
            let lean = (y - beam) / 9;
            for leg in [x - lean, x + lean] {
                c.fill_rect(leg - 1, y, 4, 1, DARK, 1.0);
                c.set(leg - 2, y, mix(DARK, SMOKE[4], 0.6 * glow(leg, y)), 1.0);
            }
            if (y - beam) % 22 == 12 {
                c.fill_rect(x - lean, y, lean * 2, 2, DARK, 1.0);
            }
        }
        let hook = x + 78 + (rand01(n, 4, s) * 50.0) as i32;
        c.fill_rect(hook - 6, beam - 4, 13, 5, DARK, 1.0);
        for y in beam + 7..beam + 30 {
            c.set(hook + i32::from(y % 4 < 2), y, DARK, 1.0);
        }
        scrap_bell(c, (hook, beam + 30), 30, 0.0, n, &glow, s);
    }

    //* The heaps: bells on their sides, one on another, the back ones first.
    for n in 0..=w / 130 {
        let at = n * 130 + (rand01(n, 6, s) * 50.0) as i32;
        for (k, (dx, up, big)) in [
            (-14, 24, 24),
            (20, 22, 26),
            (4, 38, 22),
            (-38, 4, 28),
            (42, 2, 27),
            (2, 3, 34),
        ]
        .into_iter()
        .enumerate()
        {
            if !st.take() {
                continue;
            }
            let n = n * 9 + k as i32;
            let r = |i: i32| rand01(n, i, s + 15);
            let side = if r(0) < 0.5 { -1.0 } else { 1.0 };
            let turn = side * (0.7 + r(2) * 1.1);
            let y = ground + 34 - big - up + (r(1) * 5.0) as i32;
            scrap_bell(c, (at + dx, y), big, turn, n, &glow, s);
        }
    }
}

//? Smoke off a chimney: it leans with the wind and comes apart as it goes.
fn plume(c: &mut Canvas, x: i32, top: i32, wide: i32, lit: f32, s: u32) {
    for up in 0..top.min(120) {
        let y = top - up;
        let t = up as f32 / 120.0;
        let sway = (value_noise(up as f32 * 0.05, 0.0, s) - 0.5) * 14.0 * t;
        let mid = x as f32 + 62.0 * t.powf(1.4) + sway;
        let half = wide as f32 * 0.6 + 24.0 * t;
        for px in (mid - half) as i32..=(mid + half) as i32 {
            let off = (px as f32 - mid) / half;
            let puff = fbm(px as f32 * 0.09, (y as f32 + off.abs() * 9.0) * 0.09, s, 3);
            let thick = (1.0 - off * off) * (1.15 - t) + (puff - 0.5) * 1.3;
            if thick > 0.25 + bayer(px, y) * 0.35 {
                //* Lit on the side of it the fires are.
                let k = 0.24 + 0.24 * puff + (0.18 + 0.3 * lit) * (-off).max(0.0);
                c.set(px, y, ramp(&SMOKE, k, px, y), 1.0);
            }
        }
    }
}

//? A bell brought in to be melted: hung or thrown at `turn`, cracked, a piece gone.
fn scrap_bell(
    c: &mut Canvas,
    (x, y): (i32, i32),
    high: i32,
    turn: f32,
    n: i32,
    glow: &impl Fn(i32, i32) -> f32,
    s: u32,
) {
    let (sin, cos) = turn.sin_cos();
    let hf = high as f32;
    let (cx, cy) = (x as f32, y as f32 + hf / 2.0);
    let inside = |px: i32, py: i32| -> Option<(f32, f32)> {
        let (dx, dy) = (px as f32 - cx, py as f32 - cy);
        let (bx, by) = (dx * cos + dy * sin, -dx * sin + dy * cos);
        let t = by / hf + 0.5;
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        let half = profile(t) * hf;
        let gone = t > 0.72 && (bx / half - (rand01(n, 7, s) - 0.5) * 1.4).abs() < (t - 0.72) * 1.3;
        (bx.abs() <= half && !gone).then_some((bx / half, t))
    };
    for py in y - high / 3..=y + high * 4 / 3 {
        for px in x - high..=x + high {
            let Some((across, t)) = inside(px, py) else {
                continue;
            };
            let warm = glow(px, py);
            //* Round: lit along one flank, gone to nothing at the other.
            let turned = across * cos + (t - 0.5) * sin;
            let round = (1.0 - (across + 0.35).powi(2)).max(0.0);
            let mut col = ramp(&BRONZE, 0.12 + 0.42 * round * (0.6 + warm), px, py);
            if (0.78..0.82).contains(&t) || (0.24..0.28).contains(&t) {
                col = scale(col, 0.5);
            } else if t > 0.93 {
                col = scale(col, 1.5);
            }
            let bare = |dx: i32, dy: i32| inside(px + dx, py + dy).is_none();
            if bare(0, -1) {
                col = mix(
                    BRONZE[2],
                    SMOKE[5],
                    0.2 + 0.8 * warm * (1.0 - turned.abs() * 0.5),
                );
            } else if bare(-1, 0) || bare(1, 0) || bare(0, 1) {
                col = DARK;
            }
            c.set(px, py, col, 1.0);
        }
    }
}

//? A half bell sawn out of board, hung by its crown: straight down one side, the bell's own
//? line down the other.
fn template(c: &mut Canvas, x: i32, y: i32, high: i32, col: impl Fn(&Canvas, i32, i32) -> Rgb) {
    for dy in 0..high {
        let half = (profile(dy as f32 / high as f32) * high as f32) as i32;
        for dx in 0..half.max(2) {
            let hole = (dx - 4).pow(2) + (dy - high / 6 - 2).pow(2) < 5;
            if !hole {
                let col = col(c, x + dx, y + dy);
                c.set(x + dx, y + dy, col, 1.0);
            }
        }
    }
}

fn plate(x: i32, y: i32, s: u32) -> Rgb {
    let row = y.div_euclid(PLATE_H);
    let x = x + (row & 1) * PLATE_W / 2;
    let (ix, iy) = (x.rem_euclid(PLATE_W), y.rem_euclid(PLATE_H));
    let n = x.div_euclid(PLATE_W);
    //* Rolled metal: long faint streaks, a cloud of soot, green where water ran.
    let streak = value_noise(x as f32 * 0.02, y as f32 * 0.7, s) * 0.10;
    let soot = fbm(x as f32 * 0.014, y as f32 * 0.018, s + 3, 3);
    let k = 0.40 + 0.09 * rand01(n, row, s + 4) + streak - 0.24 * soot;
    let mut col = scale(PLATE, k);
    let run = fbm(x as f32 * 0.09, y as f32 * 0.02, s + 8, 3);
    if run > 0.62 {
        col = mix(col, scale(GREEN, 0.42), ((run - 0.62) * 3.0).min(0.55));
    }
    if ix == 0 || iy == 0 {
        return scale(col, 0.32);
    }
    if ix == 1 || iy == 1 {
        return scale(col, 1.5);
    }
    if ix == PLATE_W - 1 || iy == PLATE_H - 1 {
        return scale(col, 0.7);
    }
    //* Rivets down the seams.
    let (rx, ry) = (ix.min(PLATE_W - ix) - 6, iy.rem_euclid(20) - 10);
    match (rx, ry) {
        (0, 0) => scale(col, 1.9),
        (0 | 1, 0 | 1) => scale(col, 0.55),
        _ => col,
    }
}

//? How deep a line is cut at a point: kept beside the wall, and only then worked into it.
fn cut(depth: &mut Canvas, x: i32, y: i32, k: f32, s: u32) {
    let worn = 0.55 + 0.7 * value_noise(x as f32 * 0.09, y as f32 * 0.09, s);
    if let Some((burnish, before)) = depth.get(x, y) {
        depth.set(x, y, burnish, before.max((k * worn).min(1.0)));
    }
}

//? Metal rubbed bright inside a drawing: kept as the depth canvas's colour.
fn burnish(depth: &mut Canvas, x: i32, y: i32, k: f32) {
    if let Some((before, d)) = depth.get(x, y) {
        depth.set(x, y, [before[0].max(k); 3], d);
    }
}

//? The drawings, worked into the plates. Each plate carries its own piece: they were taken
//? down and put back since, never quite true, and some were melted and new ones hung.
fn engrave(c: &mut Canvas, depth: &Canvas, s: u32, st: &mut Steps) {
    for y in 0..c.h as i32 {
        if !st.take() {
            continue;
        }
        for x in 0..c.w as i32 {
            let row = y.div_euclid(PLATE_H);
            let px = x + (row & 1) * PLATE_W / 2;
            let (n, ix, iy) = (
                px.div_euclid(PLATE_W),
                px.rem_euclid(PLATE_W),
                y.rem_euclid(PLATE_H),
            );
            let edge = ix.min(PLATE_W - 1 - ix).min(iy).min(PLATE_H - 1 - iy);
            let rivet = (5..=8).contains(&ix.min(PLATE_W - ix)) && (9..=12).contains(&(iy % 20));
            if edge < 2 || rivet || rand01(n, row, s + 31) < 0.12 {
                continue;
            }
            let off = |k: u32| (rand01(n, row, s + k) * 5.0) as i32 - 2;
            let (sx, sy) = (x + off(32), y + off(33));
            let at = |dx: i32, dy: i32| depth.get(sx + dx, sy + dy).map_or(0.0, |d| d.1);
            let Some((mut col, a)) = c.get(x, y) else {
                continue;
            };
            if a == 0.0 {
                continue;
            }
            //* Soot fills the cuts low down and in the corners; there they all but close.
            let soot = fbm(x as f32 * 0.03, y as f32 * 0.03, s + 34, 3);
            let clean = (1.55 - 1.1 * soot).clamp(0.3, 1.0);
            let rubbed = depth.get(sx, sy).map_or(0.0, |d| d.0[0]);
            if rubbed > 0.0 {
                let brushed = value_noise((x - y) as f32 * 0.5, (x + y) as f32 * 0.05, s);
                col = scale(col, 1.0 + rubbed * clean * (0.55 + 0.6 * brushed));
            }
            let (here, above) = (at(0, 0) * clean, at(0, -1).max(at(-1, 0) * 0.7) * clean);
            if here > 0.05 {
                col = scale(col, 1.0 - 0.82 * here);
            } else if above > 0.05 {
                //* The lip under a cut, turned up to the lamps.
                col = scale(col, 1.0 + 1.9 * above);
            }
            c.set(x, y, col, 1.0);
        }
    }
}

fn line(c: &mut Canvas, a: (f32, f32), b: (f32, f32), dash: i32, k: f32, s: u32) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i32;
    for i in 0..=n {
        if dash > 0 && i % (dash + 3) >= dash {
            continue;
        }
        let t = i as f32 / n as f32;
        let at = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        cut(c, at.0.round() as i32, at.1.round() as i32, k, s);
    }
}

fn arc(c: &mut Canvas, at: (f32, f32), r: f32, from: f32, to: f32, k: f32, s: u32) {
    let n = ((to - from).abs() * r).ceil().max(1.0) as i32;
    let mut last = (i32::MIN, 0);
    for i in 0..=n {
        let a = from + (to - from) * i as f32 / n as f32;
        let p = (
            (at.0 + a.cos() * r).round() as i32,
            (at.1 + a.sin() * r).round() as i32,
        );
        if p != last {
            cut(c, p.0, p.1, k, s);
        }
        last = p;
    }
}

//? A bell drawn as founders draw one: its line on the left, cut through on the right to show
//? how thick the metal is, a centre line, and its height and mouth measured off.
fn bell_drawing(c: &mut Canvas, cx: i32, top: i32, high: i32, k: f32, s: u32) {
    let (x0, y0, hf) = (cx as f32, top as f32, high as f32);
    let at = |t: f32, side: f32, inset: f32| {
        (x0 + side * (profile(t) * hf - inset).max(0.0), y0 + t * hf)
    };
    let thick = |t: f32| hf * (0.035 + 0.055 * t.powi(4));
    let steps = high;
    //* The metal of the bell, where it is cut through, rubbed bright; the rest a little.
    for dy in high / 10..high {
        let t = dy as f32 / hf;
        let half = profile(t) * hf;
        for dx in -half as i32..half as i32 {
            let inside = dx as f32 > half - thick(t);
            burnish(c, cx + dx, top + dy, k * if inside { 1.0 } else { 0.42 });
        }
    }
    for i in 0..steps {
        let (t, u) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
        //* The bell's own line is the deepest: two passes of the tool.
        for w in [0.0, 1.0] {
            line(c, at(t, -1.0, w), at(u, -1.0, w), 0, k * 1.3, s);
            line(c, at(t, 1.0, w), at(u, 1.0, w), 0, k * 1.3, s);
        }
        if t > 0.1 {
            let (a, b) = (at(t, 1.0, thick(t)), at(u, 1.0, thick(u)));
            line(c, a, b, 0, k, s);
            //* Hatched where it is cut through.
            if i % 5 == 0 {
                let out = at(t, 1.0, 0.0);
                line(c, a, (out.0, out.1 - thick(t) * 0.8), 0, k * 0.55, s);
            }
        }
    }
    let lip = profile(1.0) * hf;
    for w in [0.0, 1.0] {
        let y = y0 + hf - w;
        line(c, (x0 - lip, y), (x0 + lip, y), 0, k * 1.3, s);
    }
    for t in [0.2, 0.24, 0.74, 0.78] {
        line(c, at(t, -1.0, 0.0), (x0, y0 + t * hf), 0, k * 0.6, s);
    }
    line(c, (x0, y0 - 14.0), (x0, y0 + hf + 12.0), 7, k * 0.8, s);
    //* The arcs its line was struck with.
    let r = hf * 0.92;
    arc(
        c,
        (x0 - lip - hf * 0.62, y0 + hf * 0.44),
        r * 0.7,
        -0.55,
        0.5,
        k * 0.4,
        s,
    );
    arc(
        c,
        (x0, y0 + hf),
        lip,
        std::f32::consts::PI,
        std::f32::consts::TAU,
        k * 0.35,
        s,
    );
    //* Its height and the width of its mouth.
    let (mx, my) = (x0 - lip - 13.0, y0 + hf + 9.0);
    line(c, (mx, y0), (mx, y0 + hf), 0, k * 0.7, s);
    line(c, (x0 - lip, my), (x0 + lip, my), 0, k * 0.7, s);
    for i in 0..=8 {
        let long = if i % 4 == 0 { 4.0 } else { 2.0 };
        let y = y0 + hf * i as f32 / 8.0;
        line(c, (mx - long, y), (mx, y), 0, k * 0.7, s);
        let x = x0 - lip + 2.0 * lip * i as f32 / 8.0;
        line(c, (x, my), (x, my + long), 0, k * 0.7, s);
    }
}

//? A pair of dividers as tall as a man, leaning on the wall.
fn dividers(c: &mut Canvas, x: i32, floor: i32, high: i32) {
    let top = floor - high;
    for (spread, k) in [(high / 4, 1.0), (-high / 9, 0.75)] {
        for dy in 0..high {
            let t = dy as f32 / high as f32;
            let px = x + (spread as f32 * t) as i32;
            let wide = if t > 0.92 { 1 } else { 3 };
            c.fill_rect(px, top + dy, wide, 1, scale(IRON, k * 0.8), 1.0);
            c.set(px, top + dy, scale(IRON, k * 1.7), 1.0);
        }
    }
    for dx in -9..=12i32 {
        c.set(
            x + dx,
            top + high * 2 / 5 + dx * dx / 40,
            scale(PLATE, 1.1),
            1.0,
        );
    }
    for dy in -4..=4i32 {
        for dx in -4..=4i32 {
            if dx * dx + dy * dy < 18 {
                let k = 1.1 - 0.09 * (dx + dy) as f32;
                c.set(x + 1 + dx, top + dy, scale(PLATE, k), 1.0);
            }
        }
    }
}

pub(super) fn paint_back(c: &mut Canvas, light: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(172);
    let (wi, hi) = (c.w as i32, c.h as i32);
    let (ox, ow, ot, sill) = OPEN;
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        let (storey, ly) = (y.div_euclid(STOREY), y.rem_euclid(STOREY));
        for x in 0..wi {
            let (bay, lx) = (x.div_euclid(BAY), x.rem_euclid(BAY));
            let mut col = plate(x, y, s);
            if is_open(bay, storey) && ly < LEDGE {
                let out = (ox - lx)
                    .max(lx - (ox + ow - 1))
                    .max(ot - ly)
                    .max(ly - (sill - 1));
                if out <= 0 {
                    if ly >= sill - 5 {
                        //* The sill's own top, worn, with soot blown in on it.
                        let k = if ly == sill - 5 { 1.5 } else { 0.7 };
                        let soot = 0.6 + 0.4 * value_noise(x as f32 * 0.12, 0.0, s + 6);
                        c.set(x, y, scale(IRON, k * soot), 1.0);
                    } else if lx > ox + ow - 7 || ly < ot + 5 {
                        c.set(x, y, scale(PLATE, 0.16), 1.0);
                    }
                    continue;
                }
                if out < 8 {
                    let bolt = out == 4 && (lx + ly) % 16 < 2;
                    let k = match out {
                        1 | 7 => 0.35,
                        _ if bolt => 1.9,
                        2 => 1.35,
                        _ => 0.85,
                    };
                    col = scale(IRON, k);
                }
            }
            match ly - LEDGE {
                0 => col = scale(IRON, 1.5),
                1..=4 => col = scale(IRON, 0.8),
                5 | 6 => col = scale(DARK, 1.2),
                7.. => col = scale(col, 0.6),
                _ => {}
            }
            c.set(x, y, col, 1.0);
        }
    }

    //* Worked out on the lamps' canvas, which is still dark, and wiped off it after.
    for storey in 0..=hi / STOREY {
        let floor = storey * STOREY + LEDGE;
        for bay in 0..=wi / BAY {
            let x = bay * BAY;
            let r = |k: i32| rand01(bay * 5 + k, storey, s + 20);
            if is_open(bay, storey) {
                continue;
            }
            //* An old drawing under the new one, nearly worn away.
            if st.take() {
                let high = 90 + (r(1) * 50.0) as i32;
                let x = x + 74 + (r(2) * 30.0) as i32;
                bell_drawing(light, x, floor - high - 40, high, 0.45, s);
            }
            if st.take() {
                let high = 140 + (r(3) * 22.0) as i32;
                bell_drawing(light, x + 160, floor - high - 26, high, 1.0, s);
            }
        }
    }
    engrave(c, light, s, st);
    for y in 0..hi {
        if st.take() {
            for x in 0..wi {
                light.clear(x, y);
            }
        }
    }

    let mut lamps = Vec::new();
    for storey in 0..=hi / STOREY {
        let top = storey * STOREY;
        let floor = top + LEDGE;
        for bay in 0..=wi / BAY {
            let x = bay * BAY;
            lamps.push((x + 24, top + 84));
            if is_open(bay, storey) {
                if st.take() {
                    dividers(c, x + ox + ow + 24, floor, 104);
                }
                continue;
            }
            let r = |k: i32| rand01(bay * 5 + k, storey, s + 20);
            if r(4) < 0.6 && st.take() {
                let high = 58 + (r(5) * 26.0) as i32;
                let (tx, ty) = (x + 34, floor - high);
                template(c, tx, ty, high, |_, x, y| {
                    let grain = value_noise(x as f32 * 0.5, y as f32 * 0.06, s) * 0.35;
                    let edge = if x == tx { 0.35 } else { 0.0 };
                    scale(WOOD, 0.42 + grain + edge)
                });
            }
        }
    }

    for &(x, y) in &lamps {
        if !st.take() {
            continue;
        }
        const R: i32 = 128;
        for dy in -R..=R {
            for dx in -R..=R {
                let reach = if dy > 0 { 0.75 } else { 1.4 };
                let d = (dx as f32 / R as f32).hypot(dy as f32 * reach / R as f32);
                let a = 0.30 * (1.0 - d).max(0.0).powi(2);
                if a > 0.004
                    && let Some((_, before)) = light.get(x + dx, y + dy)
                {
                    light.set(x + dx, y + dy, LAMP, (before + a).min(0.5));
                }
            }
        }
    }
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        for x in 0..wi {
            if let (Some((col, a)), Some((_, l))) = (c.get(x, y), light.get(x, y))
                && a > 0.0
                && l > 0.0
            {
                let lit = add(scale(col, 1.0 + l * 2.2), scale(LAMP, l * 0.34));
                c.set(x, y, lit, 1.0);
            }
        }
    }
    for (x, y) in lamps {
        if !st.take() {
            continue;
        }
        //* On a bracket, turned at the wall to read the drawings by.
        c.fill_rect(x - 9, y - 9, 11, 2, scale(IRON, 1.3), 1.0);
        c.fill_rect(x - 10, y - 13, 2, 12, scale(IRON, 0.9), 1.0);
        for (row, half) in [(0, 2), (1, 4), (2, 6), (3, 7)] {
            c.fill_rect(x - half, y - 7 + row, half * 2, 1, scale(IRON, 1.5), 1.0);
        }
        c.fill_rect(x - 4, y - 3, 8, 3, LAMP, 1.0);
        c.fill_rect(x - 2, y - 3, 4, 3, FLAME, 1.0);
    }
}

fn number(c: &mut Canvas, n: usize, cx: i32, y: i32, big: i32) {
    let text = n.to_string();
    let wide = text.len() as i32 * 6 * big - big;
    for (i, ch) in text.chars().enumerate() {
        let Some(rows) = glyph(ch) else {
            continue;
        };
        for (ry, row) in rows.iter().enumerate() {
            for (rx, dot) in row.bytes().enumerate() {
                if dot == b'#' {
                    let x = cx - wide / 2 + (i as i32 * 6 + rx as i32) * big;
                    let y = y + ry as i32 * big;
                    c.fill_rect(x, y + 1, big, big, DARK, 0.8);
                    c.fill_rect(x, y, big, big, CHALK, 0.62);
                }
            }
        }
    }
}

//? The measures, cut into the stone wherever the level has something to measure: along the
//? floors, up the walls, and under every gap she can jump.
pub(super) fn paint_measures(
    c: &mut Canvas,
    (cols, rows): (i32, i32),
    hooks: &[(i32, i32)],
    solid: impl Fn(i32, i32) -> bool,
    st: &mut Steps,
) {
    let mark = |c: &mut Canvas, x: i32, y: i32, w: i32, h: i32| {
        c.fill_rect(x + i32::from(h > w), y + i32::from(w > h), w, h, DARK, 0.7);
        c.fill_rect(x, y, w, h, CHALK, 0.5);
    };
    for cy in 1..rows {
        if !st.take() {
            continue;
        }
        let mut cx = 1;
        while cx < cols - 1 {
            if solid(cx, cy) && !solid(cx, cy - 1) {
                let long = if cx % 5 == 0 { 9 } else { 4 };
                mark(c, cx * TILE, cy * TILE + 4, 1, long);
            }
            //* A gap: open here, floor on both sides level with it, and a bottom to write on.
            let open = |x: i32| !solid(x, cy) && !solid(x, cy - 1);
            let wide = (cx..cols).take_while(|x| open(*x)).count() as i32;
            let brink = |x: i32| solid(x, cy) && !solid(x, cy - 1);
            if (2..=14).contains(&wide) && brink(cx - 1) && brink(cx + wide) {
                let bottom = (cy..cy + 6).find(|y| solid(cx + wide / 2, *y));
                if let Some(bottom) = bottom {
                    let y = bottom * TILE + 13;
                    let (from, to) = (cx * TILE, (cx + wide) * TILE);
                    let mid = (from + to) / 2;
                    mark(c, from, y, (to - from) / 2 - 11, 1);
                    mark(c, mid + 11, y, (to - from) / 2 - 11, 1);
                    for x in [from, to - 1] {
                        mark(c, x, y - 4, 1, 9);
                    }
                    number(c, wide as usize, mid, y - 7, 2);
                }
            }
            cx += wide.max(1);
        }
    }
    //* Up a wall, counted from the floor at its foot.
    for cx in 2..cols - 2 {
        if !st.take() {
            continue;
        }
        for way in [-1, 1] {
            let face = |y: i32| solid(cx, y) && !solid(cx + way, y);
            let mut cy = rows - 1;
            while cy > 0 {
                let tall = (0..=cy).rev().take_while(|y| face(*y)).count() as i32;
                if tall >= 8 {
                    let foot = (cy + 1..rows)
                        .find(|y| solid(cx + way, *y))
                        .unwrap_or(cy + 1);
                    for y in cy - tall + 1..=cy {
                        let up = foot - y;
                        let long = if up % 5 == 0 { 9 } else { 4 };
                        let edge = if way > 0 {
                            (cx + 1) * TILE - long - 2
                        } else {
                            cx * TILE + 2
                        };
                        mark(c, edge, y * TILE, long, 1);
                        //* A thin wall has its number once, in the middle, for both its faces.
                        let thick = (0..4).take_while(|k| solid(cx - way * k, y)).count() as i32;
                        if up % 5 == 0 && (thick > 3 || way > 0) {
                            let x = match thick {
                                4.. if way > 0 => edge - 9,
                                4.. => edge + long + 9,
                                _ => (cx + 1) * TILE - thick * TILE / 2,
                            };
                            number(c, up as usize, x, y * TILE - 3, 1);
                        }
                    }
                }
                cy -= tall.max(1);
            }
        }
    }
    //* How far apart the hooks hang, on the vault over them.
    for pair in hooks.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let over = (0..a.1 / TILE).rev().find(|y| solid(a.0 / TILE, *y));
        let (Some(over), true) = (over, st.take()) else {
            continue;
        };
        let y = over * TILE + 5;
        let mid = (a.0 + b.0) / 2;
        mark(c, a.0, y, mid - 11 - a.0, 1);
        mark(c, mid + 11, y, b.0 - mid - 11, 1);
        for x in [a.0, b.0] {
            mark(c, x, y - 4, 1, 9);
        }
        number(c, ((b.0 - a.0) / TILE) as usize, mid, y - 7, 2);
    }
}
