/**--------------------------------------------------------------------------------
 *!  The great bell over the pit, painted (step 15): the bell itself, the rope it hangs on,
 *?  and the wheels that swing it. The same bronze as every other bell in the game, dithered
 *?  and lit from the left with a bright stripe; only there is far more of it to look at.
 *?  Painted once into one sheet; great_swing.rs turns the pieces.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, fbm, mix, rand01, rgb, value_noise};
use super::font;
use super::world::{BELL_OUTLINE, ramp};
use crate::great_swing::{ROUND, STRANDS, TALL, WHEEL_R, half_at};
use engine::{Context, Rect, Vec2};

pub const SHEET: (u32, u32) = (900, 900);
//? Where the pieces are in the sheet, and the point each turns about.
pub const BELL: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 580.0,
    h: 506.0,
};
pub const CROWN_IN: Vec2 = Vec2::new(290.0, 54.0);
pub const WHEEL: Rect = Rect {
    x: 582.0,
    y: 0.0,
    w: 304.0,
    h: 304.0,
};
pub const PINION: Rect = Rect {
    x: 582.0,
    y: 306.0,
    w: 140.0,
    h: 140.0,
};
pub const BAR: Rect = Rect {
    x: 0.0,
    y: 510.0,
    w: 480.0,
    h: 18.0,
};
pub const BOSS: Rect = Rect {
    x: 486.0,
    y: 508.0,
    w: 34.0,
    h: 34.0,
};
//? Two links of the chain over the wheel, as tall as she is: face on, and edge on.
pub const LINKS: [Rect; 2] = [
    Rect {
        x: 590.0,
        y: 460.0,
        w: 23.0,
        h: LINK,
    },
    Rect {
        x: 620.0,
        y: 460.0,
        w: 23.0,
        h: LINK,
    },
];
pub const LINK: f32 = 40.0;
pub const ROPE_W: f32 = 52.0;
const ROPE_X: f32 = 726.0;
const ROPE_Y: f32 = 306.0;
pub const ROPE_LONG: f32 = 590.0;

//? The rope with so many of its strands parted, `from` down to `to`.
pub fn rope(cuts: u8, from: f32, to: f32) -> Rect {
    let x = ROPE_X + f32::from(cuts.min(STRANDS - 1)) * (ROPE_W + 2.0);
    Rect {
        x,
        y: ROPE_Y + from,
        w: ROPE_W,
        h: (to - from).max(1.0),
    }
}

//? The bronze of the other bells, warmer: there is so much of it that theirs looks pale.
const BRONZE: [Rgb; 6] = [
    rgb(33, 17, 12),
    rgb(79, 43, 21),
    rgb(134, 80, 36),
    rgb(188, 122, 55),
    rgb(234, 169, 86),
    rgb(255, 216, 138),
];
const HEMP: [Rgb; 6] = [
    rgb(34, 22, 18),
    rgb(70, 48, 34),
    rgb(110, 79, 50),
    rgb(150, 114, 70),
    rgb(188, 151, 98),
    rgb(222, 190, 134),
];
const IRON: [Rgb; 6] = [
    rgb(18, 13, 18),
    rgb(36, 28, 34),
    rgb(56, 46, 52),
    rgb(80, 67, 70),
    rgb(112, 95, 92),
    rgb(158, 136, 122),
];
const PATINA: Rgb = rgb(74, 116, 98);

//? What floor 5 says in letters as tall as she is, and the line it leaves out: each, the
//? height of it, and how big a letter's dot is.
const WORDS: [(&str, f32, f32); 3] = [
    ("SO THAT I MAY", 194.0, 3.0),
    ("HEAR IT", 219.0, 4.0),
    ("ONE LAST TIME", 251.0, 2.0),
];

fn letter(x: f32, y: f32) -> bool {
    WORDS.iter().any(|(text, at, dot)| {
        let u = x / dot + (text.len() as f32 * 6.0 - 1.0) / 2.0;
        let v = (y - at) / dot;
        u >= 0.0
            && (0.0..7.0).contains(&v)
            && text
                .chars()
                .nth((u / 6.0) as usize)
                .is_some_and(|c| font::dot(c, (u % 6.0) as i32, v as i32))
    })
}

pub fn upload(ctx: &mut Context<crate::input::JourneyAction>, rod: f32) -> usize {
    let mut c = Canvas::new(SHEET.0, SHEET.1);
    bell(&mut c);
    lashing(&mut c);
    wheel(&mut c, WHEEL, WHEEL_R, 48.0, 8.0);
    wheel(&mut c, PINION, 68.0, 22.0, 5.0);
    bar(&mut c);
    links(&mut c);
    for cuts in 0..STRANDS {
        hemp(&mut c, cuts, rod);
    }
    ctx.create_texture_rgba(c.w, c.h, c.px, "great bell")
}

//? The canons: what the rope is made fast to. Two legs and a head, cast with the bell.
fn canon(x: f32, y: f32) -> bool {
    let head = (-48.0..-31.0).contains(&y) && x.abs() < 52.0 - ((y + 40.0).abs() - 4.0).max(0.0);
    let leg = (-33.0..2.0).contains(&y) && (x.abs() - (35.0 - 0.14 * y)).abs() < 9.0;
    let foot = (-6.0..2.0).contains(&y) && x.abs() < 56.0;
    head || leg || foot
}

fn bell(c: &mut Canvas) {
    let body = |x: f32, y: f32| (0.0..TALL).contains(&y) && x.abs() < half_at(y);
    let inside = |x: f32, y: f32| body(x, y) || canon(x, y);
    //* Rule lines: where, how thick.
    let rules = [
        (72.0, 3.0),
        (106.0, 3.0),
        (111.0, 6.0),
        (166.0, 2.0),
        (276.0, 3.0),
        (283.0, 7.0),
        (322.0, 3.0),
        (378.0, 4.0),
        (388.0, 9.0),
        (402.0, 3.0),
    ];
    for py in 0..BELL.h as i32 {
        for px in 0..BELL.w as i32 {
            let (x, y) = (px as f32 + 0.5 - CROWN_IN.x, py as f32 + 0.5 - CROWN_IN.y);
            if !inside(x, y) {
                //* The mouth: a dark sliver under the lip.
                if (TALL..TALL + 2.0).contains(&y) && x.abs() < half_at(TALL) * 0.9 {
                    c.set(px, py, BELL_OUTLINE, 1.0);
                }
                continue;
            }
            let edge = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
                .iter()
                .any(|(dx, dy)| !inside(x + dx, y + dy));
            if edge {
                c.set(px, py, BELL_OUTLINE, 1.0);
                continue;
            }
            if !body(x, y) {
                let round = if y < -31.0 {
                    1.0 - ((y + 41.0) / 9.0).abs()
                } else {
                    0.5 - ((x.abs() - 35.0) / 11.0) * x.signum()
                };
                let l = 0.22 + 0.34 * round - 0.0035 * x;
                c.set(px, py, ramp(&BRONZE, l, px, py), 1.0);
                continue;
            }
            let half = half_at(y);
            let n = x / half;
            let t = y / TALL;
            let mut l = 0.43 - 0.31 * n;
            //* The stripe, the glint beside it, the warm bounce on the far side.
            l += 0.25 * (-((n + 0.46) / 0.080).powi(2)).exp();
            l += 0.10 * (-((n + 0.24) / 0.03).powi(2)).exp();
            if n > 0.58 {
                l += 0.22 * (n - 0.58) / 0.42;
            }
            //* The shoulder turns away from below and catches the light from above.
            l += 0.10 * (1.0 - y / ROUND).max(0.0);
            //* Shade gathers under the shoulder; the sound bow comes out into the light.
            l -= 0.07 * (-((t - 0.36) / 0.16).powi(2)).exp();
            if t > 0.86 {
                l += 0.12 - 0.5 * (t - 0.965).max(0.0) * 4.0;
            }
            //* The skin of the casting.
            l += (fbm(n.asin() * 9.0, y * 0.020, 41, 4) - 0.5) * 0.20;
            for (at, thick) in rules {
                let d = y - at;
                if (0.0..1.6).contains(&d) {
                    l += 0.22;
                } else if (0.0..thick).contains(&d) {
                    l += 0.08;
                } else if (thick..thick + 2.0).contains(&d) {
                    l -= 0.20;
                }
            }
            l += frieze(n, y);
            if letter(x, y) {
                //* Standing off it: bright, brightest along the top.
                l = l.max(0.40) + if letter(x, y - 1.5) { 0.20 } else { 0.36 };
            } else if letter(x - 2.0, y - 2.0) {
                l -= 0.30;
            }
            let mut col = ramp(&BRONZE, l, px, py);
            //* Green where the wet has stood, under the rules and in the folds of the skin.
            let wet = value_noise(x * 0.055, y * 0.022, 77);
            if wet > 0.70 && !letter(x, y) {
                col = mix(col, PATINA, ((wet - 0.70) * 1.8).min(0.20));
            }
            //* What she stands on has to read.
            if y < ROUND && !body(x, y - 2.2) {
                col = BRONZE[5];
            }
            c.set(px, py, col, 1.0);
        }
    }
}

//? Where the rope is made fast: turns of it round the head of the canons, side by side.
fn lashing(c: &mut Canvas) {
    const HALF: f32 = 15.0;
    for y in -53..-25 {
        for x in -(HALF as i32) - 1..=HALF as i32 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let bulge = 1.5 * (1.0 - ((fy + 39.0) / 13.0).powi(2)).max(0.0);
            if fx.abs() > HALF - 1.5 + bulge {
                continue;
            }
            let across = (fx + fy * 0.22 + 40.0).rem_euclid(7.5) / 7.5;
            let edge = y == -53 || y == -26 || fx.abs() > HALF - 2.5 + bulge;
            let l = if edge || across < 0.14 {
                0.04
            } else {
                0.20 + 0.56 * (across * std::f32::consts::PI).sin()
                    - 0.012 * fx
                    - 0.010 * (fy + 39.0)
            };
            let (px, py) = (CROWN_IN.x as i32 + x, CROWN_IN.y as i32 + y);
            c.set(px, py, ramp(&HEMP, l, px, py), 1.0);
        }
    }
}

//? Two bands of relief, cast with it: little bells hung in a row round the shoulder, and a
//? run of arches over the bow. How much lighter or darker they make it.
fn frieze(n: f32, y: f32) -> f32 {
    let round = n.asin();
    if (78.0..104.0).contains(&y) {
        let u = (round * 13.0).rem_euclid(1.0) - 0.5;
        let v = (y - 80.0) / 21.0;
        let wide = |v: f32| 0.15 + 0.10 * v + 0.14 * v.clamp(0.0, 1.0).powi(4);
        let on = |u: f32, v: f32| (0.12..0.92).contains(&v) && u.abs() < wide(v);
        let stem = (0.0..0.14).contains(&v) && u.abs() < 0.05;
        return if on(u, v) || stem {
            0.20 - 0.35 * u
        } else if on(u - 0.07, v - 0.10) {
            -0.20
        } else {
            -0.04
        };
    }
    if (291.0..321.0).contains(&y) {
        let u = ((round * 11.0).rem_euclid(1.0) - 0.5) * 2.0;
        let v = y - 294.0;
        let top = 9.0 * (1.0 - (1.0 - (u.abs() / 0.72).min(1.0).powi(2)).sqrt());
        return if u.abs() < 0.72 && v > top + 2.0 {
            -0.20 + 0.05 * u
        } else if u.abs() < 0.86 && v > top - 1.0 {
            0.18
        } else {
            0.02
        };
    }
    0.0
}

//? A spoked iron wheel with a toothed rim, riveted, worn bright where it runs.
fn wheel(c: &mut Canvas, at: Rect, radius: f32, teeth: f32, spokes: f32) {
    let middle = Vec2::new(at.w, at.h) * 0.5;
    let apart = std::f32::consts::TAU / spokes;
    let solid = |p: Vec2| {
        let d = p.length();
        let a = p.y.atan2(p.x);
        let tooth = (a * teeth / std::f32::consts::TAU).rem_euclid(1.0) < 0.55;
        let into = a.rem_euclid(apart);
        let off = into.min(apart - into) * d;
        let wide = 4.0 + 5.0 * (1.0 - d / radius);
        d < radius - 7.0 && d > radius - 22.0
            || d < radius && d >= radius - 7.0 && tooth
            || d < radius * 0.17
            || d <= radius - 22.0 && off < wide
    };
    for y in 0..at.h as i32 {
        for x in 0..at.w as i32 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - middle;
            if !solid(p) {
                continue;
            }
            let edge = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
                .iter()
                .any(|o| !solid(p + *o));
            let d = p.length();
            let a = p.y.atan2(p.x);
            let l = if edge {
                0.02
            } else if d > radius - 7.0 {
                0.52
            } else if d > radius - 22.0 {
                let across = (radius - 7.0 - d) / 15.0;
                let rivet = (a * spokes * 2.0 / std::f32::consts::TAU).rem_euclid(1.0);
                let rivet =
                    (rivet - 0.5).abs() * d * apart * 0.5 < 2.0 && (across - 0.5).abs() < 0.16;
                if rivet {
                    0.95
                } else if across < 0.16 {
                    0.80
                } else if across > 0.84 {
                    0.22
                } else {
                    0.42
                }
            } else if d < radius * 0.17 {
                if d < radius * 0.06 { 0.85 } else { 0.40 }
            } else {
                let into = a.rem_euclid(apart);
                let side = if into < apart * 0.5 {
                    into
                } else {
                    into - apart
                } * d;
                0.44 - 0.055 * side
            };
            let rust = fbm(p.x * 0.06, p.y * 0.06, 93, 3);
            let (px, py) = (at.x as i32 + x, at.y as i32 + y);
            let mut col = ramp(&IRON, l + (rust - 0.5) * 0.22, px, py);
            if rust > 0.60 && !edge {
                col = mix(col, rgb(120, 58, 36), ((rust - 0.60) * 3.0).min(0.4));
            }
            c.set(px, py, col, 1.0);
        }
    }
}

//? The rod between the wheel and the rope, and the boss over each of its ends.
fn links(c: &mut Canvas) {
    let half = LINK as i32 / 2;
    for (k, at) in LINKS.into_iter().enumerate() {
        let on = |dx: i32, y: i32| {
            let v = (y - half).abs();
            if !(0..LINK as i32).contains(&y) || dx.abs() > 11 {
                false
            } else if k == 0 {
                //* Square-shouldered.
                (dx.abs() > 5 || v > half - 7) && !(dx.abs() > 9 && v > half - 3)
            } else {
                dx.abs() < 4
            }
        };
        for y in 0..LINK as i32 {
            for dx in -11..=11 {
                if !on(dx, y) {
                    continue;
                }
                let l = match (on(dx - 1, y), on(dx + 1, y), on(dx, y - 1)) {
                    (false, _, _) | (_, _, false) => 0.74,
                    (_, false, _) => 0.16,
                    _ => 0.46 - 0.012 * dx as f32 + 0.1 * (rand01(dx, y, 91) - 0.5),
                };
                let (x, y) = (at.x as i32 + 11 + dx, at.y as i32 + y);
                c.set(x, y, ramp(&IRON, l, x, y), 1.0);
            }
        }
    }
}

fn bar(c: &mut Canvas) {
    for y in 0..BAR.h as i32 {
        for x in 0..BAR.w as i32 {
            let edge = y < 1 || y > BAR.h as i32 - 2;
            let rivet = (x % 44 - 22).abs() < 2 && (y - 8).abs() < 2;
            let l = if edge {
                0.0
            } else if rivet {
                0.95
            } else if y < 4 {
                0.78
            } else if y > 13 {
                0.20
            } else {
                0.44 + 0.2 * (value_noise(x as f32 * 0.07, y as f32 * 0.5, 95) - 0.5)
            };
            let (px, py) = (BAR.x as i32 + x, BAR.y as i32 + y);
            c.set(px, py, ramp(&IRON, l, px, py), 1.0);
        }
    }
    for y in 0..BOSS.h as i32 {
        for x in 0..BOSS.w as i32 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - Vec2::splat(BOSS.w * 0.5);
            let d = p.length();
            if d > 16.5 {
                continue;
            }
            let l = if d > 15.3 {
                0.0
            } else if d > 11.0 {
                0.50 - 0.028 * (p.x + p.y)
            } else if d > 9.8 {
                0.10
            } else if d < 4.0 {
                0.12
            } else {
                0.62 - 0.03 * (p.x + p.y)
            };
            let (px, py) = (BOSS.x as i32 + x, BOSS.y as i32 + y);
            c.set(px, py, ramp(&IRON, l, px, py), 1.0);
        }
    }
}

//? Hemp as thick as her waist, three strands laid round each other, with `cuts` of them
//? parted at the place she strikes and sprung out.
fn hemp(c: &mut Canvas, cuts: u8, rod: f32) {
    let at = rope(cuts, 0.0, ROPE_LONG);
    let cut = rod - crate::great_swing::CUT_AT;
    let middle = ROPE_W * 0.5;
    const HALF: f32 = 11.0;
    for y in 0..at.h as i32 {
        let near = (1.0 - ((y as f32 - cut).abs() / 15.0)).max(0.0);
        let gone = f32::from(cuts) * 6.4 * near.sqrt();
        for x in 0..at.w as i32 {
            let u = x as f32 + 0.5 - middle;
            if u.abs() > HALF || u < -HALF + gone {
                continue;
            }
            let n = u / HALF;
            let lay = (y as f32 + n.asin() * 11.0).rem_euclid(19.0) / 19.0;
            let strand = (lay * std::f32::consts::PI).sin();
            let fibre = value_noise(y as f32 * 0.5 + u * 1.2, u * 0.7, 97) - 0.5;
            let edge = u.abs() > HALF - 1.0 || u < -HALF + gone + 1.0;
            let l = if edge || lay < 0.07 {
                0.04
            } else {
                0.16 + 0.60 * strand - 0.22 * n + 0.18 * fibre
            };
            let (px, py) = (at.x as i32 + x, at.y as i32 + y);
            c.set(px, py, ramp(&HEMP, l, px, py), 1.0);
        }
    }
    for k in 0..i32::from(cuts) * 9 {
        let long = 6.0 + 11.0 * rand01(k, 1, 98);
        let up = if k % 2 == 0 { -1.0 } else { 1.0 };
        for i in 0..long as i32 {
            let t = i as f32;
            let x = middle - 5.0 + 3.0 * rand01(k, 2, 98) - t * (0.4 + 0.75 * rand01(k, 3, 98));
            let y = cut + up * (2.0 + t * 0.8) + 0.03 * t * t;
            let (px, py) = ((at.x + x) as i32, (at.y + y) as i32);
            if x > 0.0 {
                c.set(px, py, HEMP[3 + (k % 3) as usize], 1.0);
            }
        }
    }
}
