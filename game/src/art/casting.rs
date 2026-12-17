/**--------------------------------------------------------------------------------
 *!  The casting floor (step 14, LEVELS.md floor 5): nothing is poured here any more. Ash
 *?  and cold iron, and the great bell.
 *?  The bell hangs in the plane she walks in, behind the galleries: crown at the top of
 *?  the floor, its mouth open over the last of it. It is days out of the mould and has not
 *?  cooled: gold at the crown, hotter all the way down to the lip, and the only light there
 *?  is. Cast round it, one storey apart, what it is for, and that burns brightest.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, Steps, fbm, hash, mix, rand01, rgb, scale, value_noise};
use super::font;
use super::tuner::{disc, fill_polygon, line};
use super::world::ramp;

const ASH: [Rgb; 8] = [
    rgb(9, 8, 9),
    rgb(16, 15, 16),
    rgb(26, 24, 25),
    rgb(40, 37, 36),
    rgb(59, 55, 51),
    rgb(86, 80, 72),
    rgb(124, 116, 103),
    rgb(172, 163, 146),
];
//? New bronze, bright as it will ever be, and the same still hot.
const GOLD: [Rgb; 8] = [
    rgb(38, 22, 16),
    rgb(74, 44, 22),
    rgb(120, 76, 30),
    rgb(166, 112, 42),
    rgb(206, 150, 60),
    rgb(236, 188, 90),
    rgb(250, 220, 140),
    rgb(255, 244, 204),
];
const HOT: [Rgb; 8] = [
    rgb(74, 18, 12),
    rgb(132, 34, 12),
    rgb(192, 60, 16),
    rgb(236, 98, 26),
    rgb(255, 144, 48),
    rgb(255, 188, 88),
    rgb(255, 224, 148),
    rgb(255, 248, 220),
];
const IRON: Rgb = rgb(62, 59, 62);
const POLE: Rgb = rgb(46, 34, 28);

//? The bell: its middle, and the heights of its crown and lip, in cells.
pub const MIDDLE: f32 = 62.0;
pub const CROWN: f32 = 18.0;
pub const LIP: f32 = 118.0;
//? What is cast round it: each line, the height of it, and how big a letter's dot is.
const WORDS: [(&str, f32, f32); 2] = [("SO THAT I MAY", 48.6, 8.0), ("HEAR IT", 82.2, 11.0)];
//* How far the lip's near side hangs below its ends: she sees it from a little above.
const SAG: f32 = 20.0;

//? Half its width in pixels at a height, `None` above the crown and below the lip.
pub fn half(y: f32) -> Option<f32> {
    let t = (y / 16.0 - CROWN) / (LIP - CROWN);
    if !(0.0..=1.0).contains(&t) {
        return None;
    }
    //* Shoulder, waist, and the flare to the lip.
    let shoulder = (t / 0.10).min(1.0);
    let round = (1.0 - (1.0 - shoulder).powi(2)).sqrt();
    let flare = 1.0 + 0.16 * t + 0.50 * ((t - 0.62).max(0.0) / 0.38).powf(1.8);
    Some(16.0 * 26.0 * round * flare)
}

fn letter(x: f32, y: f32) -> Option<bool> {
    for (text, row, dot) in WORDS {
        let (w, h) = (text.len() as f32 * 6.0 - 1.0, 7.0);
        let u = (x - MIDDLE * 16.0) / dot + w / 2.0;
        let v = (y - row * 16.0) / dot + h / 2.0;
        if (-1.0..h + 1.0).contains(&v) {
            let on = u >= 0.0
                && v >= 0.0
                && text
                    .chars()
                    .nth((u / 6.0) as usize)
                    .is_some_and(|c| font::dot(c, (u % 6.0) as i32, v as i32));
            return Some(on);
        }
    }
    None
}

//? How hot it still is at a height, 0 at the crown to 1 at the lip.
fn heat(t: f32) -> f32 {
    0.06 + 0.94 * t.clamp(0.0, 1.0).powf(1.7)
}

//? The great bell at a pixel of the floor.
pub(super) fn bell(x: i32, y: i32, s: u32) -> Option<Rgb> {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    let dx = fx - MIDDLE * 16.0;
    //? The one rope, as thick as she is tall, and the lugs it is made fast to.
    if fy < (CROWN + 0.4) * 16.0 {
        if dx.abs() < 52.0 && fy > (CROWN - 3.4) * 16.0 {
            let lug = (dx.abs() - 34.0).abs() < 11.0 || fy < (CROWN - 2.2) * 16.0;
            if lug {
                return Some(ramp(&GOLD, 0.46 - dx / 190.0, x, y));
            }
        }
        if dx.abs() < 11.0 {
            let strand = ((fy * 0.16 + dx * 0.22).sin() * 0.5 + 0.5) * (1.0 - (dx / 12.0).powi(2));
            return Some(mix(rgb(34, 27, 22), rgb(150, 122, 84), strand * 0.9));
        }
        return None;
    }
    let lip = LIP * 16.0;
    let half = half(fy.min(lip - 0.5))?;
    let n = dx / half;
    if n.abs() > 1.0 {
        return None;
    }
    let z = (1.0 - n * n).sqrt();
    let edge = lip + SAG * z;
    if fy > edge {
        return None;
    }
    let t = (fy / 16.0 - CROWN) / (LIP - CROWN);
    let hot = heat(t);
    //* A dark line round it, so that it stands clear of what is behind.
    if half - dx.abs() < 2.0 {
        return Some(mix(GOLD[0], HOT[1], hot));
    }
    //? Round and bright: a broad shine down the left, a thin one at the right.
    let mut l = 0.19 + 0.37 * z - 0.13 * n;
    l += 0.22 * (-((n + 0.44) / 0.10).powi(2)).exp();
    l += 0.12 * (-((n - 0.72) / 0.05).powi(2)).exp();
    let skin = fbm(n.asin() * 16.0, fy * 0.012, s + 2, 3) - 0.5;
    l += skin * 0.14;
    for (at, deep) in [
        (0.10, 6.0),
        (0.125, 3.0),
        (0.50, 4.0),
        (0.765, 6.0),
        (0.79, 3.0),
        (0.90, 8.0),
    ] {
        let d = (t - at) * (LIP - CROWN) * 16.0;
        if (0.0..deep).contains(&d) {
            l += 0.17;
        } else if (deep..deep + 4.0).contains(&d) {
            l -= 0.20;
        }
    }
    //? The letters: lit from inside, with a shadow under each so they stand off it.
    if let Some(on) = letter(fx, fy) {
        if on {
            let rim = letter(fx + 2.0, fy + 2.0) != Some(true);
            return Some(if rim { HOT[5] } else { HOT[7] });
        }
        if letter(fx - 3.0, fy - 4.0) == Some(true) {
            l -= 0.30;
        } else if letter(fx + 3.0, fy + 3.0) == Some(true)
            || letter(fx - 3.0, fy + 3.0) == Some(true)
        {
            l += 0.10;
        }
    }
    //? The near lip, thick, and nearly running.
    let up = edge - fy;
    if up < 30.0 {
        let round = 1.0 - ((up - 17.0) / 15.0).powi(2);
        l = 0.30 + 0.50 * round.max(0.0) * z - 0.10 * n;
    }
    //* A little under its full light, or nothing can be read in front of it.
    let l = l * 0.88;
    let cold = ramp(&GOLD, l, x, y);
    let warm = ramp(&HOT, l + 0.05, x, y);
    let mut col = mix(cold, warm, hot);
    //* Black scale off the mould, in flakes, gone where it is hottest.
    let flake =
        value_noise(fx * 0.09, fy * 0.13, s + 4) + 0.25 * value_noise(fx * 0.3, fy * 0.3, s + 5);
    if flake > 1.03 + 0.10 * hot {
        col = mix(col, GOLD[0], 0.62);
    }
    Some(col)
}

//? Its light on what stands before it: how much reaches a place.
pub(super) fn shine(x: i32, y: i32) -> f32 {
    let (fx, fy) = (x as f32, y as f32);
    let y0 = fy.clamp((CROWN + 4.0) * 16.0, LIP * 16.0 - 1.0);
    let away = ((fx - MIDDLE * 16.0).abs() - half(y0).unwrap_or(0.0)).max(0.0);
    let past = (fy - LIP * 16.0).max(0.0);
    let t = (y0 / 16.0 - CROWN) / (LIP - CROWN);
    (0.35 + 0.65 * heat(t)) * (-away.hypot(past) / 170.0).exp()
}

//? Where it glows, for the live light: place, how wide, how strong.
pub(super) fn glows(time: f32) -> Vec<(engine::Vec2, f32, f32)> {
    let beat = |k: f32| 0.88 + 0.12 * (time * 0.9 + k).sin();
    let mut out = Vec::new();
    for (text, row, dot) in WORDS {
        let from = MIDDLE * 16.0 - (text.len() as f32 * 6.0 - 1.0) * dot / 2.0;
        for (k, _) in text.chars().enumerate().filter(|(_, c)| *c != ' ') {
            let x = from + (k as f32 * 6.0 + 2.5) * dot;
            let at = engine::Vec2::new(x, row * 16.0);
            out.push((at, dot * 7.0, 0.16 * beat(k as f32 * 0.7)));
        }
    }
    let wide = half(LIP * 16.0 - 1.0).unwrap_or(0.0);
    for k in -8..=8 {
        let n = k as f32 / 8.5;
        let y = LIP * 16.0 + SAG * (1.0 - n * n).sqrt() - 14.0;
        let at = engine::Vec2::new(MIDDLE * 16.0 + n * wide, y);
        out.push((at, 120.0, 0.14 * beat(k as f32)));
    }
    out
}

//? Scaffolding lashed up in front of the bell, behind the galleries.
pub(super) fn scaffold(x: i32, y: i32, s: u32) -> Option<Rgb> {
    const APART: i32 = 176;
    const LIFT: i32 = 112;
    let n = x.div_euclid(APART);
    if hash(n, y.div_euclid(LIFT * 4), s + 9).is_multiple_of(5) {
        return None;
    }
    let lx = x.rem_euclid(APART);
    let ly = y.rem_euclid(LIFT);
    let lean = (value_noise(y as f32 * 0.004, n as f32, s) * 5.0) as i32;
    let wood = |u: i32| {
        let grain = value_noise(x as f32 * 0.4, y as f32 * 0.06, s + 10);
        scale(POLE, 1.35 - 0.22 * u as f32 + 0.3 * grain)
    };
    if (lean..lean + 4).contains(&lx) {
        return Some(wood(lx - lean));
    }
    //* Lashings where a rail crosses a pole.
    if (lean - 2..lean + 6).contains(&lx) && (0..7).contains(&ly) {
        return Some(if (lx + ly) % 3 == 0 {
            rgb(60, 50, 40)
        } else {
            rgb(112, 98, 76)
        });
    }
    if (2..5).contains(&ly) {
        return Some(wood(ly - 2));
    }
    None
}

pub(super) fn paint_far(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(181);
    let (w, h) = (c.w, c.h);
    const ROW: i32 = 150;
    for y in 0..h as i32 {
        if !st.take() {
            continue;
        }
        for x in 0..w as i32 {
            let (fx, fy) = (x as f32, y as f32);
            let deep = fy / h as f32;
            let dust = fbm(fx * 0.010, fy * 0.016, s + 1, 4) - 0.5;
            let mut t = 0.30 - 0.10 * deep + dust * 0.34;
            //* Shafts of grey light from the roof.
            let slant = fx - fy * 0.42;
            let beam = value_noise(slant * 0.013, 4.0, s + 2);
            t += (beam - 0.58).max(0.0) * 0.85 * (1.0 - deep * 0.6);
            //? Moulds that were never filled, rank over rank, bell shaped, going off into it.
            let row = y.div_euclid(ROW);
            let up = (ROW - y.rem_euclid(ROW)) as f32;
            let apart = 74.0;
            let at = fx + row as f32 * 31.0;
            let n = (at / apart).floor();
            let size = 0.75 + 0.5 * rand01(n as i32, row, s + 3);
            let (d, tall) = ((at - (n + 0.5) * apart).abs(), 78.0 * size);
            if up < 7.0 {
                t = t * 0.5 - 0.02;
            } else if up - 7.0 < tall {
                let v = (up - 7.0) / tall;
                let wide = 27.0 * size * (1.0 - 0.42 * v.powf(0.7)) * (1.0 - v.powi(6)).sqrt();
                if d < wide {
                    t = t * 0.62 + 0.05 * (1.0 - (d / wide).powi(2));
                    if (up - 7.0) % (tall * 0.31) < 2.0 {
                        t -= 0.05;
                    }
                }
            }
            c.set(x, y, ramp(&ASH, t, x, y), 1.0);
        }
    }
}

pub(super) fn paint_back(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let s = seed.wrapping_add(182);
    let (wi, hi) = (c.w as i32, c.h as i32);
    //? Brick piers with a round arch between each two, sooted over.
    const BAY: i32 = 330;
    const STOREY: i32 = 340;
    for y in 0..hi {
        if !st.take() {
            continue;
        }
        for x in 0..wi {
            let (n, lx) = (x.div_euclid(BAY), x.rem_euclid(BAY));
            let ly = y.rem_euclid(STOREY);
            let d = (lx - BAY / 2) as f32;
            let open = 122.0;
            let spring = 150;
            let inside = if ly < spring {
                d * d + ((spring - ly) as f32).powi(2) < open * open
            } else {
                d.abs() < open && ly < STOREY - 16
            };
            if inside {
                continue;
            }
            let course = y.div_euclid(8);
            let off = if course % 2 == 0 { 0 } else { 10 };
            let joint = (x + off).rem_euclid(20) == 0 || y.rem_euclid(8) == 0;
            let k = 0.75 + 0.4 * rand01((x + off).div_euclid(20), course, s + 1);
            let soot = fbm(x as f32 * 0.012, y as f32 * 0.02, s + 2, 4);
            let mut t = 0.40 * k + (soot - 0.5) * 0.34;
            if joint {
                t -= 0.16;
            }
            //* The arch's own stones, and the light along its edge.
            let rim = if ly < spring {
                d.hypot((spring - ly) as f32) - open
            } else {
                d.abs() - open
            };
            if (0.0..13.0).contains(&rim) {
                t += 0.08;
            }
            if (0.0..1.5).contains(&rim) && d < 0.0 {
                t += 0.22;
            }
            if ly >= STOREY - 16 {
                t += if ly == STOREY - 16 { 0.26 } else { 0.02 };
            }
            let _ = n;
            c.set(x, y, ramp(&ASH, t, x, y), 1.0);
        }
    }
    //? Stacked flasks: the iron frames a mould is made in, empty.
    for storey in 1..=hi / STOREY + 1 {
        for n in 0..wi / BAY + 1 {
            if rand01(n, storey, s + 5) < 0.35 || !st.take() {
                continue;
            }
            let floor = storey * STOREY - 16;
            let x0 = n * BAY + 70 + (rand01(n, storey, s + 6) * 90.0) as i32;
            for k in 0..2 + (rand01(n, storey, s + 7) * 3.0) as i32 {
                let (wide, tall) = (86 - k * 6, 24);
                let left = x0 + (rand01(n * 7 + k, storey, s + 8) * 12.0) as i32;
                for dy in 0..tall {
                    for dx in 0..wide {
                        let edge = dy < 3 || dy >= tall - 3 || dx < 4 || dx >= wide - 4;
                        let rib = dx % 20 < 3;
                        let k2 = if dy == 0 {
                            1.9
                        } else if edge {
                            1.0
                        } else {
                            0.7
                        };
                        if edge || rib {
                            let col = scale(IRON, k2 * (0.8 + 0.3 * rand01(left + dx, dy, s + 9)));
                            c.set(left + dx, floor - (k + 1) * tall + dy, col, 1.0);
                        }
                    }
                }
            }
        }
    }
}

//? Ash drifted over the flags: how deep it lies at a column.
pub(super) fn drift(x: i32, s: u32) -> f32 {
    let n = fbm(x as f32 * 0.016, 2.0, s + 40, 3);
    let loose = value_noise(x as f32 * 0.31, 5.0, s + 42);
    ((n - 0.42) * 34.0 + loose * 1.6).clamp(0.0, 9.0)
}

//? How far from a ledge it starts to thin, and how much of it is left so near one.
pub(super) const SPILL: i32 = 30;

pub(super) fn spill(away: i32) -> f32 {
    let t = ((away - 2) as f32 / (SPILL - 2) as f32).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

//? Grey, white where it lies loose on top, black lower down, and here and there alight.
pub(super) fn ash(x: i32, up: i32, deep: f32, s: u32) -> Rgb {
    let left = deep - up as f32;
    let flake = value_noise(x as f32 * 0.45, up as f32 * 0.9, s + 41);
    if rand01(x, up, s + 43) > 0.985 && left > 1.0 {
        return if flake > 0.5 {
            rgb(255, 150, 60)
        } else {
            rgb(214, 70, 26)
        };
    }
    match left {
        l if l < 1.2 => mix(rgb(158, 158, 164), rgb(206, 206, 210), flake),
        l if l < 3.0 => mix(rgb(104, 104, 112), rgb(146, 146, 152), flake),
        _ => mix(rgb(52, 51, 58), rgb(92, 91, 98), flake),
    }
}

//? Tools and offcuts thrown in a corner, in the colours of the place: iron, old wood, a
//? little dull bronze. `wall`: the wall's face, `way`: from it into the room (1 or -1).
pub(super) fn pile(c: &mut Canvas, wall: i32, way: i32, foot: i32, s: u32) {
    const DULL: Rgb = rgb(96, 74, 50);
    let at = |dx: f32, up: f32| engine::Vec2::new(wall as f32 + dx * way as f32, foot as f32 - up);
    let roll = |k: i32| rand01(wall + k, foot, s + 50);
    //? Long things stand against the wall: rammers, tongs, a shovel.
    for k in 0..2 + (roll(1) * 3.0) as i32 {
        let out = 7.0 + 6.0 * k as f32 + 4.0 * roll(10 + k);
        let tall = 30.0 + 18.0 * roll(20 + k);
        let (a, b) = (at(out, 0.0), at(1.5 + 1.5 * k as f32, tall));
        line(c, a, b, 2.0, scale(POLE, 1.9));
        line(c, a, b, 0.8, scale(POLE, 2.7));
        let along = (b - a).normalize_or(engine::Vec2::NEG_Y);
        let side = engine::Vec2::new(along.y, -along.x);
        match (roll(30 + k) * 3.0) as i32 {
            0 => {
                line(c, b - side * 4.0, b + side * 4.0, 4.0, scale(IRON, 0.9));
                line(
                    c,
                    b - side * 4.0 + along * 1.6,
                    b + side * 4.0 + along * 1.6,
                    1.0,
                    scale(IRON, 1.8),
                );
            }
            1 => {
                line(
                    c,
                    b + side * 1.6,
                    b + side * 3.2 + along * 8.0,
                    1.4,
                    scale(IRON, 1.4),
                );
                line(
                    c,
                    b - side * 1.6,
                    b - side * 3.2 + along * 8.0,
                    1.4,
                    scale(IRON, 1.0),
                );
            }
            _ => {
                let blade = [
                    b - side * 3.4,
                    b + side * 3.4,
                    b + side * 2.6 + along * 9.0,
                    b - side * 2.6 + along * 9.0,
                ];
                fill_polygon(c, &blade, scale(IRON, 1.15));
                line(c, blade[1], blade[2], 1.0, scale(IRON, 1.8));
            }
        }
    }
    //? The heap: sprues, broken plate, a hoop, deepest against the wall.
    let wide = 30.0 + 22.0 * roll(2);
    for k in 0..34 {
        let t = roll(100 + k).powf(1.5);
        let up = roll(200 + k) * 15.0 * (1.0 - t).powf(1.3);
        let (p, size) = (at(3.0 + wide * t, up + 1.0), 2.0 + 4.0 * roll(300 + k));
        let turn = roll(400 + k) * 3.1;
        let d = engine::Vec2::new(turn.cos(), -turn.sin() * 0.6) * size;
        let metal = if roll(500 + k) > 0.80 { DULL } else { IRON };
        let shade = 0.55 + 0.75 * roll(600 + k);
        line(c, p - d, p + d, 2.4, scale(metal, shade));
        if k % 3 == 0 {
            let lift = engine::Vec2::new(0.0, -1.0);
            line(
                c,
                p - d + lift,
                p + d + lift,
                0.8,
                scale(metal, shade + 0.7),
            );
        }
    }
    let hoop = at(wide * 0.72, 6.0);
    for k in 0..22 {
        let a = k as f32 / 22.0 * std::f32::consts::TAU;
        let q = hoop + engine::Vec2::new(a.cos() * 7.0, a.sin() * 5.0);
        disc(
            c,
            q,
            0.9,
            scale(IRON, if a.sin() < 0.0 { 1.6 } else { 0.8 }),
        );
    }
}

//? A tuning fork, its stem at `at`: tines up, or hanging tines down.
pub(super) fn fork(c: &mut Canvas, at: engine::Vec2, tall: i32, up: bool) {
    const BRASS: Rgb = rgb(214, 168, 88);
    let (x, y, s) = (at.x as i32, at.y as i32, if up { -1 } else { 1 });
    c.set(x, y, scale(BRASS, 0.7), 1.0);
    c.set(x, y + s, scale(BRASS, 0.8), 1.0);
    for k in 2..2 + tall {
        c.set(x - 1, y + s * k, scale(BRASS, 1.1), 1.0);
        c.set(x + 1, y + s * k, scale(BRASS, 0.75), 1.0);
    }
    c.set(x, y + s * 2, scale(BRASS, 0.9), 1.0);
}

//? The Listener's rack: forks in order of their notes on a rail. The gap is the one in hand.
//? `foot`: where they stand; `side`: which way the rack is from there.
pub fn draw_rack(
    ctx: &mut engine::Context<crate::input::JourneyAction>,
    foot: engine::Vec2,
    side: f32,
    whole: bool,
    rings: [f32; 7],
    time: f32,
) {
    const W: i32 = 64;
    const H: i32 = 46;
    let mut c = Canvas::new(W as u32, H as u32);
    let rail = H - 34;
    for x in [6, W - 8] {
        for y in rail - 3..H {
            c.set(x, y, scale(IRON, 1.8), 1.0);
            c.set(x + 1, y, scale(IRON, 1.0), 1.0);
        }
        for dx in -3..5 {
            c.set(x + dx, H - 1, scale(IRON, 1.0), 1.0);
        }
    }
    for x in 4..W - 4 {
        c.set(x, rail, scale(IRON, 2.0), 1.0);
        c.set(x, rail + 1, scale(IRON, 1.0), 1.0);
    }
    for k in 0..7 {
        let x = 12 + k * 7;
        c.set(x, rail + 2, scale(IRON, 1.6), 1.0);
        if k > 0 || whole {
            //* Ringing, its tines are never still, and the light runs up and down them.
            let r = rings[k as usize];
            let shiver = if r > 0.08 {
                ((time * 47.0 + k as f32 * 2.0).sin() * (0.6 + r)).round()
            } else {
                0.0
            };
            let at = engine::Vec2::new(x as f32 + shiver, (rail + 3) as f32);
            fork(&mut c, at, 14 - k, false);
            if r > 0.08 {
                let lit = rgb(255, 238, 190);
                for dy in 0..14 - k {
                    let glint = (time * 21.0 - dy as f32 * 0.7).sin() * 0.5 + 0.5;
                    for dx in [-1, 1] {
                        let (px, py) = (at.x as i32 + dx, rail + 5 + dy);
                        if let Some((was, a)) = c.get(px, py) {
                            c.set(px, py, mix(was, lit, r * (0.35 + 0.6 * glint)), a);
                        }
                    }
                }
            }
        }
    }
    super::tuner::outline(&mut c);
    let c = if side < 0.0 { c.flipped() } else { c };
    //* The first hook is where a hand reaches.
    let left = if side > 0.0 { 0.0 } else { -(W as f32) };
    super::ringer::blit(
        ctx,
        &c,
        foot + engine::Vec2::new(left, -(H as f32)),
        engine::RenderLayer::World,
    );
}

//? Everyone down here wears wraps. One pair hangs on a post by the last shrine, clean, and
//? under it a stool and a row of forks: somebody listens for a living. `foot`: on the floor.
pub(super) fn paint_post(c: &mut Canvas, x: i32, foot: i32) {
    const WRAP: Rgb = rgb(206, 196, 172);
    const WRAP_DARK: Rgb = rgb(140, 128, 108);
    const BRASS: Rgb = rgb(214, 168, 88);
    for y in foot - 46..foot {
        c.set(x, y, scale(IRON, 1.7), 1.0);
        c.set(x + 1, y, scale(IRON, 1.1), 1.0);
        c.set(x + 2, y, scale(IRON, 0.6), 1.0);
    }
    for dx in -6..9 {
        c.set(x + dx, foot - 1, scale(IRON, 0.9), 1.0);
        c.set(x + dx, foot - 44, scale(IRON, 1.5), 1.0);
        c.set(x + dx, foot - 43, scale(IRON, 0.7), 1.0);
    }
    //* Two long strips over the arm, one end lower than the other.
    for (from, wide, long) in [(-6, 4, 24), (-2, 2, 17), (5, 4, 20)] {
        for dy in 0..long {
            let sway = ((dy as f32 * 0.32 + from as f32).sin() * 0.9) as i32;
            for dx in 0..wide {
                let dark = dx == wide - 1 || dy % 6 == 5;
                let col = if dark { WRAP_DARK } else { WRAP };
                c.set(x + from + dx + sway, foot - 45 + dy, col, 1.0);
            }
        }
    }
    //* The stool, and the forks stuck upright along its edge.
    for dx in 0..20 {
        c.set(x + 20 + dx, foot - 13, scale(POLE, 2.4), 1.0);
        c.set(x + 20 + dx, foot - 12, scale(POLE, 1.7), 1.0);
        c.set(x + 20 + dx, foot - 11, scale(POLE, 1.0), 1.0);
    }
    for leg in [22, 23, 36, 37] {
        for y in foot - 10..foot {
            c.set(x + leg, y, scale(POLE, 1.5), 1.0);
        }
    }
    for (k, tall) in [9, 7, 6, 4].into_iter().enumerate() {
        let at = x + 22 + k as i32 * 5;
        for dy in 0..tall {
            let col = scale(BRASS, 1.0 - 0.05 * dy as f32);
            c.set(at, foot - 14 - tall + dy, col, 1.0);
            c.set(at + 2, foot - 14 - tall + dy, scale(col, 0.7), 1.0);
        }
        c.set(at + 1, foot - 14, scale(BRASS, 0.8), 1.0);
    }
}

//? What she walks on: worn flags with ash trodden into every joint.
pub(super) fn flags(x: i32, y: i32, s: u32) -> Rgb {
    const WIDE: i32 = 40;
    const TALL: i32 = 24;
    let row = y.div_euclid(TALL);
    let off = (hash(row, 3, s + 20) % WIDE as u32) as i32;
    let (n, lx, ly) = (
        (x + off).div_euclid(WIDE),
        (x + off).rem_euclid(WIDE),
        y.rem_euclid(TALL),
    );
    let k = 0.80 + 0.30 * rand01(n, row, s + 21);
    let grain = fbm(x as f32 * 0.35, y as f32 * 0.35, s + 22, 2) * 0.22 - 0.11;
    let damp = fbm(x as f32 * 0.03, y as f32 * 0.05, s + 23, 3) - 0.5;
    let mut col = scale(rgb(82, 80, 84), k + grain + damp * 0.35);
    if lx == 0 || ly == 0 {
        col = scale(rgb(128, 126, 130), 0.42 + grain);
    } else if lx == 1 || ly == 1 {
        col = scale(col, 1.18);
    }
    col
}

//? Core rods, set upright at the bottom of a pit to hold a mould's heart. None is now.
//? `ly` counts down from a little over the cell they stand in.
pub(super) fn rods(x: i32, ly: i32, s: u32) -> Option<Rgb> {
    const APART: i32 = 7;
    let (n, lx) = (x.div_euclid(APART), x.rem_euclid(APART));
    let top = (rand01(n, 1, s + 30) * 9.0) as i32;
    let lean = ((rand01(n, 2, s + 30) - 0.5) * 3.0) as i32;
    let at = 3 + lean * (16 - ly) / 16;
    if ly < top {
        return None;
    }
    let point = ly - top;
    let col = match lx - at {
        0 if point < 3 => rgb(206, 198, 184),
        0 => scale(IRON, 1.9 - 0.05 * point as f32),
        1 if point >= 3 => scale(IRON, 0.9),
        _ if ly > 19 => rgb(10, 9, 10),
        _ => return None,
    };
    Some(col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bell_says_what_it_is_for() {
        for (text, row, dot) in WORDS {
            //* Every letter fits on the face of it, with room on either side.
            let wide = text.len() as f32 * 6.0 * dot / 2.0;
            let half = half(row * 16.0).unwrap();
            assert!(wide < half * 0.95, "{text}: {wide} of {half}");
            let y = (row * 16.0) as i32;
            let lit = (0..1984).filter(|x| letter(*x as f32, y as f32) == Some(true));
            assert!(lit.count() > 60, "{text}");
        }
    }
}
