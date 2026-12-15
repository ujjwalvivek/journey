/**--------------------------------------------------------------------------------
 *!  The world drawn in code (step 3, ADR D-006).
 *?  A floor is painted once when it loads into layers of pixels, uploaded as
 *?  textures in 512 px chunks, and drawn each frame with parallax:
 *?    far    the dusk sky and the city above, seen only through windows
 *?    back   the tower's inner wall: blocks, pillars, arched windows, great bells
 *?    light  dusk light through the windows and the foundry glow from below (additive)
 *?    play   the surfaces you stand on, painted from the LDtk material grid
 *?  Props (bells at grapple anchors, checkpoint bells, the exit) and particles
 *?  are drawn per frame on top. Palette and rules: docs/steps/03-world.md.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, add, fbm, hash, mix, rand01, rgb, scale, value_noise};
use crate::input::JourneyAction;
use crate::ldtk::{LdtkLevel, Material};
use engine::{Context, Rect, RenderLayer, Vec2};

const TILE: i32 = 16;
const CHUNK: u32 = 512;

//? Floor 1 palette: a stone bell tower at dusk with the foundry glowing far below.
const STONE: Rgb = rgb(80, 72, 66);
const MORTAR: Rgb = rgb(38, 33, 31);
const SKY_RIM: Rgb = rgb(172, 180, 196);
const WARM_GLOW: Rgb = rgb(255, 118, 52);
const BRICK: Rgb = rgb(100, 54, 42);
const BRICK_MORTAR: Rgb = rgb(46, 30, 26);
const BRONZE_HI: Rgb = rgb(204, 148, 80);
const BRONZE_LO: Rgb = rgb(100, 64, 34);
const BRONZE_EDGE: Rgb = rgb(244, 202, 128);
const PATINA: Rgb = rgb(74, 116, 98);
const TIMBER: Rgb = rgb(114, 80, 48);
const TIMBER_DARK: Rgb = rgb(62, 42, 26);
const TIMBER_HI: Rgb = rgb(174, 130, 80);
const IRON: Rgb = rgb(52, 50, 56);
const MOLTEN: Rgb = rgb(255, 150, 44);
const BACK_FOG: Rgb = rgb(34, 38, 54);
const WARM_HAZE: Rgb = rgb(96, 48, 30);
const SHAFT_LIGHT: Rgb = rgb(255, 178, 122);
//? The tuner's colour (CAST.md); used for the grapple highlight.
pub const TUNER_BLUE: [f32; 3] = [0.62, 0.80, 1.0];

const FAR_PARALLAX: f32 = 0.3;
const BACK_PARALLAX: f32 = 0.82;

struct Chunk {
    texture: usize,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

struct Layer {
    parallax: f32,
    additive: bool,
    chunks: Vec<Chunk>,
}

//? Small sprites shared by all props, in one texture.
struct Atlas {
    texture: usize,
}
const BELL: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 26.0,
    h: 31.0,
};
const YOKE: Rect = Rect {
    x: 28.0,
    y: 0.0,
    w: 16.0,
    h: 5.0,
};
const CHAIN: Rect = Rect {
    x: 46.0,
    y: 0.0,
    w: 5.0,
    h: 10.0,
};
const GLOW: Rect = Rect {
    x: 52.0,
    y: 0.0,
    w: 32.0,
    h: 32.0,
};
const SHRINE: Rect = Rect {
    x: 86.0,
    y: 0.0,
    w: 34.0,
    h: 44.0,
};
const ATLAS_W: u32 = 128;
const ATLAS_H: u32 = 48;

pub struct WorldArt {
    layers: Vec<Layer>,
    atlas: Atlas,
    level_w: f32,
    level_h: f32,
    //* Chain tops for each grapple anchor, in level pixels (y of the ceiling above it).
    chain_tops: Vec<(Vec2, f32)>,
    //* Checkpoint shrines: centre x and the floor's y, in level pixels.
    shrines: Vec<Vec2>,
}

//? What the frame needs from the game to draw props.
pub struct DrawState<'a> {
    pub camera: Vec2,
    pub screen: Vec2,
    //* World y of the level's top row.
    pub top: f32,
    pub anchors: &'a [Vec2],
    pub grapple_target: Option<Vec2>,
    //? Shrines rung this run (indices in level order): lit; the others dim.
    pub rung: &'a [usize],
    pub exit: Vec2,
    //* Seconds since the floor started, for particles and sway.
    pub time: f32,
}

impl WorldArt {
    //? Paint every layer of `level` and queue the textures. `anchors` are the grapple
    //? anchors in level pixels (y down from the level's top).
    pub fn build(
        level: &LdtkLevel,
        anchors_level_px: &[Vec2],
        screen: Vec2,
        ctx: &mut Context<JourneyAction>,
    ) -> Self {
        let seed = hash(level.cols as i32, level.rows as i32, 7);
        let level_w = (level.cols as i32 * TILE) as f32;
        let level_h = (level.rows as i32 * TILE) as f32;
        let layer_size = |f: f32| {
            (
                (f * level_w + (1.0 - f) * screen.x).ceil() as u32,
                (f * level_h + (1.0 - f) * screen.y).ceil() as u32,
            )
        };

        let (fw, fh) = layer_size(FAR_PARALLAX);
        let far = paint_far(fw, fh, seed);
        let (bw, bh) = layer_size(BACK_PARALLAX);
        let windows = window_rects(bw, bh);
        let (back, light) = paint_back(bw, bh, &windows, seed);
        let play = paint_play(level, seed);

        let layers = vec![
            upload(far, FAR_PARALLAX, false, "world far", ctx),
            upload(back, BACK_PARALLAX, false, "world back", ctx),
            upload(play, 1.0, false, "world play", ctx),
            upload(light, BACK_PARALLAX, true, "world light", ctx),
        ];
        let atlas = Atlas {
            texture: {
                let canvas = paint_atlas();
                ctx.create_texture_rgba(canvas.w, canvas.h, canvas.px, "world props")
            },
        };

        let chain_tops = anchors_level_px
            .iter()
            .map(|&a| (a, chain_top(level, a)))
            .collect();

        let shrines = level
            .entities
            .iter()
            .filter(|e| e.identifier == "Bell")
            .map(|e| Vec2::new(e.px[0], floor_below(level, Vec2::new(e.px[0], e.px[1]))))
            .collect();

        Self {
            layers,
            atlas,
            level_w,
            level_h,
            chain_tops,
            shrines,
        }
    }

    pub fn level_size(&self) -> Vec2 {
        Vec2::new(self.level_w, self.level_h)
    }

    pub fn draw(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        let rel = Vec2::new(s.camera.x, s.camera.y - s.top);
        for layer in &self.layers {
            //? A layer with parallax f is drawn at camera * (1 - f), so it scrolls f times as fast.
            let origin = Vec2::new(
                rel.x * (1.0 - layer.parallax),
                s.top + rel.y * (1.0 - layer.parallax),
            );
            for chunk in &layer.chunks {
                let pos = origin + Vec2::new(chunk.x as f32, chunk.y as f32);
                if pos.x > s.camera.x + s.screen.x
                    || pos.y > s.camera.y + s.screen.y
                    || pos.x + (chunk.w as f32) < s.camera.x
                    || pos.y + (chunk.h as f32) < s.camera.y
                {
                    continue;
                }
                let size = Vec2::new(chunk.w as f32, chunk.h as f32);
                let src = Rect::new(0.0, 0.0, chunk.w as f32, chunk.h as f32);
                if layer.additive {
                    ctx.draw_sprite_from_sheet_additive_layer(
                        RenderLayer::Background,
                        pos,
                        size,
                        [1.0, 1.0, 1.0, 1.0],
                        src,
                        false,
                        chunk.texture,
                    );
                } else {
                    ctx.draw_sprite_from_sheet_layer(
                        RenderLayer::Background,
                        pos,
                        size,
                        [1.0, 1.0, 1.0, 1.0],
                        src,
                        false,
                        chunk.texture,
                    );
                }
            }
        }
        self.draw_props(ctx, s);
        self.draw_particles(ctx, s);
    }

    fn sprite(&self, ctx: &mut Context<JourneyAction>, pos: Vec2, rect: Rect, color: [f32; 4]) {
        ctx.draw_sprite_from_sheet_layer(
            RenderLayer::Background,
            pos,
            Vec2::new(rect.w, rect.h),
            color,
            rect,
            false,
            self.atlas.texture,
        );
    }

    fn glow(&self, ctx: &mut Context<JourneyAction>, center: Vec2, radius: f32, color: [f32; 4]) {
        ctx.draw_sprite_from_sheet_additive_layer(
            RenderLayer::Effects,
            center - Vec2::splat(radius),
            Vec2::splat(radius * 2.0),
            color,
            GLOW,
            false,
            self.atlas.texture,
        );
    }

    fn draw_props(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        //? Hanging bells at grapple anchors: bell, wooden yoke, chain up to the ceiling.
        for (i, &anchor) in s.anchors.iter().enumerate() {
            let bell_top = (anchor.y - BELL.h * 0.5).round();
            let yoke_top = bell_top - YOKE.h + 2.0;
            let chain_top = self
                .chain_tops
                .get(i)
                .map(|(_, top)| s.top + top)
                .unwrap_or(yoke_top - 64.0);
            let chain_x = (anchor.x - CHAIN.w * 0.5).round();
            let mut y = yoke_top - CHAIN.h;
            while y > chain_top - CHAIN.h {
                self.sprite(ctx, Vec2::new(chain_x, y.round()), CHAIN, [1.0; 4]);
                y -= CHAIN.h;
            }
            self.sprite(
                ctx,
                Vec2::new((anchor.x - YOKE.w * 0.5).round(), yoke_top),
                YOKE,
                [1.0; 4],
            );
            self.sprite(
                ctx,
                Vec2::new((anchor.x - BELL.w * 0.5).round(), bell_top),
                BELL,
                [1.0; 4],
            );
            if s.grapple_target
                .is_some_and(|t| (t - anchor).length() < 1.0)
            {
                let pulse = 0.5 + 0.2 * (s.time * 6.0).sin();
                self.glow(
                    ctx,
                    anchor,
                    22.0,
                    [TUNER_BLUE[0], TUNER_BLUE[1], TUNER_BLUE[2], pulse],
                );
            }
        }

        //? Checkpoint shrines: a bell frame on a plinth, a warm halo, motes rising slowly.
        for (n, shrine) in self.shrines.iter().enumerate() {
            let floor = s.top + shrine.y;
            let pos = Vec2::new((shrine.x - SHRINE.w * 0.5).round(), floor - SHRINE.h);
            let lit = s.rung.contains(&n);
            let breathe = 0.85 + 0.15 * (s.time * 1.2 + n as f32).sin();
            self.glow(
                ctx,
                Vec2::new(shrine.x, floor - 8.0),
                if lit { 34.0 } else { 22.0 },
                [1.0, 0.62, 0.30, if lit { 0.32 } else { 0.08 } * breathe],
            );
            self.sprite(ctx, pos, SHRINE, [1.0; 4]);
            let motes = if lit { 7 } else { 2 };
            for m in 0..motes {
                let period = 3.0 + rand01(m, n as i32, 21) * 2.0;
                let phase = ((s.time + rand01(m, 1, 21) * period) / period).fract();
                let x = shrine.x - 11.0
                    + rand01(m, 2, 21) * 22.0
                    + (s.time * 1.3 + m as f32).sin() * 1.5;
                let y = floor - 4.0 - phase * 40.0;
                let a = (1.0 - phase) * phase * 3.0;
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    Vec2::new(x.round(), y.round()),
                    Vec2::ONE,
                    [1.0, 0.86, 0.58, a.min(0.8)],
                );
            }
        }

        //? The way down: warm light rising from the shaft below.
        let flicker = 0.85 + 0.15 * (s.time * 2.3).sin() * (s.time * 1.3).cos();
        self.glow(ctx, s.exit, 46.0, [1.0, 0.45, 0.15, 0.5 * flicker]);
    }

    fn draw_particles(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        //? Particles live in a screen-sized tile that scrolls at half the camera's speed.
        let (w, h) = (s.screen.x, s.screen.y);
        let drift = s.camera * 0.5;
        let depth = ((s.camera.y - s.top) / self.level_h.max(1.0)).clamp(0.0, 1.0);
        //? Dust: slow, pale, everywhere.
        for i in 0..28 {
            let fx = rand01(i, 1, 11) * w;
            let fy = rand01(i, 2, 11) * h;
            let speed = 3.0 + rand01(i, 3, 11) * 5.0;
            let x = (fx + (s.time * 0.31 + i as f32).sin() * 6.0 - drift.x).rem_euclid(w);
            let y = (fy + s.time * speed - drift.y).rem_euclid(h);
            let a = 0.05 + 0.08 * rand01(i, 4, 11);
            ctx.draw_rect_additive_layer(
                RenderLayer::Effects,
                Vec2::new(s.camera.x + x.round(), s.camera.y + y.round()),
                Vec2::ONE,
                [1.0, 0.85, 0.7, a],
            );
        }
        //? Embers: rising from the foundry, more of them the deeper you are.
        let embers = 12 + (depth * 40.0) as i32;
        for i in 0..embers {
            let fx = rand01(i, 5, 13) * w;
            let fy = rand01(i, 6, 13) * h;
            let speed = 14.0 + rand01(i, 7, 13) * 22.0;
            let wobble = (s.time * (1.0 + rand01(i, 8, 13)) + i as f32).sin() * 4.0;
            let x = (fx + wobble - drift.x).rem_euclid(w);
            let y = (fy - s.time * speed - drift.y).rem_euclid(h);
            let flick = 0.5 + 0.5 * (s.time * 7.0 + i as f32 * 2.1).sin();
            ctx.draw_rect_additive_layer(
                RenderLayer::Effects,
                Vec2::new(s.camera.x + x.round(), s.camera.y + y.round()),
                Vec2::ONE,
                [1.0, 0.5, 0.18, 0.35 + 0.45 * flick],
            );
        }
    }
}

//? Split a canvas into chunk textures.
fn upload(
    canvas: Canvas,
    parallax: f32,
    additive: bool,
    label: &str,
    ctx: &mut Context<JourneyAction>,
) -> Layer {
    let mut chunks = Vec::new();
    for cy in (0..canvas.h).step_by(CHUNK as usize) {
        for cx in (0..canvas.w).step_by(CHUNK as usize) {
            let w = CHUNK.min(canvas.w - cx);
            let h = CHUNK.min(canvas.h - cy);
            let mut px = Vec::with_capacity((w * h * 4) as usize);
            for row in cy..cy + h {
                let start = ((row * canvas.w + cx) * 4) as usize;
                px.extend_from_slice(&canvas.px[start..start + (w * 4) as usize]);
            }
            //? Skip chunks with nothing in them.
            if px.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
                continue;
            }
            let texture = ctx.create_texture_rgba(w, h, px, label);
            chunks.push(Chunk {
                texture,
                x: cx,
                y: cy,
                w,
                h,
            });
        }
    }
    Layer {
        parallax,
        additive,
        chunks,
    }
}

// ---------------------------------------------------------------------------
// Far: dusk sky and the city above
// ---------------------------------------------------------------------------

const HORIZON: i32 = 150;

//? Ordered dithering: pixel art's way to step between two colours.
const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

fn bayer(x: i32, y: i32) -> f32 {
    (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0
}

//? Pick a colour from a ramp, dithering between neighbouring steps.
fn ramp(colors: &[Rgb], t: f32, x: i32, y: i32) -> Rgb {
    let f = t.clamp(0.0, 1.0) * (colors.len() - 1) as f32;
    let i = f.floor() as usize;
    if i + 1 >= colors.len() {
        return colors[colors.len() - 1];
    }
    if f - i as f32 > bayer(x, y) {
        colors[i + 1]
    } else {
        colors[i]
    }
}

const SKY: [Rgb; 7] = [
    rgb(16, 16, 38),
    rgb(30, 26, 58),
    rgb(56, 38, 80),
    rgb(98, 54, 90),
    rgb(156, 78, 84),
    rgb(214, 120, 78),
    rgb(242, 170, 100),
];
const CITY_BODY: Rgb = rgb(26, 20, 34);
const CITY_FAR: Rgb = rgb(70, 44, 74);
const WINDOW_LIT: Rgb = rgb(255, 196, 112);
const WINDOW_DIM: Rgb = rgb(140, 84, 58);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    House,
    Block,
    Tower,
}

struct Building {
    x: i32,
    w: i32,
    h: i32,
    kind: Kind,
}

//? Height of a building's silhouette at column `x` (pixels above the horizon), if it covers x.
fn silhouette(b: &Building, x: i32) -> Option<i32> {
    if x < b.x || x >= b.x + b.w {
        return None;
    }
    let half = b.w as f32 / 2.0;
    let off = ((x - b.x) as f32 + 0.5 - half).abs() / half; // 0 centre .. 1 edge
    Some(match b.kind {
        Kind::Block => b.h,
        Kind::House => b.h + ((1.0 - off) * b.w as f32 / 3.0) as i32,
        Kind::Tower => b.h + ((1.0 - off) * b.w as f32 * 1.4) as i32,
    })
}

fn skyline(w: u32, seed: u32, near: bool) -> Vec<Building> {
    let mut out = Vec::new();
    let mut x = -4;
    let mut n = 0;
    while x < w as i32 {
        let r = |k: i32| rand01(n, k, seed);
        let kind = if near && r(0) < 0.2 {
            Kind::Tower
        } else if r(1) < 0.5 {
            Kind::House
        } else {
            Kind::Block
        };
        let (bw, bh) = match (kind, near) {
            (Kind::Tower, _) => (8 + (r(2) * 5.0) as i32, 34 + (r(3) * 26.0) as i32),
            (_, true) => (12 + (r(2) * 16.0) as i32, 8 + (r(3) * 22.0) as i32),
            (_, false) => (8 + (r(2) * 14.0) as i32, 4 + (r(3) * 12.0) as i32),
        };
        out.push(Building {
            x,
            w: bw,
            h: bh,
            kind,
        });
        x += bw + if near { (r(4) * 4.0) as i32 } else { 0 };
        n += 1;
    }
    out
}

fn paint_far(w: u32, h: u32, seed: u32) -> Canvas {
    let mut c = Canvas::new(w, h);
    let s = seed.wrapping_add(1);
    let far = skyline(w, s.wrapping_add(1), false);
    let near = skyline(w, s.wrapping_add(2), true);

    let cloud = |x: i32, y: i32| -> bool {
        if !(24..124).contains(&y) {
            return false;
        }
        let band = 1.0 - ((y as f32 - 74.0) / 50.0).abs();
        fbm(x as f32 * 0.016, y as f32 * 0.075, s.wrapping_add(4), 3) * band
            > 0.40 + bayer(x, y) * 0.05
    };

    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let t = (y as f32 / HORIZON as f32).clamp(0.0, 1.0).powf(1.25);
            let mut col = ramp(&SKY, t, x, y);
            if cloud(x, y) {
                //? Dusk clouds: dark bodies, undersides lit by the sun below the horizon.
                col = ramp(&SKY, t * 0.75, x, y);
                if !cloud(x, y + 1) {
                    col = SKY[5];
                } else if !cloud(x, y + 2) {
                    col = SKY[4];
                }
            }
            //? The far row: hazy roofs on the horizon.
            if let Some(top) = far.iter().find_map(|b| silhouette(b, x))
                && y >= HORIZON - top
            {
                col = if y == HORIZON - top {
                    mix(CITY_FAR, SKY[5], 0.35)
                } else {
                    CITY_FAR
                };
            }
            //? The near row: dark houses and bell towers with lit windows.
            if let Some(b) = near.iter().find(|b| silhouette(b, x).is_some()) {
                let top = HORIZON - silhouette(b, x).unwrap_or(0);
                if y >= top {
                    let lx = x - b.x;
                    let left = (lx as f32) < b.w as f32 / 2.0;
                    col = CITY_BODY;
                    if y == top {
                        //? Rim light on the roof edge facing the glow.
                        col = mix(CITY_BODY, if left { SKY[5] } else { SKY[3] }, 0.55);
                    } else if lx == 0 {
                        col = mix(CITY_BODY, SKY[4], 0.25);
                    }
                    let body_top = HORIZON - b.h;
                    if b.kind == Kind::Tower {
                        //? The belfry: a dark arched slot with a glint of bell.
                        let mid = b.x + b.w / 2;
                        if (y - body_top) >= 3 && (y - body_top) <= 8 && (x == mid || x == mid - 1)
                        {
                            col = if y - body_top == 7 {
                                rgb(200, 150, 70)
                            } else {
                                rgb(10, 8, 14)
                            };
                        }
                    } else if y > body_top + 2
                        && lx % 3 == 1
                        && lx < b.w - 1
                        && (y - body_top) % 4 != 0
                    {
                        let roll = rand01(x / 3, (y - body_top) / 4, s.wrapping_add(7));
                        if roll < 0.18 {
                            col = WINDOW_LIT;
                        } else if roll < 0.28 {
                            col = WINDOW_DIM;
                        }
                    }
                }
            }
            c.set(x, y, col, 1.0);
        }
    }
    //? Early stars, high up.
    for i in 0..50 {
        let x = (rand01(i, 0, s.wrapping_add(3)) * w as f32) as i32;
        let y = (rand01(i, 1, s.wrapping_add(3)) * 64.0) as i32;
        if !cloud(x, y) {
            c.set(x, y, rgb(226, 220, 255), 1.0);
            if rand01(i, 2, s) < 0.2 {
                c.set(x + 1, y, rgb(140, 130, 190), 1.0);
            }
        }
    }
    c
}

// ---------------------------------------------------------------------------
// Back: the tower's inner wall, windows, great bells; its light
// ---------------------------------------------------------------------------

const BAY: i32 = 200;
const PILLAR: i32 = 26;

//? A bell-tower opening: two arched lights with a column between them.
#[derive(Clone, Copy)]
struct Window {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    //* Walled up: the same arches as a dark recess, down where the tower has no view.
    blind: bool,
}

const LIGHT_W: i32 = 30;
const MULLION: i32 = 10;
const FRAME: i32 = 5;

enum WindowPixel {
    Open,
    Stone(Rgb),
}

impl Window {
    fn lights(&self) -> [i32; 2] {
        [self.x, self.x + LIGHT_W + MULLION]
    }

    fn arch_center_y(&self) -> f32 {
        self.y as f32 + LIGHT_W as f32 / 2.0
    }

    fn in_light(&self, lx: i32, x: i32, y: i32) -> bool {
        if x < lx || x >= lx + LIGHT_W || y < self.y || y >= self.y + self.h {
            return false;
        }
        let r = LIGHT_W as f32 / 2.0;
        let cy = self.arch_center_y();
        if (y as f32) < cy {
            let dx = x as f32 + 0.5 - (lx as f32 + r);
            let dy = y as f32 + 0.5 - cy;
            dx * dx + dy * dy <= r * r
        } else {
            true
        }
    }

    //? What the wall looks like at (x, y) because of this window, if anything.
    fn pixel(&self, x: i32, y: i32) -> Option<WindowPixel> {
        let r = LIGHT_W as f32 / 2.0;
        let cy = self.arch_center_y();
        let bottom = self.y + self.h;
        for lx in self.lights() {
            let cx = lx as f32 + r;
            if self.in_light(lx, x, y) {
                //? The wall's thickness shows on the right and under the arch: the reveal.
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let reveal = x >= lx + LIGHT_W - 3 || ((y as f32) < cy && d > r - 3.0);
                return Some(if reveal {
                    WindowPixel::Stone(scale(
                        STONE,
                        if x >= lx + LIGHT_W - 1 { 0.18 } else { 0.26 },
                    ))
                } else {
                    WindowPixel::Open
                });
            }
            //? Arch stones (voussoirs) radiating around the top, with a keystone.
            if (y as f32) < cy {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let ring = d - r;
                let angle = (cy - y as f32 - 0.5).atan2(x as f32 + 0.5 - cx); // 0 right .. pi left
                let seg = angle / std::f32::consts::PI * 7.0;
                let keystone = (seg - 3.5).abs() < 0.5;
                let depth = if keystone {
                    FRAME as f32 + 2.0
                } else {
                    FRAME as f32
                };
                if ring >= 0.0 && ring < depth {
                    if seg.fract() < 0.1 || ring < 1.0 {
                        return Some(WindowPixel::Stone(scale(MORTAR, 0.55)));
                    }
                    let lit = 0.50 + 0.22 * (angle / std::f32::consts::PI);
                    let k = if keystone { lit + 0.12 } else { lit };
                    let k = if ring >= depth - 1.0 { k * 0.7 } else { k };
                    return Some(WindowPixel::Stone(scale(STONE, k)));
                }
            }
            //? Jambs: dressed stones down both sides, alternating long and short.
            let left_jamb = x >= lx - FRAME && x < lx;
            let right_jamb = x >= lx + LIGHT_W && x < lx + LIGHT_W + FRAME;
            if (left_jamb || right_jamb) && y as f32 >= cy && y < bottom {
                let course = (y - cy as i32).div_euclid(7);
                if (y - cy as i32).rem_euclid(7) == 0 {
                    return Some(WindowPixel::Stone(scale(MORTAR, 0.55)));
                }
                let k = if left_jamb { 0.66 } else { 0.44 };
                let k = k + if course % 2 == 0 { 0.04 } else { -0.03 };
                return Some(WindowPixel::Stone(scale(STONE, k)));
            }
        }
        //? The column between the lights: capital, shaft and base.
        let col_x = self.x + LIGHT_W;
        if x >= col_x && x < col_x + MULLION && (y as f32) >= cy - 2.0 && y < bottom {
            let lx = x - col_x;
            let yy = y as f32 - cy;
            if yy < 2.0 || y >= bottom - 3 {
                return Some(WindowPixel::Stone(scale(
                    STONE,
                    if yy < 0.0 { 0.75 } else { 0.6 },
                )));
            }
            if (2..MULLION - 2).contains(&lx) {
                let k = 0.40 + 0.06 * (MULLION - 2 - lx) as f32;
                return Some(WindowPixel::Stone(scale(STONE, k)));
            }
        }
        //? The sill: a projecting ledge under the whole opening.
        if y >= bottom
            && y < bottom + 5
            && x >= self.x - FRAME - 3
            && x < self.x + self.w + FRAME + 3
        {
            return Some(WindowPixel::Stone(match y - bottom {
                0 => mix(scale(STONE, 0.75), SKY_RIM, 0.35),
                4 => scale(STONE, 0.14),
                _ => scale(STONE, 0.48),
            }));
        }
        None
    }
}

fn window_rects(w: u32, h: u32) -> Vec<Window> {
    let mut out = Vec::new();
    let mut bay = 0;
    let width = LIGHT_W * 2 + MULLION;
    while bay * BAY + PILLAR < w as i32 {
        let bay_x = bay * BAY + PILLAR;
        let inner = BAY - PILLAR;
        out.push(Window {
            x: bay_x + inner / 2 - width / 2,
            y: 46,
            w: width,
            h: 124,
            blind: false,
        });
        bay += 1;
    }
    //? Lower down, blind arches in the same bays, clear of the great bells' beams.
    let open = out.len();
    let mut rows = vec![400];
    rows.extend((1000..h as i32 - 150).step_by(380));
    for y in rows {
        for i in 0..open {
            out.push(Window {
                y,
                blind: true,
                ..out[i]
            });
        }
    }
    out
}

fn paint_back(w: u32, h: u32, windows: &[Window], seed: u32) -> (Canvas, Canvas) {
    let mut c = Canvas::new(w, h);
    let s = seed.wrapping_add(2);
    for y in 0..h as i32 {
        let depth = y as f32 / h as f32;
        for x in 0..w as i32 {
            let window = windows
                .iter()
                .find_map(|win| win.pixel(x, y).map(|p| (p, win.blind)));
            let window = match window {
                Some((WindowPixel::Open, false)) => continue, //* open to the sky
                //? A blind arch: a recess, darkest under the arch, a little warm light at its foot.
                Some((WindowPixel::Open, true)) => {
                    let win = windows
                        .iter()
                        .find(|w| w.blind && w.pixel(x, y).is_some())
                        .unwrap();
                    let t = ((y - win.y) as f32 / win.h as f32).clamp(0.0, 1.0);
                    let recess = mix(scale(STONE, 0.07), scale(WARM_HAZE, 0.5), t * t * 0.6);
                    Some(WindowPixel::Stone(recess))
                }
                Some((p, _)) => Some(p),
                None => None,
            };
            //? Big blocks, staggered.
            let row = y.div_euclid(16);
            let off = if row % 2 == 0 { 0 } else { 16 };
            let in_x = (x + off).rem_euclid(32);
            let in_y = y.rem_euclid(16);
            let block = (x + off).div_euclid(32);
            let mut col = if in_x == 0 || in_y == 0 {
                scale(MORTAR, 0.7)
            } else {
                let k = 0.80 + 0.20 * rand01(block, row, s);
                let grain = fbm(x as f32 * 0.15, y as f32 * 0.15, s, 2) * 0.12 - 0.06;
                let mut b = scale(STONE, 0.30 * (k + grain));
                if in_y == 1 {
                    b = scale(b, 1.08);
                }
                b
            };
            //? Pillars between bays.
            let bay_x = x.rem_euclid(BAY);
            if bay_x < PILLAR {
                col = scale(col, 1.15);
                if bay_x == 0 {
                    col = scale(col, 1.15);
                } else if bay_x >= PILLAR - 2 {
                    col = scale(col, 0.7);
                }
            }
            //? String courses: a ledge band every 260 px.
            let course = y.rem_euclid(260);
            if course < 6 {
                col = match course {
                    0 => scale(STONE, 0.42),
                    4 | 5 => scale(STONE, 0.16),
                    _ => scale(STONE, 0.33),
                };
            }
            if let Some(WindowPixel::Stone(stone)) = window {
                col = stone;
            }
            //? Cool air near the top, warm haze from the foundry lower down.
            col = mix(col, BACK_FOG, 0.30 * (1.0 - depth));
            col = mix(col, WARM_HAZE, depth * depth * 0.18);
            c.set(x, y, col, 1.0);
        }
    }

    //? Hanging chains from the top.
    for i in 0..(w as i32 / 160) {
        let x = (rand01(i, 0, s.wrapping_add(5)) * w as f32) as i32;
        let len = 60 + (rand01(i, 1, s.wrapping_add(5)) * 260.0) as i32;
        for y in 0..len {
            let link = y.rem_euclid(5);
            let lit = scale(IRON, if link < 2 { 0.95 } else { 0.6 });
            c.set(x, y, lit, 1.0);
            if link == 1 || link == 3 {
                c.set(x + 1, y, scale(IRON, 0.45), 1.0);
            }
        }
    }

    //? Great bells on heavy beams across the shaft.
    for (beam_y, count) in [(232, 3), (820, 2)] {
        if beam_y + 12 >= h as i32 {
            continue;
        }
        for x in 0..w as i32 {
            for dy in 0..9 {
                let k = if dy >= 7 { 0.4 } else { 0.62 };
                let grain = value_noise(x as f32 * 0.4, (beam_y + dy) as f32 * 2.0, s) * 0.15;
                let wood = scale(TIMBER_DARK, k * (0.7 + grain));
                c.set(x, beam_y + dy, mix(wood, BACK_FOG, 0.35), 1.0);
            }
        }
        for n in 0..count {
            let bx = ((n as f32 + 0.5) / count as f32 * w as f32) as i32
                + (rand01(n, beam_y, s) * 60.0 - 30.0) as i32;
            let bw = 58 + (rand01(n, 1, s) * 26.0) as i32;
            let bh = (bw as f32 * 1.1) as i32;
            //? Yoke and straps.
            c.fill_rect(bx - 6, beam_y + 10, 12, 8, scale(IRON, 0.9), 1.0);
            paint_bell(&mut c, bx - bw / 2, beam_y + 18, bw, bh, 0.42);
        }
    }

    //? Light: shafts from each window falling down-right, and the glow from below.
    let mut light = Canvas::new(w, h);
    for win in windows.iter().filter(|w| !w.blind) {
        let len = 420.0;
        for dy in 0..len as i32 {
            let y = win.y + win.h + dy;
            if y >= h as i32 {
                break;
            }
            let t = dy as f32 / len;
            let shift = dy as f32 * 0.42;
            let fade = (1.0 - t).powf(2.2) * 0.085;
            for x in (win.x - 10)..(win.x + win.w + 10) {
                let edge = ((x - win.x) as f32).min((win.x + win.w - x) as f32);
                let soft = ((edge + 10.0) / 26.0).clamp(0.0, 1.0);
                let dust =
                    0.65 + 0.7 * fbm(x as f32 * 0.03 - y as f32 * 0.013, y as f32 * 0.02, s, 3);
                let a = fade * soft * soft * dust;
                if a > 0.004 {
                    let px = x + shift as i32;
                    let prev = light.get(px, y).map(|(_, a)| a).unwrap_or(0.0);
                    light.set(px, y, SHAFT_LIGHT, (prev + a).min(0.6));
                }
            }
        }
    }
    for y in (h as i32 * 7 / 10)..h as i32 {
        let t = (y as f32 / h as f32 - 0.7) / 0.3;
        let a = t * t * 0.10;
        for x in 0..w as i32 {
            let prev = light.get(x, y).map(|(_, a)| a).unwrap_or(0.0);
            if prev < a {
                light.set(x, y, WARM_GLOW, a);
            }
        }
    }
    (c, light)
}

const BRONZE_RAMP: [Rgb; 6] = [
    rgb(30, 18, 12),
    rgb(70, 44, 24),
    rgb(122, 82, 42),
    rgb(178, 126, 66),
    rgb(228, 176, 102),
    rgb(252, 228, 162),
];
const BELL_OUTLINE: Rgb = rgb(22, 13, 9);

//? A bell in pixel art: canon loop, shoulder, waist, sound bow and lip, lit from the
//? left with a warm bounce on the right, an inscription band, a dark outline.
fn paint_bell(c: &mut Canvas, ox: i32, oy: i32, w: i32, h: i32, brightness: f32) {
    let cx = ox as f32 + w as f32 / 2.0;
    let crown_h = ((h as f32 * 0.14).round() as i32).max(3);
    let body_top = oy + crown_h;
    let body_h = h - crown_h - 1;
    let half = |y: i32| -> f32 {
        let t = ((y - body_top) as f32 / body_h as f32).clamp(0.0, 1.0);
        w as f32 / 2.0 * (0.40 + 0.16 * t + 0.44 * t.powi(5))
    };
    let in_body = |x: i32, y: i32| -> bool {
        y >= body_top && y < body_top + body_h && (x as f32 + 0.5 - cx).abs() < half(y)
    };
    //? The canon: a loop on top, and the crown plate it stands on.
    let loop_w = (w as f32 * 0.30).max(4.0);
    let in_crown = |x: i32, y: i32| -> bool {
        if y < oy || y >= body_top {
            return false;
        }
        let dx = (x as f32 + 0.5 - cx) / (loop_w / 2.0);
        let dy = (y as f32 + 0.5 - (oy as f32 + crown_h as f32 * 0.6)) / (crown_h as f32 * 0.6);
        let d = dx * dx + dy * dy;
        (0.35..=1.0).contains(&d)
            || (y == body_top - 1 && (x as f32 + 0.5 - cx).abs() < half(body_top) * 0.8)
    };
    let inside = |x: i32, y: i32| in_body(x, y) || in_crown(x, y);

    for y in oy..oy + h {
        for x in ox..ox + w {
            if !inside(x, y) {
                continue;
            }
            let edge =
                !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
            if edge {
                c.set(x, y, BELL_OUTLINE, 1.0);
                continue;
            }
            if in_crown(x, y) {
                c.set(x, y, ramp(&BRONZE_RAMP, 0.45 * brightness, x, y), 1.0);
                continue;
            }
            let t = (y - body_top) as f32 / body_h as f32;
            let sx = (x as f32 + 0.5 - cx) / half(y);
            let mut l = 0.60 - 0.36 * sx;
            if (sx + 0.42).abs() < 0.13 {
                l += 0.30; //* highlight stripe
            }
            if sx > 0.55 {
                l += 0.16 * (sx - 0.55) / 0.45; //* warm bounce from below
            }
            if t > 0.84 {
                l += 0.10; //* sound bow catches more light
            }
            //? Inscription band: two rule lines and a row of raised letters.
            if (t - 0.16).abs() < 0.02 || (t - 0.27).abs() < 0.02 {
                l -= 0.18;
            } else if (t - 0.215).abs() < 0.03 && (x - ox) % 3 == 0 {
                l += 0.24;
            }
            let mut col = ramp(&BRONZE_RAMP, l * brightness, x, y);
            if value_noise(x as f32 * 0.4, y as f32 * 0.12, 77) > 0.76 {
                col = mix(col, PATINA, 0.35);
            }
            c.set(x, y, col, 1.0);
        }
    }
    //? The mouth: a dark sliver under the lip.
    let mouth = body_top + body_h;
    let mh = half(mouth - 1) * 0.85;
    for x in (cx - mh) as i32..(cx + mh) as i32 {
        c.set(x, mouth, BELL_OUTLINE, 1.0);
    }
}

// ---------------------------------------------------------------------------
// Play: the surfaces, from the material grid
// ---------------------------------------------------------------------------

fn material(level: &LdtkLevel, cx: i32, cy: i32) -> Option<Material> {
    let cx = cx.clamp(0, level.cols as i32 - 1) as usize;
    let cy = cy.clamp(0, level.rows as i32 - 1) as usize;
    level.material_at(cx, cy)
}

fn opaque(level: &LdtkLevel, cx: i32, cy: i32) -> bool {
    matches!(
        material(level, cx, cy),
        Some(Material::Stone | Material::Brick | Material::Bronze)
    )
}

//? How many cells a solid cell is from open air (0 = on the surface), up to 4.
fn depth_in_cells(level: &LdtkLevel, cx: i32, cy: i32) -> i32 {
    for r in 1..=4i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                if (dx.abs() == r || dy.abs() == r) && !opaque(level, cx + dx, cy + dy) {
                    return r - 1;
                }
            }
        }
    }
    4
}

fn stone_pattern(x: i32, y: i32, s: u32) -> Rgb {
    let row = y.div_euclid(12);
    let off = if row % 2 == 0 { 0 } else { 12 };
    let in_x = (x + off).rem_euclid(24);
    let in_y = y.rem_euclid(12);
    if in_x == 0 || in_y == 0 {
        return scale(MORTAR, 0.9 + 0.2 * rand01(x, y, s));
    }
    let block = (x + off).div_euclid(24);
    let k = 0.80 + 0.32 * rand01(block, row, s);
    let grain = fbm(x as f32 * 0.22, y as f32 * 0.22, s, 3) * 0.24 - 0.12;
    let mut c = scale(STONE, k + grain);
    match in_y {
        1 => c = scale(c, 1.14),
        11 => c = scale(c, 0.84),
        _ => {}
    }
    if in_x == 1 {
        c = scale(c, 1.06);
    } else if in_x == 23 {
        c = scale(c, 0.9);
    }
    c
}

fn brick_pattern(x: i32, y: i32, s: u32) -> Rgb {
    let row = y.div_euclid(5);
    let off = if row % 2 == 0 { 0 } else { 5 };
    let in_x = (x + off).rem_euclid(10);
    let in_y = y.rem_euclid(5);
    if in_x == 0 || in_y == 0 {
        return BRICK_MORTAR;
    }
    let k = 0.78 + 0.36 * rand01((x + off).div_euclid(10), row, s);
    let mut c = scale(
        BRICK,
        k + fbm(x as f32 * 0.4, y as f32 * 0.4, s, 2) * 0.16 - 0.08,
    );
    if in_y == 1 {
        c = scale(c, 1.12);
    }
    c
}

fn bronze_pattern(x: i32, y: i32, s: u32) -> Rgb {
    let lx = x.rem_euclid(16);
    let ly = y.rem_euclid(16);
    if lx == 0 || ly == 0 {
        return scale(BRONZE_LO, 0.55);
    }
    let t = ly as f32 / 15.0;
    let mut c = mix(
        BRONZE_HI,
        BRONZE_LO,
        t * 0.75 + fbm(x as f32 * 0.1, y as f32 * 0.3, s, 2) * 0.25,
    );
    if ly == 3 || ly == 4 {
        c = scale(c, 1.12);
    }
    //? Rivets in the corners: a bright head and a shadow.
    for (rx, ry) in [(3, 3), (12, 3), (3, 12), (12, 12)] {
        if lx == rx && ly == ry {
            return BRONZE_EDGE;
        }
        if lx == rx + 1 && ly == ry + 1 {
            return scale(BRONZE_LO, 0.5);
        }
    }
    if fbm(x as f32 * 0.12, y as f32 * 0.12, s.wrapping_add(4), 3) > 0.64 {
        c = mix(c, PATINA, 0.45);
    }
    c
}

fn paint_play(level: &LdtkLevel, seed: u32) -> Canvas {
    let w = level.cols as u32 * TILE as u32;
    let h = level.rows as u32 * TILE as u32;
    let mut c = Canvas::new(w, h);
    let s = seed.wrapping_add(3);

    for cy in 0..level.rows as i32 {
        for cx in 0..level.cols as i32 {
            match material(level, cx, cy) {
                Some(m @ (Material::Stone | Material::Brick | Material::Bronze)) => {
                    paint_solid_cell(&mut c, level, cx, cy, m, s)
                }
                Some(Material::Timber) => paint_timber_cell(&mut c, level, cx, cy, s),
                Some(Material::Molten) => paint_molten_cell(&mut c, cx, cy, s),
                None => {
                    if opaque(level, cx, cy + 1) {
                        paint_debris(&mut c, cx, cy, s);
                    }
                }
            }
        }
    }

    //? Columns (decor) first: they stand behind the bells.
    for e in level.entities.iter().filter(|e| e.identifier == "Column") {
        paint_column(&mut c, level, e.px[0] as i32, e.px[1] as i32, s);
    }
    //? Great bells (decor), hanging on two chains from the ceiling above their crown.
    for e in level
        .entities
        .iter()
        .filter(|e| e.identifier == "GreatBell")
    {
        paint_great_bell(&mut c, level, e.px[0] as i32, e.px[1] as i32, s);
    }

    //? Contact shadows: air next to a surface darkens, so ledges stand off the wall behind.
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if c.get(x, y).is_some_and(|(_, a)| a > 0.0) {
                continue;
            }
            let (cx, cy) = (x.div_euclid(TILE), y.div_euclid(TILE));
            if opaque(level, cx, cy) {
                continue; //* a chipped edge pixel; leave it open
            }
            let mut d = 99;
            for (dx, dy, lim) in [(0, -1, 7), (-1, 0, 4), (1, 0, 4), (0, 1, 3)] {
                for k in 1..=lim {
                    let (nx, ny) = (x + dx * k, y + dy * k);
                    if opaque(level, nx.div_euclid(TILE), ny.div_euclid(TILE)) {
                        d = d.min(k);
                        break;
                    }
                }
            }
            if d < 99 {
                let a = 0.42 * (1.0 - (d - 1) as f32 / 7.0).max(0.0);
                c.set(x, y, rgb(8, 6, 8), a);
            }
        }
    }

    //? Light over the whole floor: cool from the sky above, warm from the foundry below.
    for y in 0..h as i32 {
        let v = y as f32 / h as f32;
        let bright = 1.0 - 0.28 * v;
        let warm = v.powi(3) * 0.45;
        for x in 0..w as i32 {
            if let Some((col, a)) = c.get(x, y)
                && a > 0.0
            {
                let lit = add(
                    scale(col, bright),
                    scale(WARM_GLOW, warm * (col[0] / 255.0)),
                );
                c.set(x, y, lit, a);
            }
        }
    }
    c
}

//? A column set back from the play plane: darker than anything she can touch, so it reads as
//? behind her. Capital, shaft, base, from `top` down to the first solid cell.
fn paint_column(c: &mut Canvas, level: &LdtkLevel, x: i32, top: i32, s: u32) {
    let mut bottom = top;
    while bottom < c.h as i32 && !opaque(level, x.div_euclid(TILE), bottom.div_euclid(TILE)) {
        bottom += 1;
    }
    const SHAFT: i32 = 16;
    const CAP: i32 = 28;
    let back = 0.82;
    for y in top..bottom {
        let from_top = y - top;
        let from_bottom = bottom - 1 - y;
        let (half, k) = if from_top < 6 {
            //? Capital: a block, then a step in to the shaft.
            (
                if from_top < 4 { CAP / 2 } else { CAP / 2 - 2 },
                if from_top == 0 { 0.9 } else { 0.7 },
            )
        } else if from_bottom < 5 {
            (
                if from_bottom < 3 {
                    CAP / 2
                } else {
                    CAP / 2 - 2
                },
                0.62,
            )
        } else {
            (SHAFT / 2, 0.0)
        };
        for dx in -half..half {
            let col = if k > 0.0 {
                scale(STONE, k * back * if dx < 0 { 1.1 } else { 0.85 })
            } else {
                //? The shaft: drums of stone, lit from the left.
                let u = (dx + half) as f32 / (2 * half) as f32;
                let light = 1.05 - 0.55 * u;
                let drum = (y - top).rem_euclid(28) == 0;
                let grain = fbm(x as f32 * 0.2 + dx as f32 * 0.3, y as f32 * 0.15, s, 2) * 0.12;
                if drum {
                    scale(MORTAR, 0.8)
                } else {
                    scale(STONE, back * (light + grain))
                }
            };
            c.set(x + dx, y, mix(col, BACK_FOG, 0.08), 1.0);
        }
    }
}

const GREAT_BELL_W: i32 = 64;
const GREAT_BELL_H: i32 = 70;

fn paint_great_bell(c: &mut Canvas, level: &LdtkLevel, x: i32, crown: i32, s: u32) {
    //? Chains: from each side of the canon up to the first solid cell above.
    for side in [-7, 6] {
        let cx = x + side;
        let mut top = crown;
        while top > 0 && !opaque(level, cx.div_euclid(TILE), (top - 1).div_euclid(TILE)) {
            top -= 1;
        }
        for y in top..crown + 4 {
            let link = (y + side).rem_euclid(6);
            let k = if link < 3 { 1.25 } else { 0.8 };
            c.set(cx, y, scale(IRON, k), 1.0);
            if link == 1 || link == 4 {
                c.set(cx + 1, y, scale(IRON, 0.55), 1.0);
                c.set(cx - 1, y, scale(IRON, 0.55), 1.0);
            }
        }
        //? An iron plate where the chain is bolted into the vault.
        c.fill_rect(cx - 3, top, 7, 3, scale(IRON, 0.9), 1.0);
        c.set(cx, top + 1, scale(IRON, 1.6), 1.0);
    }
    //? A cross-beam yoke the chains lift by.
    for dx in -11..=11 {
        for dy in 0..4 {
            let grain = value_noise((x + dx) as f32 * 0.5, dy as f32 * 2.0, s) * 0.2;
            let k = if dy == 0 {
                1.1
            } else if dy == 3 {
                0.55
            } else {
                0.8
            };
            c.set(
                x + dx,
                crown + 2 + dy,
                scale(TIMBER, k * (0.85 + grain)),
                1.0,
            );
        }
    }
    paint_bell(
        c,
        x - GREAT_BELL_W / 2,
        crown + 5,
        GREAT_BELL_W,
        GREAT_BELL_H,
        0.85,
    );
}

fn paint_solid_cell(c: &mut Canvas, level: &LdtkLevel, cx: i32, cy: i32, m: Material, s: u32) {
    let up = !opaque(level, cx, cy - 1);
    let down = !opaque(level, cx, cy + 1);
    let left = !opaque(level, cx - 1, cy);
    let right = !opaque(level, cx + 1, cy);
    let depth = depth_in_cells(level, cx, cy);
    for ly in 0..TILE {
        for lx in 0..TILE {
            let x = cx * TILE + lx;
            let y = cy * TILE + ly;
            let e_up = if up { ly } else { 99 };
            let e_down = if down { TILE - 1 - ly } else { 99 };
            let e_left = if left { lx } else { 99 };
            let e_right = if right { TILE - 1 - lx } else { 99 };

            //? Chipped edges on the sides and underside; tops stay walkable.
            let chip_v = (value_noise(y as f32 * 0.45, cx as f32, s) * 3.4) as i32;
            let chip_h = (value_noise(x as f32 * 0.45, cy as f32, s.wrapping_add(1)) * 3.0) as i32;
            if (left && e_left < chip_v) || (right && e_right < chip_v) || (down && e_down < chip_h)
            {
                continue;
            }
            if up && ly == 0 && rand01(x, y, s) < 0.10 {
                continue;
            }

            let mut col = match m {
                Material::Brick => brick_pattern(x, y, s),
                Material::Bronze => bronze_pattern(x, y, s),
                _ => stone_pattern(x, y, s),
            };
            //? Deeper inside a mass is darker.
            col = scale(col, 1.0 - 0.11 * depth.min(3) as f32);
            //? Edges: tops catch the sky, undersides fall into shadow.
            let rim = if m == Material::Bronze {
                BRONZE_EDGE
            } else {
                SKY_RIM
            };
            match e_up {
                0 => col = mix(col, rim, 0.7),
                1 => col = mix(col, rim, 0.35),
                2 | 3 => col = scale(col, 1.06),
                _ => {}
            }
            match e_down.min(99) {
                0 => col = scale(col, 0.42),
                1 => col = scale(col, 0.68),
                _ => {}
            }
            if e_left <= chip_v {
                col = scale(col, 1.12);
            }
            if e_right <= chip_v {
                col = scale(col, 0.70);
            }
            c.set(x, y, col, 1.0);
        }
    }
}

fn paint_timber_cell(c: &mut Canvas, level: &LdtkLevel, cx: i32, cy: i32, s: u32) {
    let is_timber = |dx: i32| matches!(material(level, cx + dx, cy), Some(Material::Timber));
    for lx in 0..TILE {
        let x = cx * TILE + lx;
        for ly in 0..5 {
            let y = cy * TILE + ly;
            let grain = value_noise(x as f32 * 0.35, ly as f32 * 1.7 + cy as f32, s);
            let mut col = match ly {
                0 => mix(TIMBER_HI, SKY_RIM, 0.35),
                1 => TIMBER_HI,
                4 => scale(TIMBER_DARK, 0.7),
                _ => mix(TIMBER, TIMBER_DARK, grain * 0.6),
            };
            if (x + cy * 7).rem_euclid(28) == 0 && ly > 0 {
                col = scale(TIMBER_DARK, 0.6); //* plank joint
            }
            c.set(x, y, col, 1.0);
        }
    }
    //? Iron brackets where a beam meets a wall, and pegs along long runs.
    let wall_left = opaque(level, cx - 1, cy) && !is_timber(-1);
    let wall_right = opaque(level, cx + 1, cy) && !is_timber(1);
    for i in 0..8 {
        if wall_left {
            c.set(cx * TILE + i, cy * TILE + 5 + i, IRON, 1.0);
            c.set(cx * TILE, cy * TILE + 5 + i, scale(IRON, 0.8), 1.0);
        }
        if wall_right {
            c.set(cx * TILE + TILE - 1 - i, cy * TILE + 5 + i, IRON, 1.0);
            c.set(
                cx * TILE + TILE - 1,
                cy * TILE + 5 + i,
                scale(IRON, 0.8),
                1.0,
            );
        }
    }
    if !wall_left && !wall_right && hash(cx, cy, s).is_multiple_of(3) {
        c.set(cx * TILE + 7, cy * TILE + 2, scale(IRON, 1.3), 1.0);
    }
}

fn paint_molten_cell(c: &mut Canvas, cx: i32, cy: i32, s: u32) {
    for ly in 0..TILE {
        for lx in 0..TILE {
            let x = cx * TILE + lx;
            let y = cy * TILE + ly;
            let n = fbm(x as f32 * 0.15, y as f32 * 0.15, s, 3);
            c.set(x, y, mix(MOLTEN, rgb(255, 228, 140), n * 0.8), 1.0);
        }
    }
}

//? Rubble and the odd bronze shard on top of solid ground.
fn paint_debris(c: &mut Canvas, cx: i32, cy: i32, s: u32) {
    let base_y = cy * TILE + TILE - 1;
    for lx in 0..TILE {
        let x = cx * TILE + lx;
        let r = rand01(x, cy, s.wrapping_add(8));
        if r < 0.07 {
            let tall = if r < 0.025 { 2 } else { 1 };
            for k in 0..tall {
                c.set(x, base_y - k, mix(scale(STONE, 1.15), SKY_RIM, 0.25), 1.0);
            }
        }
    }
    if rand01(cx, cy, s.wrapping_add(12)) < 0.04 {
        let x0 = cx * TILE + 4;
        for k in 0..5 {
            c.set(x0 + k, base_y, scale(BRONZE_HI, 0.9), 1.0);
        }
        c.set(x0 + 1, base_y - 1, BRONZE_EDGE, 1.0);
        c.set(x0 + 2, base_y - 1, scale(BRONZE_HI, 0.8), 1.0);
    }
}

//? Level-pixel y of the ceiling above a grapple anchor (where its chain hangs from).
fn chain_top(level: &LdtkLevel, anchor: Vec2) -> f32 {
    let cx = (anchor.x / TILE as f32) as i32;
    let mut cy = (anchor.y / TILE as f32) as i32 - 1;
    while cy > 0 && !opaque(level, cx, cy) {
        cy -= 1;
    }
    ((cy + 1) * TILE) as f32
}

// ---------------------------------------------------------------------------
// Props atlas
// ---------------------------------------------------------------------------

//? The cell-top y of the first solid cell below a point (level pixels).
fn floor_below(level: &LdtkLevel, p: Vec2) -> f32 {
    let cx = (p.x / TILE as f32) as i32;
    let mut cy = (p.y / TILE as f32) as i32;
    while cy < level.rows as i32 && !opaque(level, cx, cy) {
        cy += 1;
    }
    (cy * TILE) as f32
}

fn paint_atlas() -> Canvas {
    let mut c = Canvas::new(ATLAS_W, ATLAS_H);
    paint_bell(
        &mut c,
        BELL.x as i32,
        BELL.y as i32,
        BELL.w as i32,
        BELL.h as i32 - 1,
        1.0,
    );

    //? Yoke: a wooden headstock with two iron straps.
    for y in 0..YOKE.h as i32 {
        for x in 0..YOKE.w as i32 {
            let col = match y {
                0 => TIMBER_HI,
                4 => scale(TIMBER_DARK, 0.6),
                _ => mix(
                    TIMBER,
                    TIMBER_DARK,
                    value_noise(x as f32 * 0.6, y as f32, 5) * 0.6,
                ),
            };
            let col = if x == 3 || x == YOKE.w as i32 - 4 {
                scale(IRON, 1.3)
            } else {
                col
            };
            let col = if x == 0 || x == YOKE.w as i32 - 1 {
                scale(col, 0.6)
            } else {
                col
            };
            c.set(YOKE.x as i32 + x, YOKE.y as i32 + y, col, 1.0);
        }
    }

    //? Chain: a round link seen face-on, then one seen edge-on.
    let (chx, chy) = (CHAIN.x as i32, CHAIN.y as i32);
    for y in 0..6 {
        for x in 0..5 {
            let border = x == 0 || x == 4 || y == 0 || y == 5;
            let corner = (x == 0 || x == 4) && (y == 0 || y == 5);
            if border && !corner {
                let col = match x {
                    0 => scale(IRON, 2.0),
                    4 => scale(IRON, 0.8),
                    _ => scale(IRON, 1.45),
                };
                c.set(chx + x, chy + y, col, 1.0);
            }
        }
    }
    for y in 5..10 {
        c.set(chx + 2, chy + y, scale(IRON, 1.9), 1.0);
        c.set(chx + 3, chy + y, scale(IRON, 0.85), 1.0);
    }

    //? A soft disc for additive glows.
    let r = GLOW.w / 2.0;
    for y in 0..GLOW.h as i32 {
        for x in 0..GLOW.w as i32 {
            let d = ((x as f32 + 0.5 - r).powi(2) + (y as f32 + 0.5 - r).powi(2)).sqrt() / r;
            let a = (1.0 - d).max(0.0).powi(2);
            c.set(GLOW.x as i32 + x, GLOW.y as i32 + y, rgb(255, 255, 255), a);
        }
    }

    paint_shrine(&mut c, SHRINE.x as i32, SHRINE.y as i32);
    c
}

//? The checkpoint: a small bell frame on a stone plinth, with a pull cord.
fn paint_shrine(c: &mut Canvas, ox: i32, oy: i32) {
    let (w, h) = (SHRINE.w as i32, SHRINE.h as i32);
    //? Plinth.
    for y in h - 5..h {
        for x in 0..w {
            let col = match y - (h - 5) {
                0 => mix(scale(STONE, 1.1), SKY_RIM, 0.35),
                4 => scale(STONE, 0.35),
                _ => {
                    if x % 10 == 0 {
                        MORTAR
                    } else {
                        scale(STONE, 0.85 + 0.1 * rand01(x / 10, y, 3))
                    }
                }
            };
            c.set(ox + x, oy + y, col, 1.0);
        }
    }
    //? Posts.
    for post in [3, w - 6] {
        for y in 7..h - 5 {
            for dx in 0..3 {
                let col = match dx {
                    0 => TIMBER_HI,
                    1 => TIMBER,
                    _ => TIMBER_DARK,
                };
                c.set(ox + post + dx, oy + y, col, 1.0);
            }
        }
    }
    //? A little pitched cap and the crossbar.
    for (row, inset) in [(0, 11), (1, 7), (2, 3)] {
        for x in inset..w - inset {
            let col = if row == 0 || x == inset {
                mix(TIMBER_DARK, SKY_RIM, 0.3)
            } else {
                scale(TIMBER_DARK, 0.8)
            };
            c.set(ox + x, oy + row, col, 1.0);
        }
    }
    for y in 3..7 {
        for x in 0..w {
            let col = match y {
                3 => TIMBER_HI,
                6 => scale(TIMBER_DARK, 0.6),
                _ => mix(
                    TIMBER,
                    TIMBER_DARK,
                    value_noise(x as f32 * 0.5, y as f32, 9) * 0.5,
                ),
            };
            c.set(ox + x, oy + y, col, 1.0);
        }
    }
    //? The hand bell on a short hook.
    let mid = ox + w / 2;
    c.set(mid, oy + 7, scale(IRON, 1.6), 1.0);
    c.set(mid, oy + 8, scale(IRON, 1.2), 1.0);
    paint_bell(c, mid - 8, oy + 8, 16, 18, 1.0);
    //? Pull cord in the tuner's blue, with a tassel.
    let cord = rgb(150, 196, 246);
    for y in oy + 27..oy + 34 {
        c.set(mid, y, cord, 1.0);
    }
    for (y, half) in [(34, 1), (35, 1), (36, 2), (37, 2)] {
        for x in mid - half..=mid + half {
            c.set(
                x,
                oy + y,
                scale(cord, if x == mid - half { 1.0 } else { 0.7 }),
                1.0,
            );
        }
    }
}

//? A move's kit lying in the level before she takes it: floating, humming in the tuner's
//? blue. The hook is a small iron hook on a loop of chain; other kit, for now, a cast token.
impl WorldArt {
    //? A move's kit lying in wait: drawn as a small object with its own outline, hanging and
    //? turning slowly, with a soft blue glint (the tuner's colour) so it reads as hers to take.
    pub fn draw_unlock(
        &self,
        ctx: &mut Context<JourneyAction>,
        at: Vec2,
        m: crate::player::Move,
        time: f32,
    ) {
        use super::tuner::{disc, line, outline};
        const SIZE: i32 = 24;
        let bob = (time * 2.0).sin() * 1.5;
        let origin = Vec2::new((at.x - 12.0).round(), (at.y - 16.0 + bob).round());
        let pulse = 0.5 + 0.5 * (time * 3.1).sin();
        self.glow(
            ctx,
            origin + Vec2::new(12.0, 13.0),
            14.0,
            [
                TUNER_BLUE[0],
                TUNER_BLUE[1],
                TUNER_BLUE[2],
                0.10 + 0.08 * pulse,
            ],
        );

        let mut c = Canvas::new(SIZE as u32, SIZE as u32);
        let lit = scale(IRON, 2.3);
        let mid = scale(IRON, 1.6);
        let dark = scale(IRON, 1.0);
        let v = |x: f32, y: f32| Vec2::new(x, y);
        match m {
            crate::player::Move::Hook => {
                //? The eye it hangs by, a ring.
                for k in 0..16 {
                    let a = k as f32 / 16.0 * std::f32::consts::TAU;
                    let q = v(12.0 + a.cos() * 2.4, 5.0 + a.sin() * 2.4);
                    c.set(
                        q.x.round() as i32,
                        q.y.round() as i32,
                        if a.sin() < 0.0 { lit } else { mid },
                        1.0,
                    );
                }
                //? The shank, lit down its left side.
                line(&mut c, v(12.0, 8.0), v(12.0, 16.0), 1.6, mid);
                line(&mut c, v(11.5, 8.5), v(11.5, 15.0), 0.6, lit);
                //? The curl: down round the bottom and up into a point.
                let centre = v(9.0, 16.5);
                for k in 0..=14 {
                    let a = k as f32 / 14.0 * std::f32::consts::PI;
                    let q = centre + v(a.cos() * 3.0, a.sin() * 3.0);
                    disc(&mut c, q, 0.9, if k < 7 { mid } else { dark });
                }
                line(&mut c, v(6.0, 16.5), v(6.0, 13.0), 1.2, dark);
                c.set(6, 12, lit, 1.0);
                //? A glint where the light catches the bend.
                c.set(11, 18, scale(SKY_RIM, 1.1), 1.0);
            }
            _ => {
                //? Kit not drawn yet: a plain iron token.
                disc(&mut c, v(12.0, 12.0), 4.0, mid);
                disc(&mut c, v(11.0, 11.0), 2.0, lit);
                c.set(13, 14, dark, 1.0);
            }
        }
        outline(&mut c);

        //? Rows of equal pixels become one rect each.
        for y in 0..SIZE {
            let mut x = 0;
            while x < SIZE {
                let Some((col, a)) = c.get(x, y) else { break };
                if a == 0.0 {
                    x += 1;
                    continue;
                }
                let mut end = x + 1;
                while let Some((next, na)) = c.get(end, y) {
                    if na == 0.0 || next != col {
                        break;
                    }
                    end += 1;
                }
                ctx.draw_rect_layer(
                    RenderLayer::World,
                    origin + Vec2::new(x as f32, y as f32),
                    Vec2::new((end - x) as f32, 1.0),
                    super::canvas::linear(col, 1.0),
                );
                x = end;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOUNDRY: &str = include_str!("../../assets/levels/foundry.ldtk");

    #[test]
    fn floor_one_paints_every_solid_cell() {
        let level = crate::ldtk::read_level(FOUNDRY, Some("Floor1_BellTower")).unwrap();
        let play = paint_play(&level, 1);
        assert_eq!(play.w, level.cols as u32 * 16);
        //? The middle of the tower's left wall is painted and opaque.
        let (_, a) = play.get(8, 400).unwrap();
        assert_eq!(a, 1.0);
        //? Open air in the middle of the tower stays transparent.
        let (_, a) = play.get(400, 300).unwrap();
        assert_eq!(a, 0.0);
    }

    #[test]
    fn decor_is_painted_where_placed() {
        let level = crate::ldtk::read_level(FOUNDRY, Some("Floor1_BellTower")).unwrap();
        let play = paint_play(&level, 7);
        for e in level.entities.iter().filter(|e| e.identifier == "Column") {
            let (x, y) = (e.px[0] as i32, e.px[1] as i32 + 40);
            let (_, a) = play.get(x, y).unwrap();
            assert_eq!(a, 1.0, "column at {x},{y}");
        }
        let bell = level
            .entities
            .iter()
            .find(|e| e.identifier == "GreatBell")
            .unwrap();
        let (_, a) = play.get(bell.px[0] as i32, bell.px[1] as i32 + 40).unwrap();
        assert_eq!(a, 1.0, "great bell");
    }

    #[test]
    fn windows_are_open_and_walls_are_not() {
        let windows = window_rects(800, 900);
        let (back, _) = paint_back(800, 900, &windows, 3);
        let w = &windows[0];
        let (_, a) = back.get(w.x + LIGHT_W / 2, w.y + w.h - 4).unwrap();
        assert_eq!(a, 0.0);
        //? The column between the two lights is stone.
        let (_, a) = back
            .get(w.x + LIGHT_W + MULLION / 2, w.y + w.h - 10)
            .unwrap();
        assert_eq!(a, 1.0);
        let (_, a) = back.get(5, 300).unwrap();
        assert_eq!(a, 1.0);
    }
}
