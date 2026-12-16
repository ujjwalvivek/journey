/**--------------------------------------------------------------------------------
 *!  The name of the game, cast into the great bell and not yet cold. The letters are the
 *?  game's own (font.rs), drawn large and cut to a ridge, lit by the furnace
 *?  from below, with metal still bright along the middle of every stroke.
 *?  Three of them play, all in the one metal: the Ts are tuning forks, the A is a bell and
 *?  the O a whole note. The clapper swings to the title's tune (overture.rs), and on every
 *?  eighth swing the bell is struck: the heat runs out from it through the word, and the
 *?  string under the name shakes.
 *?  `Cast` is any word in that metal; the splash screens use it too.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, linear, mix, rgb};
use super::font;
use super::tuner::rotate;
use super::world::{BRONZE_RAMP, ramp};
use crate::input::JourneyAction;
use crate::overture;
use engine::{Context, RenderLayer, Vec2};

const W: u32 = 450;
const H: u32 = 78;
//? One dot of the font, and how thick a stroke through the dots is.
const DOT: f32 = 6.4;
const THICK: f32 = 7.6;
//* From one letter to the next, and between words.
const ADVANCE: f32 = 5.0 * DOT + 4.5;
const SPACE: f32 = 9.0;
//? The middle of a letter's top row, and the line they stand on.
const TOP: f32 = 24.0;
const FOOT: f32 = TOP + 6.0 * DOT + THICK / 2.0;
//* Seconds from one blow to the next.
const ROUND: f32 = overture::ROUND as f32;
//* The canvas holds only the shape; how it is lit is worked out from that.
const ON: Rgb = rgb(255, 255, 255);

//? The font's dots are square: a stroke is as square at its ends, with the corners cut.
fn stroke(c: &mut Canvas, a: Vec2, b: Vec2, thick: f32) {
    let steps = ((b - a).length() * 2.0).ceil().max(1.0) as i32;
    let half = thick / 2.0;
    let far = half.ceil() as i32 + 1;
    for k in 0..=steps {
        let at = a.lerp(b, k as f32 / steps as f32);
        for y in -far..=far {
            for x in -far..=far {
                let (px, py) = (at.x.floor() as i32 + x, at.y.floor() as i32 + y);
                let d = (Vec2::new(px as f32 + 0.5, py as f32 + 0.5) - at).abs();
                if d.x <= half && d.y <= half && d.x + d.y <= half * 1.62 {
                    c.set(px, py, ON, 1.0);
                }
            }
        }
    }
}

//? A letter of the game's font: its dots joined up to their neighbours, round at the ends.
fn letter(c: &mut Canvas, ch: char, x: f32) {
    let at = |i: i32, j: i32| Vec2::new(x + THICK / 2.0 + i as f32 * DOT, TOP + j as f32 * DOT);
    let on = |i: i32, j: i32| (0..5).contains(&i) && (0..7).contains(&j) && font::dot(ch, i, j);
    for j in 0..7 {
        for i in 0..5 {
            if !on(i, j) {
                continue;
            }
            stroke(c, at(i, j), at(i, j), THICK);
            for (di, dj) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                //* Cornerwise only where nothing joins them squarely.
                let square = di == 0 || dj == 0;
                if on(i + di, j + dj) && (square || !on(i + di, j) && !on(i, j + dj)) {
                    stroke(c, at(i, j), at(i + di, j + dj), THICK);
                }
            }
        }
    }
}

//? A T, with two prongs standing on its bar.
fn fork(c: &mut Canvas, x: f32) {
    letter(c, 'T', x);
    let mid = x + THICK / 2.0 + 2.0 * DOT;
    for side in [-1.0, 1.0] {
        let foot = Vec2::new(mid + side * DOT * 1.05, TOP);
        stroke(c, foot, foot - Vec2::new(0.0, 15.0), THICK - 2.2);
    }
}

//? The A: a loop to hang by, shoulders, sides that flare to a lip, and its bar.
fn bell(c: &mut Canvas, x: f32) {
    let mid = x + THICK / 2.0 + 2.0 * DOT;
    let foot = TOP + 6.0 * DOT;
    //* Its crown: two lugs and a bar, close on its shoulders, or the A wears a ring.
    for x in [-3.6, 3.6] {
        let foot = Vec2::new(mid + x, TOP - 3.0);
        stroke(c, foot, foot - Vec2::new(0.0, 8.0), 2.8);
    }
    let y = TOP - 11.0;
    stroke(c, Vec2::new(mid - 5.0, y), Vec2::new(mid + 5.0, y), 3.6);
    let side = [
        (0.0, TOP - 2.5),
        (6.5, TOP + 0.5),
        (10.2, TOP + 7.0),
        (11.6, TOP + 18.0),
        (13.4, TOP + 28.0),
        (18.0, foot),
    ];
    for way in [-1.0, 1.0] {
        for pair in side.windows(2) {
            let at = |p: (f32, f32)| Vec2::new(mid + way * p.0, p.1);
            stroke(c, at(pair[0]), at(pair[1]), THICK);
        }
    }
    let bar = TOP + 3.3 * DOT;
    stroke(
        c,
        Vec2::new(mid - 11.0, bar),
        Vec2::new(mid + 11.0, bar),
        THICK - 1.6,
    );
}

//? The O: a whole note, leaning, and its hole leaning the other way.
fn note(c: &mut Canvas, x: f32) {
    let mid = Vec2::new(x + 2.0 * DOT + THICK / 2.0, TOP + 3.0 * DOT);
    let inside = |p: Vec2, r: (f32, f32), lean: f32| {
        let q = rotate(p, -lean);
        (q.x / r.0).powi(2) + (q.y / r.1).powi(2) <= 1.0
    };
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid;
            if inside(p, (19.0, 22.6), 0.30) && !inside(p, (8.2, 15.0), -0.42) {
                c.set(x, y, ON, 1.0);
            }
        }
    }
}

//? A letter with nothing done to it but what its size asks for. How far to the next.
fn plain(c: &mut Canvas, ch: char, x: f32) -> f32 {
    match ch {
        //* As narrow as it is drawn.
        'I' => {
            letter(c, 'I', x - DOT);
            return ADVANCE - 2.0 * DOT;
        }
        //* The font's diagonal is three dots; at this size it has to go all the way.
        'N' => {
            let at = |i: f32, j: f32| Vec2::new(x + THICK / 2.0 + i * DOT, TOP + j * DOT);
            stroke(c, at(0.0, 0.0), at(0.0, 6.0), THICK);
            stroke(c, at(4.0, 0.0), at(4.0, 6.0), THICK);
            stroke(c, at(0.2, 0.6), at(3.8, 5.4), THICK - 1.0);
        }
        //* And its V is a U with a point.
        'V' => {
            let at = |i: f32, j: f32| Vec2::new(x + THICK / 2.0 + i * DOT, TOP + j * DOT);
            for side in [0.0, 4.0] {
                stroke(c, at(side, 0.0), at(side, 1.2), THICK);
                stroke(c, at(side, 1.2), at(2.0, 6.0), THICK);
            }
        }
        _ => letter(c, ch, x),
    }
    ADVANCE
}

//? The shape of it, and where the middle of the bell is.
fn picture() -> (Canvas, f32) {
    let mut c = Canvas::new(W, H);
    let mut x = 2.0;
    let mut struck = 0.0;
    for ch in "STRIKE A NOTE".chars() {
        match ch {
            ' ' => {
                x += SPACE;
                continue;
            }
            'T' => fork(&mut c, x),
            'A' => {
                x += 5.0;
                bell(&mut c, x);
                struck = x + THICK / 2.0 + 2.0 * DOT;
                x += 5.0;
            }
            'O' => {
                x += 2.5;
                note(&mut c, x);
                x += 2.5;
            }
            _ => {
                x += plain(&mut c, ch, x);
                continue;
            }
        }
        x += ADVANCE;
    }
    (c, struck)
}

//? How far into the metal a place is: 0 outside, 1 at the edge, and so on inward.
fn depths(c: &Canvas) -> Vec<f32> {
    let on = |x: i32, y: i32| c.get(x, y).is_some_and(|p| p.1 > 0.0);
    let deep = |x: i32, y: i32| {
        if !on(x, y) {
            return 0.0;
        }
        let mut near = 5.0f32;
        for dy in -5..=5i32 {
            for dx in -5..=5i32 {
                if !on(x + dx, y + dy) {
                    near = near.min((dx as f32).hypot(dy as f32));
                }
            }
        }
        near
    };
    (0..H as i32)
        .flat_map(|y| (0..W as i32).map(move |x| (x, y)))
        .map(|(x, y)| deep(x, y))
        .collect()
}

const SHADE: Rgb = rgb(8, 5, 5);

//? How hot a place in the metal is, and how much of it still runs: 0 only glows along the
//? ridge, 1 is molten to its edges.
#[derive(Debug, Clone, Copy, Default)]
pub struct Heat {
    pub glow: f32,
    pub molten: f32,
}

//? Letters as they were cast: worked out once.
pub struct Cast {
    depth: Vec<f32>,
    pub wide: f32,
}

impl Cast {
    fn new(c: &Canvas) -> Self {
        let depth = depths(c);
        let used = |x: i32| (0..H as i32).any(|y| depth[(y * W as i32 + x) as usize] > 0.0);
        let wide = (0..W as i32).rev().find(|x| used(*x)).unwrap_or(0) as f32;
        Self { depth, wide }
    }

    //? A word in the game's letters, with nothing done to them.
    pub fn word(text: &str) -> Self {
        let mut c = Canvas::new(W, H);
        let mut x = 2.0;
        for ch in text.chars() {
            x += if ch == ' ' {
                2.0 * SPACE
            } else {
                plain(&mut c, ch, x)
            };
        }
        Self::new(&c)
    }

    fn at(&self, x: i32, y: i32) -> f32 {
        if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
            self.depth[(y * W as i32 + x) as usize]
        } else {
            0.0
        }
    }

    //? Its top left on the screen when its middle is at `centre`.
    pub fn origin(&self, centre: Vec2) -> Vec2 {
        (centre - Vec2::new(self.wide, H as f32) / 2.0).round()
    }

    //? Draw it. `dip` and `light` as for the logo, by the distance from the middle. `heat`
    //? by the place in the word; where it is None the mould is still empty.
    pub fn draw(
        &self,
        ctx: &mut Context<JourneyAction>,
        origin: Vec2,
        alpha: f32,
        (dip, light): (impl Fn(f32) -> f32, impl Fn(f32) -> f32),
        heat: impl Fn(i32, i32) -> Option<Heat>,
    ) {
        const COOL: Rgb = rgb(176, 62, 18);
        const HOT: Rgb = rgb(255, 170, 66);
        const WHITE: Rgb = rgb(255, 246, 212);
        for x in -2..=W as i32 + 1 {
            let dx = x as f32 - self.wide / 2.0;
            let (lower, base) = (dip(dx).round(), light(dx));
            let colour = |y: i32| -> Option<[f32; 4]> {
                let d = self.at(x, y);
                if d > 0.0 {
                    //* The cut: which way this side of the stroke faces.
                    let out = Vec2::new(
                        self.at(x - 1, y) - self.at(x + 1, y),
                        self.at(x, y - 1) - self.at(x, y + 1),
                    );
                    let faces = out.normalize_or_zero().dot(Vec2::new(-0.42, 0.91));
                    let Some(Heat { glow, molten }) = heat(x, y) else {
                        //* Pressed into the sand: its far side catches a little light.
                        let wall = if d < 1.6 { (-faces).max(0.0) } else { 0.0 };
                        return Some(linear(mix(SHADE, rgb(58, 42, 34), wall), alpha));
                    };
                    let face = ramp(&BRONZE_RAMP, base - 0.06 + 0.34 * faces, x, y);
                    //* A thin bright line where the edge looks straight at the fire.
                    let edge = if d < 1.6 {
                        ((faces - 0.55) / 0.35).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let face = mix(face, rgb(255, 236, 176), 0.75 * edge);
                    //* The ridge, where it is thickest, is the last to cool.
                    let core = ((d - 2.3) / 1.4).clamp(0.0, 1.0);
                    let metal = if glow < 0.6 {
                        mix(COOL, HOT, glow / 0.6)
                    } else {
                        mix(HOT, WHITE, (glow - 0.6) / 0.4)
                    };
                    let much = (core * (0.40 + 0.60 * glow)).max(molten);
                    return Some(linear(mix(face, metal, much), alpha));
                }
                //* Its shadow goes up the bell, away from the fire.
                if self.at(x, y + 1) > 0.0 || self.at(x - 1, y + 2) > 0.0 {
                    return Some(linear(SHADE, 0.80 * alpha));
                }
                let beside = self.at(x - 1, y) > 0.0 || self.at(x + 1, y) > 0.0;
                (beside || self.at(x - 1, y + 3) > 0.0).then(|| linear(SHADE, 0.45 * alpha))
            };
            let mut y = -3;
            while y <= H as i32 {
                let Some(col) = colour(y) else {
                    y += 1;
                    continue;
                };
                let start = y;
                while y <= H as i32 && colour(y) == Some(col) {
                    y += 1;
                }
                ctx.draw_rect_layer(
                    RenderLayer::Debug,
                    origin + Vec2::new(x as f32, start as f32 + lower),
                    Vec2::new(1.0, (y - start) as f32),
                    col,
                );
            }
        }
    }

    //? Its glow on what it lies in, as strong at each x as `heat` says. It runs on past the
    //? word and is gone before it ends, so that it has no edge anywhere.
    pub fn glow(
        &self,
        ctx: &mut Context<JourneyAction>,
        origin: Vec2,
        alpha: f32,
        dip: impl Fn(f32) -> f32,
        heat: impl Fn(f32) -> f32,
    ) {
        const PAST: f32 = 80.0;
        let (mid, reach) = ((TOP + FOOT) / 2.0, 44.0);
        let mut x = -PAST;
        while x < self.wide + PAST {
            let near = (x + PAST).min(self.wide + PAST - x) / (PAST * 1.5);
            let near = near.clamp(0.0, 1.0);
            let glow = heat(x) * near * near * (3.0 - 2.0 * near);
            let lower = dip(x - self.wide / 2.0).round();
            let mut y = mid - reach;
            while glow > 0.01 && y < mid + reach {
                let off = (y + 1.0 - mid) / reach;
                let soft = (1.0 - off * off).powi(2);
                ctx.draw_rect_additive_layer(
                    RenderLayer::Debug,
                    (origin + Vec2::new(x, y + lower)).round(),
                    Vec2::new(2.0, 2.0),
                    [1.0, 0.45, 0.12, 0.07 * glow * soft * alpha],
                );
                y += 2.0;
            }
            x += 2.0;
        }
    }
}

//? The name of the game.
pub struct Logo {
    cast: Cast,
    //* The middle of the A.
    struck: f32,
}

impl Default for Logo {
    fn default() -> Self {
        Self::new()
    }
}

impl Logo {
    pub fn new() -> Self {
        let (c, struck) = picture();
        Self {
            cast: Cast::new(&c),
            struck,
        }
    }

    //? How much of the blow is at a place, `t` seconds after it: a front going outward, and
    //? what it leaves behind it.
    fn wave(&self, x: f32, t: f32) -> f32 {
        let front = (x - self.struck).abs() - 190.0 * t;
        let at = if front > 0.0 {
            (-(front / 16.0).powi(2)).exp()
        } else {
            (front / 70.0).exp()
        };
        at * (1.0 - t / 4.0).max(0.0)
    }

    //? Draw it with its middle at `centre`. `time`: seconds since the tune's first blow.
    //? `dip`: how much lower it runs at a distance from
    //? the middle, for casting it round a bell. `light`: the light on the bronze there.
    pub fn draw(
        &self,
        ctx: &mut Context<JourneyAction>,
        centre: Vec2,
        (time, alpha): (f32, f32),
        dip: impl Fn(f32) -> f32,
        light: impl Fn(f32) -> f32,
    ) {
        let wide = self.cast.wide;
        let origin = self.cast.origin(centre);
        let t = time.rem_euclid(ROUND);
        //? Banked, breathing a little; and the blow going through it, outward.
        let heat = |x: i32, _| {
            let x = x as f32;
            let breath = 0.05 * (time * 1.3 + x * 0.021).sin();
            Some(Heat {
                glow: 0.16 + breath + 0.84 * self.wave(x, t),
                molten: 0.0,
            })
        };
        self.cast.draw(ctx, origin, alpha, (&dip, &light), heat);
        self.cast
            .glow(ctx, origin, alpha, &dip, |x| self.wave(x, t));

        //? The clapper, on a short rod under the bar, going from side to side with the tune.
        let hang = Vec2::new(self.struck - 1.0, TOP + 3.3 * DOT + 1.5);
        let swing = overture::clapper(time);
        let ball = hang + rotate(Vec2::new(0.0, 16.0), swing);
        let off = self.struck - wide / 2.0;
        let base = light(off);
        let down = Vec2::new(0.0, dip(off).round());
        for k in 0..14 {
            let p = (origin + down + hang.lerp(ball, k as f32 / 14.0)).round();
            let metal = linear(ramp(&BRONZE_RAMP, base, 0, 0), alpha);
            ctx.draw_rect_layer(RenderLayer::Debug, p, Vec2::new(2.0, 2.0), metal);
        }
        for y in -5..=5i32 {
            for x in -5..=5i32 {
                let q = Vec2::new(x as f32, y as f32);
                let d = q.length();
                if d > 4.9 {
                    continue;
                }
                let faces = q.normalize_or_zero().dot(Vec2::new(-0.42, 0.91));
                let metal = ramp(&BRONZE_RAMP, base + 0.07 * d * faces, x, y);
                let metal = if d > 4.2 { SHADE } else { metal };
                let p = (origin + down + ball).round() + q;
                let col = linear(metal, alpha);
                ctx.draw_rect_layer(RenderLayer::Debug, p, Vec2::ONE, col);
            }
        }

        //? The string: still at its ends, shaking widest under the A, and dying away.
        let ends = wide / 2.0;
        let loud = if t > 0.05 { (-0.9 * t).exp() } else { 0.0 };
        let mut last = 0.0f32;
        for x in 0..=wide as i32 {
            let dx = x as f32 - ends;
            let off = (x as f32 - self.struck) / ends;
            let hold = (1.0 - (dx / ends).powi(2)).max(0.0);
            let shape = (off * 13.0).cos() * (-(off * 2.2).powi(2)).exp();
            let up = (4.5 * loud * hold * shape * (time * 31.0).sin()).round();
            let y = FOOT + 7.0 + dip(dx).round() - up;
            let (top, tall) = (y.min(y + up - last), (up - last).abs().max(1.0));
            last = up;
            let lit = (light(dx) + 0.12 + 0.4 * loud * hold).min(1.0);
            let fade = (hold * 6.0).min(1.0) * alpha;
            let at = origin + Vec2::new(x as f32, top);
            let metal = ramp(&BRONZE_RAMP, lit, 0, 0);
            let shade = linear(SHADE, 0.7 * fade);
            ctx.draw_rect_layer(RenderLayer::Debug, at - Vec2::Y, Vec2::new(1.0, 1.0), shade);
            let size = Vec2::new(1.0, tall);
            ctx.draw_rect_layer(RenderLayer::Debug, at, size, linear(metal, fade));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_of_the_name_is_cut_off() {
        let (c, _) = picture();
        let used = |x: i32| (0..H as i32).any(|y| c.get(x, y).unwrap().1 > 0.0);
        assert!(!used(W as i32 - 1) && (0..W as i32).any(used));
        assert!((0..W as i32).all(|x| c.get(x, 0).unwrap().1 == 0.0));
    }
}
