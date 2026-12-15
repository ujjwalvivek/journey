/**--------------------------------------------------------------------------------
 *!  The title scene, painted in code (docs/UI.md).
 *?  Two looks, picked with JOURNEY_TITLE_STYLE (well is the default):
 *?    well: looking down the tower shaft at night from its rim, the tuner on a
 *?          beam over the drop, bells being lowered on chains, the furnace
 *?          glowing at the bottom. Ray traced once into a still picture.
 *?    bell: close on the bronze of the great bell; the menu is cast round its
 *?          sound bow and the bell turns to the chosen word.
 *?  Chains, embers and the glow move each frame.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, fbm, hash, linear, mix, rand01, rgb, value_noise};
use super::world::{BELL_OUTLINE, BRONZE_RAMP, paint_bell, ramp};
use crate::input::JourneyAction;
use engine::{Context, Rect, RenderLayer, Vec2, Vec3};

pub const W: u32 = 640;
pub const H: u32 = 360;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleStyle {
    Well,
    Bell,
}

impl TitleStyle {
    pub fn from_env() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var("JOURNEY_TITLE_STYLE").is_ok_and(|v| v.eq_ignore_ascii_case("well")) {
            return Self::Well;
        }
        Self::Bell
    }
}

// ---------------------------------------------------------------------------
// The well: the shaft as a box, x and z from -1 to 1, y going down from the rim
// ---------------------------------------------------------------------------

//? The furnace floor, and the top of the walls.
const DEPTH: f32 = 9.0;
const TOP: f32 = -1.6;
//? The eye: just above the rim by the near wall, looking down at about 62 degrees.
const CAM: Vec3 = Vec3::new(0.0, -0.5, -0.9);
const PITCH: f32 = 1.08;
const FOCAL: f32 = 300.0;
//? The shaft sits right of centre, leaving the left for the title.
const CENTRE_X: f32 = 410.0;
const COURSE: f32 = 0.09;
const BLOCK: f32 = 0.22;
const TIER_START: f32 = 0.55;
const TIER_STEP: f32 = 1.35;
const TIER_DEPTH: f32 = 0.42;
//? Timber beams across the shaft: the near one is broken off; she stands on it.
const BEAMS: [(Vec3, Vec3); 2] = [
    (Vec3::new(-1.0, 1.80, -0.30), Vec3::new(0.30, 1.87, -0.22)),
    (Vec3::new(-1.0, 4.60, 0.30), Vec3::new(1.0, 4.68, 0.38)),
];
//? Where she stands, on the near beam.
const TUNER_FEET: Vec3 = Vec3::new(0.16, 1.80, -0.26);

const NIGHT: Rgb = rgb(24, 28, 48);
const MOON: Rgb = rgb(124, 144, 200);
const FIRE: Rgb = rgb(255, 116, 44);
const EMBER: Rgb = rgb(255, 196, 120);
const STONE: Rgb = rgb(92, 84, 80);
const TIMBER: Rgb = rgb(114, 80, 48);
const CHAIN_LIT: Rgb = rgb(132, 126, 132);
const CHAIN_DARK: Rgb = rgb(52, 48, 54);
const COAT: Rgb = rgb(96, 120, 156);
const COAT_DARK: Rgb = rgb(50, 62, 88);
const HAIR: Rgb = rgb(40, 38, 48);
const HAIR_HI: Rgb = rgb(92, 92, 112);
const WRAP: Rgb = rgb(196, 188, 168);
const ROD: Rgb = rgb(186, 196, 214);
const TUNER_BLUE: Rgb = rgb(158, 204, 255);

fn basis() -> (Vec3, Vec3, Vec3) {
    let (s, c) = PITCH.sin_cos();
    (
        Vec3::new(0.0, s, c),     //* forward
        Vec3::new(1.0, 0.0, 0.0), //* screen right
        Vec3::new(0.0, c, -s),    //* screen down
    )
}

//? Screen position of a point in the shaft, and how many pixels one unit is there.
pub fn project(p: Vec3) -> Option<(Vec2, f32)> {
    let (f, r, d) = basis();
    let rel = p - CAM;
    let zf = rel.dot(f);
    if zf < 0.05 {
        return None;
    }
    let k = FOCAL / zf;
    Some((
        Vec2::new(CENTRE_X + rel.dot(r) * k, H as f32 / 2.0 + rel.dot(d) * k),
        k,
    ))
}

fn ray(x: f32, y: f32) -> Vec3 {
    let (f, r, d) = basis();
    f + r * ((x - CENTRE_X) / FOCAL) + d * ((y - H as f32 / 2.0) / FOCAL)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wall {
    Left,
    Right,
    Far,
    Near,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Wall(Wall),
    Floor,
    Sky,
    //? A beam, and the axis of the face that was hit (0 x, 1 y, 2 z) and its sign.
    Beam(usize, usize, bool),
}

#[derive(Clone, Copy)]
struct Surf {
    hit: Hit,
    p: Vec3,
    t: f32,
}

impl Surf {
    //? Position along the wall, -1..1.
    fn along(&self) -> f32 {
        match self.hit {
            Hit::Wall(Wall::Left | Wall::Right) => self.p.z,
            _ => self.p.x,
        }
    }
    fn course(&self) -> i32 {
        (self.p.y / COURSE).floor() as i32
    }
    fn block(&self) -> i32 {
        let offset = if self.course() & 1 == 0 { 0.0 } else { 0.5 };
        (self.along() / BLOCK + offset).floor() as i32
    }
}

fn trace(x: f32, y: f32) -> Surf {
    let d = ray(x, y);
    let mut best = (f32::MAX, Hit::Sky);
    let mut try_plane = |t: f32, hit: Hit| {
        if t > 0.0 && t < best.0 {
            best = (t, hit);
        }
    };
    if d.x < 0.0 {
        try_plane((-1.0 - CAM.x) / d.x, Hit::Wall(Wall::Left));
    }
    if d.x > 0.0 {
        try_plane((1.0 - CAM.x) / d.x, Hit::Wall(Wall::Right));
    }
    if d.z > 0.0 {
        try_plane((1.0 - CAM.z) / d.z, Hit::Wall(Wall::Far));
    }
    if d.z < 0.0 {
        try_plane((-1.0 - CAM.z) / d.z, Hit::Wall(Wall::Near));
    }
    if d.y > 0.0 {
        try_plane((DEPTH - CAM.y) / d.y, Hit::Floor);
    }
    let (mut t, mut hit) = best;
    if (CAM + d * t).y < TOP {
        hit = Hit::Sky;
    }
    //? Beams: the slab test against each box.
    for (i, (lo, hi)) in BEAMS.iter().enumerate() {
        let (mut t0, mut t1, mut axis, mut neg) = (0.0f32, t, 0usize, false);
        let mut miss = false;
        for a in 0..3 {
            let (o, dir, l, h) = (CAM[a], d[a], lo[a], hi[a]);
            if dir.abs() < 1e-6 {
                if o < l || o > h {
                    miss = true;
                }
                continue;
            }
            let (mut ta, mut tb) = ((l - o) / dir, (h - o) / dir);
            let entering_neg = ta < tb;
            if ta > tb {
                std::mem::swap(&mut ta, &mut tb);
            }
            if ta > t0 {
                t0 = ta;
                axis = a;
                neg = entering_neg;
            }
            t1 = t1.min(tb);
        }
        if !miss && t0 < t1 && t0 > 0.0 && t0 < t {
            t = t0;
            hit = Hit::Beam(i, axis, neg);
        }
    }
    Surf {
        hit,
        p: CAM + d * t,
        t,
    }
}

const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

//? Snap a colour to coarse steps with ordered dither, so gradients read as pixel art.
fn posterize(c: Rgb, x: i32, y: i32) -> Rgb {
    let d = (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0;
    let step = 14.0;
    let q = |v: f32| (((v / step) + d - 0.5).round() * step).clamp(0.0, 255.0);
    [q(c[0]), q(c[1]), q(c[2])]
}

//? Moonlight from the open top, fading down the shaft; firelight from the bottom.
fn moon_at(y: f32) -> f32 {
    (-(y - TOP) * 0.3).exp()
}
fn fire_at(y: f32) -> f32 {
    (-(DEPTH - y) * 0.42).exp()
}

fn lit(base: Rgb, lum: f32, moon: f32, fire: f32) -> Rgb {
    let l = |i: usize, amb: f32| {
        base[i] * lum * (amb + MOON[i] / 255.0 * 0.95 * moon + FIRE[i] / 255.0 * 1.3 * fire)
    };
    [l(0, 0.14), l(1, 0.14), l(2, 0.2)]
}

fn well_pixel(x: i32, y: i32) -> Rgb {
    let (xf, yf) = (x as f32 + 0.5, y as f32 + 0.5);
    let s = trace(xf, yf);
    let fire = fire_at(s.p.y);
    let col = match s.hit {
        Hit::Sky => NIGHT,
        Hit::Floor => {
            //? Molten metal with a crust, white-hot in the middle.
            let r = Vec2::new(s.p.x, s.p.z).length();
            let crust = fbm(s.p.x * 4.0 + 9.0, s.p.z * 4.0 + 9.0, 9, 3);
            let mut c = mix(rgb(255, 236, 170), rgb(240, 112, 36), (r / 1.2).min(1.0));
            if crust > 0.58 {
                c = mix(c, rgb(110, 36, 16), ((crust - 0.58) * 4.0).min(0.85));
            }
            c
        }
        Hit::Beam(_, axis, neg) => {
            let grain = 0.85 + 0.3 * value_noise(s.p.x * 30.0, s.p.y * 200.0 + s.p.z * 200.0, 3);
            match (axis, neg) {
                (1, true) => lit(TIMBER, 1.25 * grain, moon_at(s.p.y) * 1.2, fire), //* top
                (1, false) => lit(TIMBER, 0.9 * grain, 0.0, fire * 1.6),            //* underside
                _ => lit(TIMBER, 0.7 * grain, moon_at(s.p.y) * 0.5, fire),
            }
        }
        Hit::Wall(wall) => {
            let right = trace(xf + 1.0, yf);
            let below = trace(xf, yf + 1.0);
            let joint =
                |o: &Surf| o.hit == s.hit && (o.course() != s.course() || o.block() != s.block());
            let mortar = joint(&right) || joint(&below);
            let seed = wall as u32 * 7 + 3;
            let mut lum = (0.82 + 0.3 * rand01(s.block(), s.course(), seed))
                * (0.9 + 0.2 * value_noise(xf * 0.5, yf * 0.5, 11));
            let moon = moon_at(s.p.y)
                * match wall {
                    Wall::Far => 1.0,
                    Wall::Left => 0.8,
                    Wall::Right => 0.55,
                    Wall::Near => 0.4,
                };

            //? Galleries: a ring of arched openings every few metres down, lamps in some.
            let mut opening = None;
            let tier = ((s.p.y - TIER_START) / TIER_STEP).floor();
            let fz = (s.p.y - TIER_START - tier * TIER_STEP) / TIER_DEPTH;
            if tier >= 0.0 {
                if (-0.12..0.0).contains(&fz) {
                    lum *= 1.5; //* the ledge lip
                } else if (0.0..1.0).contains(&fz) {
                    let cell = s.along() * 2.0 + 0.5;
                    let fu = ((cell - cell.floor()) - 0.5) / 0.26;
                    let top = 0.14 + 0.32 * (1.0 - (1.0 - fu * fu).max(0.0).sqrt());
                    if fu.abs() < 1.0 && fz > top && fz < 0.94 {
                        let lamp =
                            rand01(cell.floor() as i32, tier as i32, seed + 40) < 0.2 + 2.0 * fire;
                        opening = Some((lamp, fz));
                    } else if fu.abs() < 1.2 && fz > top - 0.08 && fz < 0.97 {
                        lum *= 1.3; //* arch stones
                    }
                    if fz < 0.07 {
                        lum *= 0.65; //* shadow under the ledge
                    }
                }
            }
            if mortar {
                lum *= 0.5;
            }
            match opening {
                Some((true, fz)) => mix(
                    rgb(24, 12, 10),
                    rgb(206, 104, 44),
                    (fz - 0.3).max(0.0) * 1.5,
                ),
                Some((false, _)) => rgb(10, 9, 14),
                None => lit(STONE, lum, moon, fire),
            }
        }
    };
    //? Smoke: thicker with distance, warm near the fire.
    let col = if matches!(s.hit, Hit::Floor) {
        col
    } else {
        let smoke = fbm(xf * 0.02, yf * 0.03, 5, 4);
        let haze = (1.0 - (-s.t * 0.075).exp()) * (0.5 + 0.7 * smoke);
        let haze_col = mix(NIGHT, rgb(176, 78, 34), (fire * 2.2).min(1.0));
        mix(col, haze_col, haze.min(0.8))
    };
    posterize(col, x, y)
}

//? The tuner from behind, about 40 pixels tall, feet at (fx, fy).
fn paint_tuner_back(c: &mut Canvas, fx: i32, fy: i32) {
    #[derive(Clone, Copy, PartialEq)]
    enum Part {
        Leg,
        Coat,
        Arm,
        Hair,
        Braid,
        Tie,
        Rod,
    }
    let part = |x: i32, y: i32| -> Option<Part> {
        let (lx, ly) = ((x - fx) as f32 + 0.5, (y - fy) as f32 + 0.5);
        //? Braid down the middle of her back, with a wrap at its end.
        if (-33.0..-21.0).contains(&ly) && (lx - 0.3 * ((ly + 33.0) * 0.5).sin()).abs() < 1.2 {
            return Some(if ly > -23.0 { Part::Tie } else { Part::Braid });
        }
        let head = Vec2::new(lx, ly) - Vec2::new(0.0, -36.5);
        if head.x * head.x / 12.0 + head.y * head.y / 14.0 < 1.0 {
            return Some(Part::Hair);
        }
        if (-34.0..-32.0).contains(&ly) && lx.abs() < 2.0 {
            return Some(Part::Hair);
        }
        //? The rod in her right hand, carried point down and a little out.
        let rod_t = (ly + 18.0) / 16.0;
        if (0.0..=1.0).contains(&rod_t) && (lx - (7.5 + rod_t * 4.0)).abs() < 0.7 {
            return Some(Part::Rod);
        }
        //? Arms hang at her sides, slightly away from the coat.
        for side in [-1.0f32, 1.0] {
            let ax = side * (6.4 + (ly + 31.0) * 0.06);
            if (-31.0..-17.0).contains(&ly) && (lx - ax).abs() < 1.4 {
                return Some(Part::Arm);
            }
        }
        //? The coat: narrow at the shoulders and waist, flaring to the knees.
        if (-32.0..-9.0).contains(&ly) {
            let t = (ly + 32.0) / 23.0;
            let hw = if t < 0.42 {
                5.8 - 1.6 * (t / 0.42)
            } else {
                4.2 + 3.6 * ((t - 0.42) / 0.58).powf(1.3)
            };
            if lx.abs() < hw {
                return Some(Part::Coat);
            }
        }
        if (-10.0..0.0).contains(&ly) && ((lx + 2.4).abs() < 1.2 || (lx - 2.4).abs() < 1.2) {
            return Some(Part::Leg);
        }
        None
    };

    for y in fy - 44..fy {
        for x in fx - 14..fx + 14 {
            let Some(p) = part(x, y) else {
                continue;
            };
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| part(x + dx, y + dy).is_none());
            let lx = x - fx;
            let ly = y - fy;
            let col = if edge && p != Part::Rod {
                //? Rim light: cold moon on her shoulders, the fire's warmth along her sides.
                if part(x, y - 1).is_none() {
                    rgb(150, 170, 210)
                } else {
                    rgb(214, 128, 70)
                }
            } else {
                match p {
                    Part::Coat => {
                        let fold = (lx + 40) % 4 == 0 && ly > -20;
                        let slit = lx == 0 && ly > -16;
                        if slit || fold {
                            COAT_DARK
                        } else {
                            mix(COAT, COAT_DARK, ((ly + 32) as f32 / 26.0).clamp(0.0, 1.0))
                        }
                    }
                    Part::Arm => {
                        if ly > -20 {
                            WRAP
                        } else {
                            COAT_DARK
                        }
                    }
                    Part::Leg => rgb(34, 30, 36),
                    Part::Hair => {
                        if (lx + ly) % 3 == 0 {
                            HAIR_HI
                        } else {
                            HAIR
                        }
                    }
                    Part::Braid => {
                        if ly % 2 == 0 {
                            HAIR_HI
                        } else {
                            HAIR
                        }
                    }
                    Part::Tie => WRAP,
                    Part::Rod => ROD,
                }
            };
            c.set(x, y, col, 1.0);
        }
    }
    //? A dark outline so she reads against the stone.
    let mut outline = Vec::new();
    for y in fy - 45..fy + 1 {
        for x in fx - 15..fx + 15 {
            if part(x, y).is_none()
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| part(x + dx, y + dy).is_some_and(|p| p != Part::Rod))
                && y < fy
            {
                outline.push((x, y));
            }
        }
    }
    for (x, y) in outline {
        c.set(x, y, rgb(14, 12, 18), 1.0);
    }
}

//? Darken the lower left, where the title and the menu sit.
fn shade_for_text(c: &mut Canvas) {
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let fx = (1.0 - x as f32 / 300.0).clamp(0.0, 1.0);
            let fy = ((y as f32 - 140.0) / 110.0).clamp(0.0, 1.0);
            let k = (fx * fy).powf(0.8) * 0.6;
            if k > 0.0 {
                c.blend(x, y, rgb(8, 8, 14), k);
            }
        }
    }
}

fn paint_well() -> Canvas {
    let mut c = Canvas::new(W, H);
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            c.set(x, y, well_pixel(x, y), 1.0);
        }
    }
    paint_chains(&mut c);
    shade_for_text(&mut c);
    if let Some((at, _)) = project(TUNER_FEET) {
        paint_tuner_back(&mut c, at.x.round() as i32, at.y.round() as i32);
    }
    c
}

//? Chains and the bells on them, hidden where something nearer is in the way.
fn paint_chains(c: &mut Canvas) {
    let (sin, cos) = PITCH.sin_cos();
    let in_front = |at: Vec2, p: Vec3| {
        let (x, y) = (at.x.floor(), at.y.floor());
        x >= 0.0
            && y >= 0.0
            && x < W as f32
            && y < H as f32
            && (p - CAM).length() < trace(x + 0.5, y + 0.5).t
    };
    for &(x, z, deep, bell) in &CHAINS {
        let fire = fire_at(deep);
        //? Start where the chain comes into view in front of the eye.
        let top = (CAM.y + (0.3 - (z - CAM.z) * cos) / sin).max(TOP - 2.0);
        let mut y = top;
        while y < deep {
            let p = Vec3::new(x, y, z);
            if let Some((at, k)) = project(p) {
                let width = (k * 0.012).clamp(1.0, 3.0).round() as i32;
                let link = (y / 0.05).floor() as i32;
                let base = if link % 2 == 0 { CHAIN_LIT } else { CHAIN_DARK };
                let col = mix(base, rgb(170, 80, 36), (fire_at(y) * 3.0).min(0.7));
                for w in 0..width {
                    let at = at + Vec2::new(w as f32 - (width / 2) as f32, 0.0);
                    if in_front(at, p) {
                        let shade = if w == width - 1 && width > 1 {
                            CHAIN_DARK
                        } else {
                            col
                        };
                        c.set(
                            at.x as i32,
                            at.y as i32,
                            posterize(shade, at.x as i32, at.y as i32),
                            1.0,
                        );
                    }
                }
                y += 0.4 / k.max(1.0);
            } else {
                y += 0.01;
            }
        }
        if !bell {
            continue;
        }
        let end = Vec3::new(x, deep, z);
        let Some((at, k)) = project(end) else {
            continue;
        };
        let (w, h) = ((0.26 * k).round() as i32, (0.3 * k).round() as i32);
        let mut b = Canvas::new(w as u32 + 2, h as u32 + 2);
        paint_bell(&mut b, 1, 1, w, h, 0.55 + 0.5 * (fire * 3.0).min(1.0));
        let ox = (at.x - w as f32 / 2.0).round() as i32 - 1;
        let oy = at.y.round() as i32 - 1;
        for by in 0..b.h as i32 {
            for bx in 0..b.w as i32 {
                if let Some((col, a)) = b.get(bx, by)
                    && a > 0.0
                    && in_front(Vec2::new((ox + bx) as f32, (oy + by) as f32), end)
                {
                    c.set(ox + bx, oy + by, col, a);
                }
            }
        }
    }
}

//? Where her rod's tip is on screen, for its hum.
fn rod_tip() -> Option<Vec2> {
    project(TUNER_FEET).map(|(at, _)| at.round() + Vec2::new(11.0, -2.0))
}

//? Chains into the shaft: where they hang (x, z), how deep they reach, and a bell on the end.
const CHAINS: [(f32, f32, f32, bool); 5] = [
    (-0.62, 0.55, 3.2, true),
    (-0.20, 0.80, 6.4, false),
    (0.30, 0.45, 5.2, true),
    (0.62, 0.70, 2.6, true),
    (0.80, -0.10, 4.0, false),
];

// ---------------------------------------------------------------------------
// The bell face
// ---------------------------------------------------------------------------

pub const BELL_CX: f32 = 320.0;
//? Inscription bands: the title round the waist, the menu round the sound bow.
pub const BELL_TITLE_Y: f32 = 112.0;
pub const BELL_MENU_Y: f32 = 247.0;
const BELL_LIP_Y: f32 = 300.0;
const MOULDINGS: [f32; 4] = [64.0, 160.0, 214.0, 280.0];

//? Half the bell's width at height `y`: it flares toward the lip.
pub fn bell_half_width(y: f32) -> f32 {
    272.0 + 56.0 * (y.max(0.0) / BELL_LIP_Y).powi(3)
}

//? How far a ring at `y0` dips at the front: rings are circles seen from a little above.
pub fn bell_ring_y(y0: f32, n: f32) -> f32 {
    y0 + 14.0 * (1.0 - n * n).max(0.0).sqrt()
}

//? Light on the bronze for a surface facing `n` (-1 left edge, 0 front, 1 right edge).
pub fn bell_light(n: f32) -> f32 {
    let nz = (1.0 - n * n).max(0.0).sqrt();
    (-0.5 * n + 0.62 * nz + 0.12).clamp(0.0, 1.0)
}

//? Light on the bronze at the title, at night: almost none from the front; the furnace
//? below lights the lip and fades up the bell, the moon catches a thin rim on the left,
//? and the fire leaves a streak down the front.
pub fn bell_lit(n: f32, y: f32) -> f32 {
    let nz = (1.0 - n * n).max(0.0).sqrt();
    let low = (y / BELL_LIP_Y).clamp(0.0, 1.0);
    let fire = 0.85 * low.powf(2.4) * (0.55 + 0.45 * nz);
    let moon = 0.5 * (-((n + 0.9) / 0.06).powi(2)).exp();
    let streak = 0.18 * (-((n + 0.32) / 0.045).powi(2)).exp() * (0.4 + 0.6 * low);
    0.01 + 0.03 * nz + fire + moon + streak
}

fn paint_bell_face() -> Canvas {
    let mut c = Canvas::new(W, H);
    let lip_hw = bell_half_width(BELL_LIP_Y);
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let (xf, yf) = (x as f32 + 0.5, y as f32 + 0.5);
            let n_lip = ((xf - BELL_CX) / lip_hw).clamp(-1.0, 1.0);
            let lip = bell_ring_y(BELL_LIP_Y, n_lip);
            let hw = bell_half_width(yf);
            let n = (xf - BELL_CX) / hw;
            if n.abs() >= 1.0 || yf > lip {
                //? Behind and under the bell: the dark foundry, the pit glowing below.
                let below = ((yf - 270.0) / 90.0).clamp(0.0, 1.0);
                let centre = (1.0 - ((xf - BELL_CX) / 300.0).abs()).clamp(0.0, 1.0);
                let smoke = fbm(xf * 0.02, yf * 0.035, 13, 4);
                let warm = below * below * centre * (0.5 + 0.7 * smoke);
                let col = mix(rgb(7, 7, 11), rgb(150, 58, 22), warm);
                c.set(x, y, posterize(col, x, y), 1.0);
                continue;
            }
            let base = bell_lit(n, yf);
            let mut l = base;

            //? Mouldings: raised rings, lit on top and dark beneath.
            for m in MOULDINGS {
                let d = yf - bell_ring_y(m, n);
                //? Lit from below at night: the underside of a ring catches the fire.
                let k = 0.25 + base;
                if (-2.0..-1.0).contains(&d) {
                    l -= 0.12 * k;
                } else if (-1.0..1.0).contains(&d) {
                    l += 0.2 * k;
                } else if (1.0..2.5).contains(&d) {
                    l += 0.35 * k;
                } else if (2.5..4.0).contains(&d) {
                    l -= 0.05 * k;
                }
            }
            //? The lip: a bright sound bow edge, then the rim's underside.
            let to_lip = lip - yf;
            if to_lip < 2.0 {
                l += 0.35;
            } else if to_lip < 5.0 {
                l += 0.15;
            }
            let mut col = ramp(&BRONZE_RAMP, l, x, y);
            let patina = fbm(xf * 0.06, yf * 0.09, 17, 4);
            if patina > 0.7 {
                //? Verdigris, only as bright as the light on it.
                let green = crate::art::canvas::scale(rgb(74, 116, 98), (0.2 + base).min(1.0));
                col = mix(col, green, ((patina - 0.7) * 5.0).min(0.4));
            }
            if rand01(x, y, 19) < 0.004 {
                col = mix(col, BELL_OUTLINE, 0.6); //* casting pits
            }
            if hash(x / 3, y, 23).is_multiple_of(97) && base > 0.25 {
                col = mix(col, rgb(255, 230, 170), 0.25); //* fine scratches catching light
            }
            c.set(x, y, col, 1.0);
        }
    }
    c
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// The scene
// ---------------------------------------------------------------------------

pub struct TitleArt {
    pub style: TitleStyle,
    picture: usize,
    glow: usize,
}

impl TitleArt {
    pub fn new(ctx: &mut Context<JourneyAction>, style: TitleStyle) -> Self {
        let picture = match style {
            TitleStyle::Well => paint_well(),
            TitleStyle::Bell => paint_bell_face(),
        };
        let mut glow = Canvas::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                let d =
                    (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - Vec2::splat(32.0)).length() / 32.0;
                let a = (1.0 - d).max(0.0).powf(2.2);
                glow.set(x, y, rgb(255, 255, 255), a);
            }
        }
        Self {
            style,
            picture: ctx.create_texture_rgba(picture.w, picture.h, picture.px, "title"),
            glow: ctx.create_texture_rgba(glow.w, glow.h, glow.px, "title glow"),
        }
    }

    //? Draw the scene with its top-left at `camera` (world pixels).
    pub fn draw(&self, ctx: &mut Context<JourneyAction>, camera: Vec2, time: f32, alpha: f32) {
        let size = Vec2::new(W as f32, H as f32);
        ctx.draw_sprite_from_sheet_layer(
            RenderLayer::Effects,
            camera,
            size,
            [1.0, 1.0, 1.0, alpha],
            Rect::new(0.0, 0.0, size.x, size.y),
            false,
            self.picture,
        );
        match self.style {
            TitleStyle::Well => self.draw_well(ctx, camera, time, alpha),
            TitleStyle::Bell => self.draw_bell(ctx, camera, time, alpha),
        }
    }

    fn px(ctx: &mut Context<JourneyAction>, at: Vec2, c: Rgb, alpha: f32) {
        //? Rects batch apart from textures, so on the picture's layer they would sit under it.
        ctx.draw_rect_layer(RenderLayer::Debug, at.round(), Vec2::ONE, linear(c, alpha));
    }

    fn draw_well(&self, ctx: &mut Context<JourneyAction>, camera: Vec2, time: f32, alpha: f32) {
        //? Embers rising from the furnace, growing as they come up toward us.
        for i in 0..70 {
            let r = |k: u32| rand01(i, k as i32, 51);
            let life = 5.0 + 3.0 * r(0);
            let phase = ((time + r(1) * life) / life).fract();
            let y = DEPTH - phase * 9.5;
            let drift = (time * 0.9 + r(4) * 9.0).sin() * 0.08 * phase;
            let p = Vec3::new((r(2) - 0.5) * 1.6 + drift, y, (r(3) - 0.5) * 1.6);
            let Some((at, k)) = project(p) else {
                continue;
            };
            if at.x < 0.0 || at.x > W as f32 || at.y < 0.0 || at.y > H as f32 {
                continue;
            }
            let a = (phase * std::f32::consts::PI).sin().min(0.9) * alpha;
            let c = mix(EMBER, rgb(255, 120, 50), phase);
            Self::px(ctx, camera + at, c, a);
            if k > 140.0 {
                Self::px(ctx, camera + at + Vec2::new(0.0, 1.0), c, a * 0.6);
            }
        }

        //? The rod's tip hums blue.
        if let Some(tip) = rod_tip() {
            let hum = 0.5 + 0.5 * (time * 2.4).sin();
            Self::px(ctx, camera + tip, TUNER_BLUE, alpha * (0.4 + 0.6 * hum));
        }

        //? The furnace light breathes.
        if let Some((at, k)) = project(Vec3::new(0.0, DEPTH, 0.0)) {
            let breath = 0.45 + 0.08 * (time * 0.8).sin() + 0.04 * (time * 3.7).sin();
            let size = Vec2::new(k * 7.0, k * 5.0);
            ctx.draw_sprite_from_sheet_additive_layer(
                RenderLayer::Effects,
                camera + at - size / 2.0,
                size,
                linear(rgb(255, 120, 50), breath * alpha),
                Rect::new(0.0, 0.0, 64.0, 64.0),
                false,
                self.glow,
            );
        }
    }

    fn draw_bell(&self, ctx: &mut Context<JourneyAction>, camera: Vec2, time: f32, alpha: f32) {
        for i in 0..36 {
            let r = |k: u32| rand01(i, k as i32, 61);
            let life = 4.0 + 3.0 * r(0);
            let phase = ((time + r(1) * life) / life).fract();
            let x = BELL_CX + (r(2) - 0.5) * 560.0 + (time * 1.3 + r(3) * 7.0).sin() * 4.0;
            let y = H as f32 + 4.0 - phase * 70.0;
            let a = (phase * std::f32::consts::PI).sin() * alpha;
            Self::px(ctx, camera + Vec2::new(x, y), EMBER, a);
        }
        let breath =
            0.34 + 0.06 * (time * 0.8).sin() + 0.04 * (time * 5.3).sin() * (time * 2.1).sin();
        let size = Vec2::new(600.0, 170.0);
        ctx.draw_sprite_from_sheet_additive_layer(
            RenderLayer::Effects,
            camera + Vec2::new(BELL_CX, H as f32 + 20.0) - size / 2.0,
            size,
            linear(rgb(255, 110, 40), breath * alpha),
            Rect::new(0.0, 0.0, 64.0, 64.0),
            false,
            self.glow,
        );
    }
}
