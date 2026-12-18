/**--------------------------------------------------------------------------------
 *!  What the full screen is made of (step 18, UI.md): a cast bronze face with a sunk
 *!  field, the bell in section with its five rings, and the two leaves of the book.
 *?  Painted once, in the bronze of the other bells. pages.rs puts the words on it.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, fbm, mix, rand01, rgb, scale, value_noise};
use super::world::{BELL_OUTLINE, paint_bell_with, ramp};
use crate::great_swing::{TALL, half_at};
use crate::input::JourneyAction;
use engine::{Context, Rect, RenderLayer, Vec2};
use std::cell::Cell;

pub const VIEW: Vec2 = Vec2::new(640.0, 360.0);
//? The sunk field everything sits in.
pub const FIELD: Rect = Rect {
    x: 22.0,
    y: 40.0,
    w: 596.0,
    h: 288.0,
};

//? The bell: where its middle and its crown are, and how much smaller than the great one.
pub const BELL_X: f32 = 186.0;
const CROWN_Y: f32 = 80.0;
const SMALL: f32 = 0.5;
//? How thick the rings are.
const BAND: f32 = 6.0;

//? A bell's five notes, the highest at the top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ring {
    Nominal,
    Quint,
    Tierce,
    Prime,
    Hum,
}

impl Ring {
    pub const ALL: [Self; 5] = [
        Self::Nominal,
        Self::Quint,
        Self::Tierce,
        Self::Prime,
        Self::Hum,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Nominal => "NOMINAL",
            Self::Quint => "QUINT",
            Self::Tierce => "TIERCE",
            Self::Prime => "PRIME",
            Self::Hum => "HUM",
        }
    }

    //? How far down from the crown, in the great bell's own measure.
    fn down(self) -> f32 {
        78.0 + 80.0 * self as usize as f32
    }

    pub fn y(self) -> f32 {
        CROWN_Y + self.down() * SMALL
    }

    //? Half its width: it sits against the inside of the wall.
    fn half(self) -> f32 {
        half_at(self.down()) * SMALL - wall(self.down()) + 1.0
    }

    fn dip(self) -> f32 {
        (self.half() * 0.11).round()
    }

    //? A point on the near side of it, `u` from -1 (left) to 1.
    pub fn at(self, u: f32) -> Vec2 {
        Vec2::new(
            BELL_X + self.half() * u,
            self.y() + self.dip() * (1.0 - u * u).sqrt(),
        )
        .round()
    }

    //? Where the outside of the bell is at its height.
    pub fn outside(self) -> f32 {
        (BELL_X + half_at(self.down()) * SMALL).round()
    }
}

//? How thick the bell's wall is, so far down: thickest at the sound bow.
fn wall(d: f32) -> f32 {
    let t = (d / TALL).clamp(0.0, 1.0);
    9.0 + 11.0 * (-((t - 0.90) / 0.10).powi(2)).exp()
}

const BRONZE: [Rgb; 6] = [
    rgb(26, 15, 12),
    rgb(50, 30, 20),
    rgb(84, 53, 30),
    rgb(130, 85, 44),
    rgb(188, 130, 68),
    rgb(240, 190, 112),
];
const DARK: [Rgb; 5] = [
    rgb(12, 9, 11),
    rgb(18, 13, 14),
    rgb(26, 18, 17),
    rgb(38, 26, 21),
    rgb(56, 38, 27),
];
const COLD: [Rgb; 4] = [
    rgb(24, 20, 24),
    rgb(44, 38, 42),
    rgb(68, 59, 60),
    rgb(98, 86, 82),
];
const LIT: [Rgb; 4] = [
    rgb(112, 62, 24),
    rgb(190, 116, 46),
    rgb(244, 182, 92),
    rgb(255, 232, 168),
];
const PATINA: Rgb = rgb(74, 116, 98);

//? A point: a tuning fork, standing.
#[rustfmt::skip]
pub const FORK: [&[u8; 9]; 18] = [
    b"SW.....SW",
    b"SW.....SW",
    b"SW.....SW",
    b"SW.....SW",
    b"SW.....SW",
    b"SW.....SW",
    b"SW.....SW",
    b"SW.....SW",
    b"SWW...SSW",
    b".SWWWSSW.",
    b"..SSSSW..",
    b"...SWW...",
    b"...SW....",
    b"...SW....",
    b"...SW....",
    b"...SW....",
    b"...SWW...",
    b"...SSW...",
];

//? A leaf of the book, in the sheet under the rings.
pub const LEAF: Vec2 = Vec2::new(270.0, 264.0);

pub struct PagesArt {
    face: usize,
    bell: usize,
    rings: usize,
    leaf: usize,
    drawings: usize,
    storeys: usize,
    hanging: usize,
    //* The same board without the bell's chain, for when no bell hangs there.
    bare: usize,
    turning: usize,
    step: Cell<u32>,
}

const STRIP: i32 = 40;

impl PagesArt {
    pub fn new(ctx: &mut Context<JourneyAction>) -> Self {
        let mut up = |c: Canvas, name: &str| ctx.create_texture_rgba(c.w, c.h, c.px, name);
        Self {
            face: up(face(), "pages"),
            bell: up(bell(), "pages bell"),
            rings: up(rings(), "pages rings"),
            leaf: up(leaf(), "pages leaf"),
            drawings: up(super::book::sheet(), "book drawings"),
            storeys: up(storeys(), "pages storeys"),
            hanging: up(hanging(true), "pause board"),
            bare: up(hanging(false), "results board"),
            turning: up(turning(0.0), "turning bell"),
            step: Cell::new(0),
        }
    }

    fn put(ctx: &mut Context<JourneyAction>, at: Vec2, from: Rect, flip: bool, texture: usize) {
        let size = Vec2::new(from.w, from.h);
        //? Under the Debug layer, where the words and the plain shapes are.
        ctx.draw_sprite_from_sheet_layer(
            RenderLayer::Overlay,
            at,
            size,
            [1.0; 4],
            from,
            flip,
            texture,
        );
    }

    pub fn draw_face(&self, ctx: &mut Context<JourneyAction>, camera: Vec2) {
        Self::put(
            ctx,
            camera,
            Rect::new(0.0, 0.0, VIEW.x, VIEW.y),
            false,
            self.face,
        );
    }

    pub fn draw_bell(&self, ctx: &mut Context<JourneyAction>, camera: Vec2, lit: [bool; 5]) {
        let all = Rect::new(0.0, 0.0, VIEW.x, VIEW.y);
        Self::put(ctx, camera, all, false, self.bell);
        for (i, ring) in Ring::ALL.into_iter().enumerate() {
            let row = (i * 2 + usize::from(lit[i])) as i32 * STRIP;
            let from = Rect::new(0.0, row as f32, VIEW.x, STRIP as f32);
            let at = camera + Vec2::new(0.0, ring.y() - STRIP as f32 / 2.0);
            Self::put(ctx, at, from, false, self.rings);
        }
    }

    //? Page `i`'s drawing, `at` its top left, every pixel of it two of the screen's.
    pub fn draw_drawing(&self, ctx: &mut Context<JourneyAction>, at: Vec2, i: usize) {
        let size = Vec2::new(super::book::W as f32, super::book::H as f32);
        let from = Rect::new(0.0, i as f32 * size.y, size.x, size.y);
        self.put_drawing(ctx, at, size * 2.0, from);
    }

    //? The little one, at the screen's own size.
    pub fn draw_glance(&self, ctx: &mut Context<JourneyAction>, at: Vec2, i: usize) {
        let (x, y) = super::book::glance(crate::book::ENTRIES[i].leaf);
        let (w, h) = super::book::SMALL;
        let size = Vec2::new(w as f32, h as f32);
        let top = i as f32 * super::book::H as f32 + y as f32;
        self.put_drawing(ctx, at, size, Rect::new(x as f32, top, size.x, size.y));
    }

    fn put_drawing(&self, ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, from: Rect) {
        //* With the words: the leaves are on the layer under them.
        ctx.draw_sprite_from_sheet_layer(
            RenderLayer::Debug,
            at.round(),
            size,
            [1.0; 4],
            from,
            false,
            self.drawings,
        );
    }

    //? A leaf, `right` of the binding or left of it.
    pub fn draw_leaf(&self, ctx: &mut Context<JourneyAction>, at: Vec2, right: bool) {
        let from = Rect::new(0.0, 0.0, LEAF.x, LEAF.y);
        Self::put(ctx, at, from, !right, self.leaf);
    }
}

impl PagesArt {
    //? A floor seen through its window; `None` for one she has not come to.
    pub fn draw_storey(&self, ctx: &mut Context<JourneyAction>, at: Vec2, floor: Option<usize>) {
        let row = floor.unwrap_or(FLOORS) as f32;
        let from = Rect::new(0.0, row * STOREY.y, STOREY.x, STOREY.y);
        Self::put(ctx, at, from, false, self.storeys);
    }

    //? The pause board with its chains, its own corner at `at`; with the short chain the
    //? bell turns on, or without it.
    pub fn draw_hanging(&self, ctx: &mut Context<JourneyAction>, at: Vec2, bell: bool) {
        let from = Rect::new(0.0, 0.0, PAUSE.x, CHAINS + PAUSE.y + THICK);
        let board = if bell { self.hanging } else { self.bare };
        Self::put(ctx, at - Vec2::new(0.0, CHAINS), from, false, board);
    }

    //? The pause board's bell, its top at `at`, `turns` times round since it began. It lies on
    //? the board's own layer: a painted piece goes over the plain shapes there.
    pub fn draw_turning(&self, ctx: &mut Context<JourneyAction>, at: Vec2, turns: f32, alpha: f32) {
        //* Painted again each time it has come round by a pixel.
        let step = (turns.rem_euclid(1.0) * STEPS) as u32;
        if self.step.replace(step) != step {
            let c = turning(step as f32 / STEPS);
            ctx.replace_texture_rgba(self.turning, c.w, c.h, c.px, "turning bell");
        }
        ctx.draw_sprite_from_sheet_layer(
            RenderLayer::Debug,
            (at - Vec2::new(TURNING.x / 2.0, 0.0)).round(),
            TURNING,
            [1.0, 1.0, 1.0, alpha],
            Rect::new(0.0, 0.0, TURNING.x, TURNING.y),
            false,
            self.turning,
        );
    }
}

//? The pause board's bell, and how many steps it takes to go round.
pub const TURNING: Vec2 = Vec2::new(132.0, 128.0);
const STEPS: f32 = 420.0;

//? One of the floors' own bells, only larger, so far round (0 to 1). The light stays where it
//? is; the inscription and the green go past under it.
fn turning(round: f32) -> Canvas {
    let mut c = Canvas::new(TURNING.x as u32, TURNING.y as u32);
    let size = (0, 0, TURNING.x as i32, TURNING.y as i32 - 1);
    paint_bell_with(&mut c, size, 0.86, |across, _, y| {
        let angle = across.clamp(-1.0, 1.0).asin() / std::f32::consts::TAU;
        let k = (angle - round).rem_euclid(1.0);
        let stroke = k * 72.0;
        let letter = stroke.fract() < 0.5 && rand01(stroke as i32, 0, 963) > 0.18;
        //* The wear meets itself where the turn begins again.
        let wear = |k: f32| value_noise(k * 40.0, y as f32 * 0.05, 77);
        let seam = ((k - 0.85) / 0.15).max(0.0);
        let green = wear(k) * (1.0 - seam) + wear(k - 1.0) * seam > 0.76;
        (letter, green)
    });
    c
}

//? A window on a floor, one above the other on the floors page.
pub const STOREY: Vec2 = Vec2::new(330.0, 39.0);
const FLOORS: usize = 6;

//? The six floors as small as they go, each in its own light, and a bare slab for the ones
//? she has not come to.
fn storeys() -> Canvas {
    let (w, h) = (STOREY.x as i32, STOREY.y as i32);
    let mut c = Canvas::new(w as u32, h as u32 * (FLOORS as u32 + 1));
    for floor in 0..=FLOORS {
        for y in 0..h {
            for x in 0..w {
                let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
                let col = if edge == 0 {
                    BELL_OUTLINE
                } else if floor == FLOORS {
                    let joint = (x + (y / 13) * 27) % 54 == 0 || y % 13 == 0;
                    let skin = fbm(x as f32 * 0.06, y as f32 * 0.1, 971, 3) - 0.5;
                    let l = 0.62 + skin * 0.5 - if joint { 0.40 } else { 0.0 };
                    ramp(&COLD, l * 0.5, x, y)
                } else if edge == 1 {
                    //* The frame, lit from above.
                    let l = if y == 1 { 0.75 } else { 0.42 };
                    ramp(&BRONZE, l, x, y)
                } else if edge == 2 {
                    BELL_OUTLINE
                } else {
                    storey(floor, x, y)
                };
                c.set(x, floor as i32 * h + y, col, 1.0);
            }
        }
    }
    c
}

//? An arched opening on the ground line `base`, its middle at `cx`.
fn arch(x: f32, y: f32, cx: f32, base: f32, half: f32, tall: f32) -> bool {
    let dx = (x - cx).abs();
    let top = base - tall + half - (half * half - dx * dx).max(0.0).sqrt();
    dx < half && y < base && y >= top
}

//? A bell hanging from `top`, so many pixels tall.
fn little_bell(x: f32, y: f32, cx: f32, top: f32, tall: f32) -> bool {
    let t = (y - top) / tall;
    (0.0..1.0).contains(&t) && (x - cx).abs() < half_at(t * TALL) / TALL * tall
        || (-0.12..0.0).contains(&t) && (x - cx).abs() < tall * 0.10
}

pub(super) fn storey(floor: usize, px: i32, py: i32) -> Rgb {
    let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
    let ground = 33.0;
    let brick = (px + (py / 4) * 5) % 10 == 0 || py % 4 == 0;
    let mortar = if brick { 0.14 } else { 0.0 };
    let skin = (fbm(x * 0.05, y * 0.09, 981 + floor as u32, 3) - 0.5) * 0.3;
    let gold = |l: f32| ramp(&BRONZE, l, px, py);
    let stone = |dark: Rgb, pale: Rgb, l: f32| {
        ramp(
            &[scale(dark, 0.5), dark, mix(dark, pale, 0.5), pale],
            l,
            px,
            py,
        )
    };
    match floor {
        //* Dusk in the windows, and its light across the wall.
        0 => {
            if y > ground {
                return stone(rgb(56, 56, 66), rgb(112, 108, 112), 0.6 + skin);
            }
            for cx in [50.0, 166.0, 282.0] {
                if [-7.0, 7.0]
                    .iter()
                    .any(|o| arch(x, y, cx + o, 27.0, 5.5, 21.0))
                {
                    let town = 22.0 + 3.0 * ((x * 0.45).floor() % 2.0);
                    if y > town {
                        return rgb(34, 22, 46);
                    }
                    let sky = [rgb(66, 42, 110), rgb(150, 72, 130), rgb(240, 140, 88)];
                    return ramp(&sky, (y - 6.0) / 16.0, px, py);
                }
                if little_bell(x, y, cx + 58.0, 8.0, 17.0) {
                    return gold(0.62 - 0.03 * (x - cx - 58.0));
                }
                let beam = x - cx - (y - 20.0) * 0.7;
                if y > 27.0 && beam.abs() < 16.0 {
                    return rgb(104, 76, 70);
                }
            }
            stone(rgb(30, 32, 42), rgb(62, 62, 74), 0.42 + skin - mortar)
        }
        //* Shelves of bells, by lamplight.
        1 => {
            if y > ground {
                return stone(rgb(74, 66, 42), rgb(130, 116, 78), 0.6 + skin);
            }
            let shelf = [16.0, 32.0].into_iter().find(|s| y <= *s && y > s - 14.0);
            if py == 16 || py == 32 {
                return rgb(92, 62, 34);
            }
            if px % 66 < 4 {
                return stone(
                    rgb(50, 36, 24),
                    rgb(110, 82, 50),
                    0.5 - 0.12 * (px % 66) as f32,
                );
            }
            if let Some(s) = shelf {
                let i = (px / 13) as f32;
                let tall = 6.0 + 5.0 * rand01(i as i32, s as i32, 983);
                let cx = i * 13.0 + 6.5;
                if rand01(i as i32, s as i32, 985) > 0.2 && little_bell(x, y, cx, s - tall, tall) {
                    return gold(0.70 - 0.06 * (x - cx));
                }
            }
            let lamp = (1.0 - ((x - 165.0).abs() / 170.0)).max(0.0);
            let wall = [
                rgb(26, 18, 14),
                rgb(58, 38, 20),
                rgb(112, 72, 30),
                rgb(176, 116, 44),
            ];
            ramp(&wall, 0.12 + 0.62 * lamp + skin - mortar * 0.6, px, py)
        }
        //* Nothing but chains, going down to a glow.
        2 => {
            for i in 0..14 {
                let cx = 12.0 + i as f32 * 23.5 + 8.0 * rand01(i, 1, 987);
                let end = 12.0 + 20.0 * rand01(i, 2, 987);
                if little_bell(x, y, cx, end, 7.0) && i % 3 != 1 {
                    return gold(0.60 - 0.07 * (x - cx));
                }
                if (x - cx).abs() < 1.0 && (y < end || i % 3 == 1) {
                    return if py % 3 == 0 {
                        rgb(54, 52, 62)
                    } else {
                        rgb(124, 120, 134)
                    };
                }
            }
            let sides = (x - 165.0).abs() > 128.0 + 7.0 * value_noise(y * 0.2, 4.0, 989);
            if sides {
                return stone(rgb(52, 50, 60), rgb(104, 100, 112), 0.5 + skin - mortar);
            }
            let heat = [
                rgb(13, 14, 20),
                rgb(28, 22, 24),
                rgb(96, 42, 20),
                rgb(228, 112, 34),
            ];
            ramp(&heat, ((y - 8.0) / 30.0).powi(2) + skin * 0.4, px, py)
        }
        //* Chimneys black against the fire.
        3 => {
            if y > ground {
                return stone(rgb(62, 40, 36), rgb(116, 74, 54), 0.5 + skin);
            }
            if px % 104 < 5 {
                return rgb(34, 24, 26);
            }
            if py == 6 || py == 9 || (3..10).contains(&py) && (px + py) % 6 == 0 {
                return rgb(44, 30, 30);
            }
            for (cx, top) in [
                (38.0, 12.0),
                (80.0, 17.0),
                (150.0, 11.0),
                (190.0, 18.0),
                (262.0, 13.0),
                (300.0, 19.0),
            ] {
                if arch(x, y, cx, 30.0, 2.5, 7.0) {
                    return rgb(255, 238, 190);
                }
                if y > top && (x - cx).abs() < 6.0 + (y - top) * 0.35 {
                    return rgb(104, 48, 28);
                }
            }
            let fire = [rgb(150, 66, 28), rgb(214, 110, 42), rgb(246, 162, 78)];
            ramp(&fire, 0.2 + y / 50.0 + skin * 1.4, px, py)
        }
        //* The ladle and what runs out of it, in a grey hall.
        4 => {
            let pour = (x - 112.0).abs() < 2.0 && y > 14.0;
            let pool = y > 31.0 && (x - 112.0).abs() < 34.0;
            if pour || pool {
                return if (x - 112.0).abs() < 1.0 {
                    rgb(255, 240, 178)
                } else {
                    rgb(250, 168, 60)
                };
            }
            if y > ground {
                return stone(rgb(60, 60, 62), rgb(118, 116, 114), 0.55 + skin);
            }
            let (lx, ly) = (x - 84.0, y - 5.0);
            if (0.0..17.0).contains(&ly) && lx.abs() < 25.0 - 0.35 * ly {
                return if ly < 2.0 {
                    rgb(255, 206, 112)
                } else {
                    gold(0.46 - 0.012 * lx)
                };
            }
            if [170.0, 226.0, 282.0]
                .iter()
                .any(|cx| arch(x, y, *cx, ground, 22.0, 24.0))
            {
                return stone(rgb(16, 16, 18), rgb(32, 31, 32), 0.5 + skin);
            }
            let near = (1.0 - Vec2::new(x - 112.0, (y - 28.0) * 2.0).length() / 70.0).max(0.0);
            let wall = stone(rgb(40, 40, 42), rgb(84, 82, 82), 0.5 + skin - mortar);
            mix(wall, rgb(214, 120, 46), near * 0.45)
        }
        //* The great bell, too big for its window.
        _ => {
            let (bx, d) = (x - 165.0, (y + 6.0) / 0.10);
            if d < TALL && bx.abs() < half_at(d) * 0.16 {
                let n = bx / (half_at(d) * 0.16);
                let stripe = 0.3 * (-((n + 0.45) / 0.12).powi(2)).exp();
                let band = if py == 14 || py == 28 { 0.2 } else { 0.0 };
                return gold(0.50 - 0.28 * n + stripe + band);
            }
            if y > ground {
                return stone(rgb(74, 40, 44), rgb(138, 82, 78), 0.5 + skin);
            }
            for (i, cx) in [28.0, 66.0, 104.0, 226.0, 264.0, 302.0]
                .into_iter()
                .enumerate()
            {
                if arch(x, y, cx, 27.0, 12.0, 21.0) {
                    if i % 3 != 1 {
                        return rgb(26, 14, 24);
                    }
                    if little_bell(x, y, cx, 12.0, 9.0) {
                        return rgb(30, 14, 18);
                    }
                    return ramp(&[rgb(206, 116, 42), rgb(250, 184, 84)], y / 27.0, px, py);
                }
            }
            stone(rgb(52, 24, 38), rgb(96, 48, 60), 0.45 + skin - mortar)
        }
    }
}

//? The pause board: the same slab, smaller, with the same rim round its field, and the
//? chains it comes down on.
pub const PAUSE: Vec2 = Vec2::new(420.0, 236.0);
pub const PAUSE_FIELD: Rect = Rect {
    x: FIELD.x,
    y: FIELD.y,
    w: PAUSE.x - 2.0 * FIELD.x,
    h: PAUSE.y - (VIEW.y - FIELD.h),
};
//? The middle of its bell, and where the rule between the bell and the words is.
pub const PAUSE_BELL: Vec2 = Vec2::new(110.0, 64.0);
//? As much chain as can be seen, with some over for when the board runs too far.
const CHAINS: f32 = 100.0;
const THICK: f32 = 4.0;

fn hanging(bell_chain: bool) -> Canvas {
    let top = CHAINS as i32;
    let (w, h) = (PAUSE.x as i32, PAUSE.y as i32);
    let mut c = Canvas::new(w as u32, (top + h) as u32 + THICK as u32);
    let front = slab(PAUSE, PAUSE_FIELD);
    for y in 0..h {
        for x in 0..w {
            if let Some((col, a)) = front.get(x, y) {
                c.set(x, top + y, col, a);
            }
        }
    }
    //* Its lower edge, seen from a little below.
    for y in 0..THICK as i32 {
        for x in 1..w - 1 {
            let last = y + 1 == THICK as i32;
            let l = if last { 0.02 } else { 0.26 - 0.06 * y as f32 };
            c.set(x, top + h + y, ramp(&BRONZE, l, x, y), 1.0);
        }
    }
    for cx in [46, w - 47] {
        chain(&mut c, cx, 0, top + 2);
        //* The eye it is shackled to.
        for dy in -4..5i32 {
            for dx in -6..=6i32 {
                let edge = dx.abs() == 6 || dy == -4;
                let l = if edge {
                    0.04
                } else {
                    0.66 - 0.03 * (dx + dy) as f32
                };
                c.set(cx + dx, top + dy, ramp(&BRONZE, l, dx + 6, dy + 4), 1.0);
            }
        }
    }
    if bell_chain {
        let bell = PAUSE_BELL;
        chain(
            &mut c,
            bell.x as i32,
            top + PAUSE_FIELD.y as i32,
            top + bell.y as i32 + 5,
        );
    }
    c
}

//? Iron links, face on and edge on by turns, from `y0` down to `y1`.
fn chain(c: &mut Canvas, cx: i32, y0: i32, y1: i32) {
    const LINK: i32 = 9;
    for y in y0..y1 {
        //* Counted from the foot, so that a whole link meets what hangs on it.
        let up = y1 - 1 - y;
        let (n, k) = (up / LINK, up % LINK);
        for dx in -4..=4i32 {
            let face = n % 2 == 0;
            let l = if face {
                let round = k == 0 || k == LINK - 1;
                let on = if round {
                    dx.abs() <= 2
                } else {
                    (2..=3).contains(&dx.abs())
                };
                let rim = !on
                    && if round {
                        dx.abs() == 3
                    } else {
                        dx.abs() == 4 || dx.abs() == 1
                    };
                match (on, rim) {
                    (true, _) => Some(0.78 - 0.09 * (dx + 3) as f32),
                    (_, true) => Some(0.0),
                    _ => None,
                }
            } else {
                match dx.abs() {
                    0 | 1 => Some(0.86 - 0.22 * (dx + 1) as f32),
                    2 => Some(0.0),
                    _ => None,
                }
            };
            if let Some(l) = l {
                c.set(cx + dx, y, ramp(&COLD, l, cx + dx, y), 1.0);
            }
        }
    }
}

fn face() -> Canvas {
    slab(VIEW, FIELD)
}

//? A slab cast in one piece, its field sunk, its edges rubbed bright.
fn slab(size: Vec2, field: Rect) -> Canvas {
    let (w, h) = (size.x as i32, size.y as i32);
    let mut c = Canvas::new(w as u32, h as u32);
    let (x0, y0) = (field.x as i32, field.y as i32);
    let (x1, y1) = (x0 + field.w as i32, y0 + field.h as i32);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            //* How far outside the field (above 0) or inside it.
            let out = (x0 - x).max(x - x1 + 1).max(y0 - y).max(y - y1 + 1);
            let skin = fbm(fx * 0.021, fy * 0.045, 903, 4) - 0.5;
            if out <= 0 {
                let mut l = 0.30 + skin * 0.36;
                //* The shadow of the top and left edges falls into it.
                let shade = (y - y0).min(x - x0 + 3).min(9) as f32;
                l -= 0.26 * (1.0 - shade / 9.0);
                c.set(x, y, ramp(&DARK, l, x, y), 1.0);
                continue;
            }
            let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
            let mut l = 0.36 + skin * 0.26 - 0.05 * fy / VIEW.y;
            let lower = y >= y1 || x >= x1;
            match edge {
                0 => l = 0.04,
                1 if x == 1 || y == 1 => l += 0.26,
                1 => l -= 0.18,
                _ => {}
            }
            match out {
                1 => l = if lower { 0.74 } else { 0.06 },
                2 => l += if lower { 0.12 } else { -0.10 },
                //* A fillet run round it.
                6 => l += 0.16,
                7 => l -= 0.14,
                _ => {}
            }
            //* Rubbed where hands have been: along the bottom edge, not all of it.
            if lower && out < 5 && value_noise(fx * 0.04, 3.0, 911) > 0.62 {
                l += 0.10;
            }
            //* Nicks.
            if rand01(x / 2, y, 917) > 0.9985 {
                l -= 0.24;
            }
            let mut col = ramp(&BRONZE, l, x, y);
            let wet = value_noise(fx * 0.03, fy * 0.06, 921);
            if wet > 0.72 {
                col = mix(col, PATINA, ((wet - 0.72) * 1.4).min(0.16));
            }
            c.set(x, y, col, 1.0);
        }
    }
    for (bx, by) in [(11, 20), (w - 12, 20), (11, h - 17), (w - 12, h - 17)] {
        bolt(&mut c, bx, by);
    }
    c
}

//? A square bolt head, as on the machines.
fn bolt(c: &mut Canvas, x: i32, y: i32) {
    for dy in -4..=4i32 {
        for dx in -4..=4i32 {
            let l = match dx.abs().max(dy.abs()) {
                4 => 0.03,
                3 if dx == -3 || dy == -3 => 0.88,
                3 => 0.22,
                _ => 0.56 - 0.03 * (dx + dy) as f32,
            };
            c.set(x + dx, y + dy, ramp(&BRONZE, l, x + dx, y + dy), 1.0);
        }
    }
}

//? The bell cut down the middle: its wall bright where the saw went, the far side of the
//? inside dark behind it, and the clapper hanging.
fn bell() -> Canvas {
    let mut c = Canvas::new(VIEW.x as u32, VIEW.y as u32);
    let body = |x: f32, d: f32| (0.0..TALL).contains(&d) && x.abs() < half_at(d) * SMALL;
    //* The crown is as thick as the wall, and the inside follows the outside.
    let hollow = |x: f32, d: f32| {
        d > 22.0 && d < TALL + 1.0 && x.abs() < half_at(d - 12.0) * SMALL - wall(d)
    };
    let canon = |x: f32, y: f32| {
        (-17.0..1.0).contains(&y) && (x.abs() < 5.0 || (12.0..18.0).contains(&x.abs()))
            || (-23.0..-16.0).contains(&y) && x.abs() < 20.0
    };
    for py in 0..VIEW.y as i32 {
        for px in 0..VIEW.x as i32 {
            let (x, y) = (px as f32 + 0.5 - BELL_X, py as f32 + 0.5 - CROWN_Y);
            let d = y / SMALL;
            let solid = |x: f32, y: f32| {
                let d = y / SMALL;
                body(x, d) && !hollow(x, d) || canon(x, y)
            };
            if solid(x, y) {
                let rim = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
                    .iter()
                    .any(|(dx, dy)| !solid(x + dx, y + dy));
                let l = if rim {
                    0.04
                } else if !solid(x - 2.0, y - 1.0) || !solid(x, y - 2.0) {
                    0.92
                } else {
                    //* The saw's lines across the cut.
                    let saw = if (px + py).rem_euclid(5) == 0 {
                        -0.10
                    } else {
                        0.0
                    };
                    0.62 + saw + (fbm(x * 0.06, y * 0.05, 931, 3) - 0.5) * 0.22 - 0.0006 * x
                };
                c.set(px, py, ramp(&BRONZE, l, px, py), 1.0);
            } else if body(x, d) || hollow(x, d) {
                let n = x / (half_at(d) * SMALL);
                let l = 0.34 + 0.30 * n.abs().powi(2) - 0.10 * n
                    + 0.16 * (d / TALL)
                    + (fbm(n.asin() * 5.0, y * 0.03, 937, 3) - 0.5) * 0.22;
                c.set(px, py, ramp(&DARK, l, px, py), 1.0);
            }
            //* The clapper, well back in the dark.
            let flight = (24.0..TALL * 0.83).contains(&d) && x.abs() < 1.5 + d * 0.003;
            let ball = Vec2::new(x, y - TALL * 0.87 * SMALL).length();
            let tail = (TALL * 0.90..TALL * 1.01).contains(&d) && x.abs() < 3.0;
            if flight || ball < 11.0 || tail {
                let l = 0.42 - 0.03 * x
                    + if ball < 11.0 {
                        0.06 - 0.02 * (y - 196.0)
                    } else {
                        0.0
                    };
                c.set(px, py, ramp(&COLD, l * 0.8, px, py), 1.0);
            }
        }
    }
    c
}

//? Every ring twice, one under the other: cold, then tuned.
fn rings() -> Canvas {
    let mut c = Canvas::new(VIEW.x as u32, (STRIP * 10) as u32);
    for (i, ring) in Ring::ALL.into_iter().enumerate() {
        for lit in [false, true] {
            let top = (i as i32 * 2 + i32::from(lit)) * STRIP;
            let ramp_of: &[Rgb] = if lit { &LIT } else { &COLD };
            let half = ring.half();
            for px in (BELL_X - half) as i32..=(BELL_X + half) as i32 {
                let n = (px as f32 + 0.5 - BELL_X) / half;
                if n.abs() >= 1.0 {
                    continue;
                }
                let bow = ring.dip() * (1.0 - n * n).sqrt();
                let mid = top as f32 + STRIP as f32 / 2.0;
                //* The far side first: thinner, darker.
                for (y0, thick, l) in [
                    ((mid - bow).round(), 2.0, 0.20),
                    ((mid + bow - BAND / 2.0).round(), BAND, 0.58),
                ] {
                    for k in 0..thick as i32 {
                        let py = y0 as i32 + k;
                        let near = thick > 2.0;
                        let shape = if !near {
                            0.0
                        } else if k == 0 {
                            0.34
                        } else if k + 1 == thick as i32 {
                            -0.50
                        } else {
                            0.0
                        };
                        let l = l + shape - 0.22 * n;
                        c.set(px, py, ramp(ramp_of, l, px, py), 1.0);
                    }
                    if thick > 2.0 {
                        c.set(px, y0 as i32 - 1, BELL_OUTLINE, 1.0);
                        c.set(px, (y0 + thick) as i32, BELL_OUTLINE, 1.0);
                    }
                }
            }
        }
    }
    c
}

//? A leaf of the book, the binding on its left: thin sheet, beaten flat, its edge worn and
//? the corners knocked.
fn leaf() -> Canvas {
    let (w, h) = (LEAF.x as i32, LEAF.y as i32);
    let mut c = Canvas::new(w as u32, h as u32);
    let knocked = |x: i32, y: i32| {
        let along = (value_noise(y as f32 * 0.09, 1.0, 951) * 2.6) as i32;
        let (top, bottom) = (
            (value_noise(x as f32 * 0.07, 2.0, 953) * 2.2) as i32,
            (value_noise(x as f32 * 0.07, 3.0, 957) * 2.2) as i32,
        );
        let (r, b) = (w - 1 - along - x, h - 1 - bottom - y);
        r < 0 || y < top || b < 0 || r + y - top < 4 || r + b < 5
    };
    for y in 0..h {
        for x in 0..w {
            if knocked(x, y) {
                continue;
            }
            let (fx, fy) = (x as f32, y as f32);
            let mut l = 0.43 + (fbm(fx * 0.035, fy * 0.035, 941, 4) - 0.5) * 0.24;
            //* It dips into the binding.
            l -= 0.30 * (1.0 - fx / 18.0).max(0.0);
            //* Hammer marks, faint.
            let (cx, cy) = (x.div_euclid(11), y.div_euclid(9));
            let off = Vec2::new(
                fx - cx as f32 * 11.0 - 2.0 - 7.0 * rand01(cx, cy, 943),
                fy - cy as f32 * 9.0 - 2.0 - 5.0 * rand01(cx, cy, 947),
            );
            l += 0.05 * (1.0 - off.length() / 4.0).max(0.0);
            if knocked(x + 1, y) || knocked(x, y + 1) {
                l = 0.10;
            } else if knocked(x, y - 1) {
                l = 0.84;
            } else if knocked(x + 2, y) {
                l += 0.20;
            }
            c.set(x, y, ramp(&BRONZE, l, x, y), 1.0);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rings_go_down_in_order_and_stay_inside_the_bell() {
        for pair in Ring::ALL.windows(2) {
            assert!(pair[1].y() - pair[0].y() > 30.0);
        }
        for ring in Ring::ALL {
            assert!(ring.at(1.0).x < ring.outside());
            assert!(ring.at(0.0).y + 12.0 < FIELD.y + FIELD.h, "{ring:?}");
            assert!((ring.dip() + BAND) * 2.0 < STRIP as f32, "{ring:?}");
        }
    }
}
