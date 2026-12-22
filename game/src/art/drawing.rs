/**--------------------------------------------------------------------------------
 *!  The drawing floor: the workshop's tuning room.
 *?  Where the foundry drew its bells, full size, before it cast them. The walls are plates
 *?  of dark bronze with the drawings scratched into them, one over another; through the
 *?  openings hang the wooden templates they were cut to. The floor has the foundry's own
 *?  measures cut in it: a notch each cell, a longer one every fifth, and the width of a gap
 *?  under it. Those are read off the level, so they stay true when the room is changed.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, Steps, add, fbm, mix, rand01, rgb, scale, value_noise};
use super::font::glyph;
use super::world::{TILE, ramp};

const PLATE: Rgb = rgb(92, 66, 38);
const GREEN: Rgb = rgb(70, 92, 70);
const CHALK: Rgb = rgb(222, 214, 192);
const IRON: Rgb = rgb(62, 60, 56);
const WOOD: Rgb = rgb(116, 84, 52);
const LAMP: Rgb = rgb(255, 206, 138);
const FLAME: Rgb = rgb(255, 242, 206);
const DARK: Rgb = rgb(14, 11, 9);

//? Dust in lamplight.
const HAZE: [Rgb; 5] = [
    rgb(20, 18, 16),
    rgb(38, 34, 28),
    rgb(64, 56, 43),
    rgb(98, 86, 62),
    rgb(140, 122, 86),
];

const BAY: i32 = 264;
const STOREY: i32 = 262;
const LEDGE: i32 = 246;
const PLATE_W: i32 = 88;
const PLATE_H: i32 = 82;
//? The opening in every third bay: its left edge, width and top.
const OPEN: (i32, i32, i32) = (62, 140, 58);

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

//? The far loft: templates on their pegs, row behind row.
pub(super) fn paint_far(c: &mut Canvas, seed: u32, st: &mut Steps) {
    const ROW: i32 = 104;
    let s = seed.wrapping_add(171);
    let (w, h) = (c.w as i32, c.h as i32);
    for y in 0..h {
        if !st.take() {
            continue;
        }
        let t = y.rem_euclid(ROW) as f32 / ROW as f32;
        for x in 0..w {
            let pool = (1.0 - ((x - 45).rem_euclid(90) - 45).abs() as f32 / 52.0).max(0.0);
            let dust = fbm(x as f32 * 0.03, y as f32 * 0.05, s, 3) * 0.2 - 0.1;
            c.set(
                x,
                y,
                ramp(&HAZE, 0.3 + 0.5 * pool * (1.0 - t * 0.6) + dust, x, y),
                1.0,
            );
        }
    }
    for row in 0..=h / ROW {
        let top = row * ROW;
        for (back, k, peg) in [(true, 0.62, 12), (false, 0.34, 18)] {
            let mut x = -(rand01(row, i32::from(back), s) * 30.0) as i32;
            let mut n = 0;
            while x < w {
                let high = 34 + (rand01(n, row, s + 1 + i32::from(back) as u32) * 38.0) as i32;
                if st.take() {
                    template(c, x, top + peg, high, |c, x, y| {
                        let under = c.get(x, y).map_or(HAZE[1], |p| p.0);
                        scale(under, k)
                    });
                }
                x += high / 2 + 10 + (rand01(n, row, s + 5) * 14.0) as i32;
                n += 1;
            }
            if st.take() {
                c.fill_rect(0, top + peg - 4, w, 2, scale(HAZE[0], 0.8), 1.0);
            }
        }
        if st.take() {
            c.fill_rect(0, top, w, 5, scale(HAZE[0], 0.7), 1.0);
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
    let (ox, ow, ot) = OPEN;
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        let (storey, ly) = (y.div_euclid(STOREY), y.rem_euclid(STOREY));
        for x in 0..wi {
            let (bay, lx) = (x.div_euclid(BAY), x.rem_euclid(BAY));
            let mut col = plate(x, y, s);
            if is_open(bay, storey) && ly < LEDGE {
                let out = (ox - lx).max(lx - (ox + ow - 1)).max(ot - ly);
                if out <= 0 {
                    if lx > ox + ow - 7 || ly < ot + 5 {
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
