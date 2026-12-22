use super::canvas::{Canvas, Rgb, Steps, add, fbm, hash, mix, rand01, rgb, scale, value_noise};
use super::{casting, drawing, furnace, hall, shafts};
use crate::anchor_bell::AnchorBell;
use crate::enemy::Enemy;
use crate::input::JourneyAction;
use crate::ldtk::{LdtkLevel, Material};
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
use crate::offering::Offering;
use crate::surge::{self, Surge};
use crate::wader::Wade;
use engine::{Context, Rect, RenderLayer, Vec2};

pub(super) const TILE: i32 = 16;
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

//? Which back wall a floor has.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    Tower,
    Hall,
    Shafts,
    Furnaces,
    Casting,
    Pit,
    Drawing,
}

//? The colours a floor's stone and light come in.
#[derive(Clone, Copy)]
struct Tone {
    place: Place,
    stone: Rgb,
    mortar: Rgb,
    brick: Rgb,
    //* Top edges catch this light.
    rim: Rgb,
    //* What things set back from the play plane fade toward.
    air: Rgb,
    //* The light from below and how much of it there is at the bottom.
    below: Rgb,
    below_k: f32,
}

const TOWER: Tone = Tone {
    place: Place::Tower,
    stone: STONE,
    mortar: MORTAR,
    brick: BRICK,
    rim: SKY_RIM,
    air: BACK_FOG,
    below: WARM_GLOW,
    below_k: 0.45,
};
//? Floor 2: lamplight on limestone gone yellow with smoke.
const HALL: Tone = Tone {
    place: Place::Hall,
    stone: rgb(98, 86, 64),
    mortar: rgb(42, 35, 26),
    brick: rgb(108, 66, 44),
    rim: rgb(240, 206, 142),
    air: rgb(40, 31, 24),
    below: rgb(255, 170, 84),
    below_k: 0.16,
};

//? Floor 3: raw rock the grey of cold ash, and the only light is fire from underneath.
const SHAFTS: Tone = Tone {
    place: Place::Shafts,
    stone: rgb(88, 84, 92),
    mortar: rgb(22, 20, 25),
    brick: rgb(70, 62, 68),
    rim: rgb(198, 190, 188),
    air: rgb(20, 17, 22),
    below: rgb(255, 88, 34),
    below_k: 0.22,
};

//? Floor 4: black iron, and white heat behind it.
const FURNACES: Tone = Tone {
    place: Place::Furnaces,
    stone: rgb(62, 54, 56),
    mortar: rgb(24, 19, 20),
    brick: rgb(70, 42, 34),
    rim: rgb(255, 226, 178),
    air: rgb(96, 66, 48),
    below: rgb(255, 150, 70),
    below_k: 0.10,
};

//? Floor 5: ash and sand, and no fire anywhere.
const CASTING: Tone = Tone {
    place: Place::Casting,
    stone: rgb(84, 80, 76),
    mortar: rgb(40, 36, 32),
    brick: rgb(74, 60, 52),
    rim: rgb(214, 204, 184),
    air: rgb(30, 28, 28),
    below: rgb(120, 110, 96),
    below_k: 0.0,
};

//? The founder's pit: wine-red stone, so that his bell is the only gold in it.
const PIT: Tone = Tone {
    place: Place::Pit,
    stone: rgb(112, 66, 62),
    mortar: rgb(36, 20, 26),
    brick: rgb(104, 52, 50),
    rim: rgb(255, 214, 166),
    air: rgb(24, 13, 19),
    below: rgb(90, 50, 44),
    below_k: 0.0,
};

//? The workshop's room: slate swept with chalk, against dark bronze.
const DRAWING: Tone = Tone {
    place: Place::Drawing,
    stone: rgb(84, 84, 78),
    mortar: rgb(26, 25, 23),
    brick: rgb(84, 66, 48),
    rim: rgb(226, 218, 196),
    air: rgb(30, 25, 20),
    below: rgb(255, 206, 138),
    below_k: 0.08,
};

fn tone_of(level: &LdtkLevel) -> &'static Tone {
    match level.look() {
        "Floor2_TuningHall" => &HALL,
        "Workshop_Playground" => &DRAWING,
        "Floor3_ChainShafts" | "Test_Hammers" | "Test_Rigger" | "Test_Strike" => &SHAFTS,
        "Floor4_Furnaces" => &FURNACES,
        "Floor5_CastingFloor" | "Test_Listener" => &CASTING,
        "Floor6_Pit" => &PIT,
        _ => &TOWER,
    }
}

const FAR_PARALLAX: f32 = 0.3;
pub const BACK_PARALLAX: f32 = 0.82;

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
    //? A bell under its yoke, to be drawn turned.
    bell: Canvas,
    //? The same small pictures again, dark, for what hangs behind the floors. Pictures from
    //? one texture are drawn together, so these need their own to stay behind.
    behind: usize,
}
//? Where the bell's middle is in that picture.
const BELL_MIDDLE: Vec2 = Vec2::new(BELL.w / 2.0, YOKE.h - 2.0 + BELL.h / 2.0);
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
//? The dent: x, y and width in the shrine's picture, and whether it is shadow or light.
const DENT: [(f32, f32, f32, bool); 6] = [
    (21.0, 19.0, 2.0, true),
    (20.0, 20.0, 3.0, true),
    (20.0, 21.0, 4.0, true),
    (20.0, 22.0, 4.0, true),
    (21.0, 23.0, 4.0, true),
    (19.0, 21.0, 1.0, false),
];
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
    shafts: bool,
    great_bell: bool,
    //* The tops of molten pools: left, right and height, in level pixels.
    pools: Vec<(f32, f32, f32)>,
}

//? What the frame needs from the game to draw props.
#[derive(Debug, Clone, Copy)]
pub struct Channel {
    pub left: f32,
    pub right: f32,
    pub surface: f32,
    pub bottom: f32,
    pub seed: usize,
    //? Where the stream comes down, how far the metal has run from there, and whether the
    //? stream is in it now.
    pub lands: f32,
    pub reach: f32,
    pub stirred: bool,
}

pub struct DrawState<'a> {
    pub camera: Vec2,
    pub screen: Vec2,
    //* World y of the level's top row.
    pub top: f32,
    pub bells: &'a [AnchorBell],
    //? The bell she aims at or hangs from.
    pub target: Option<usize>,
    //? Shrines rung this run (indices in level order): lit; the others dim.
    pub rung: &'a [usize],
    //? Metal the ladles have poured, where it stands now.
    pub channels: &'a [Channel],
    //? What runs along the metal.
    pub waves: &'a [Surge],
    //? The Warden who stands in it. It is drawn over what of him is under.
    pub wader: Option<(&'a Enemy, &'a Wade)>,
    pub offering: Option<&'a Offering>,
    //? The first shrine here is the tower's dented bell.
    pub dented: bool,
    pub exit: Vec2,
    //* Seconds since the floor started, for particles and sway.
    pub time: f32,
    //? How thick the embers are, 0 to 1.
    pub embers: f32,
    //? How dark it has been made, 0 to 1 (the Listener).
    pub hush: f32,
}

//? A floor painted but not yet on the graphics card. Plain data, so it can be made on
//? another thread while she is still on the floor above.
pub struct Painted {
    far: Canvas,
    back: Canvas,
    light: Canvas,
    play: Canvas,
    props: Canvas,
    level_w: f32,
    level_h: f32,
    chain_tops: Vec<(Vec2, f32)>,
    shrines: Vec<Vec2>,
    shafts: bool,
    great_bell: bool,
    pools: Vec<(f32, f32, f32)>,
}

impl Painted {
    //? Paint every layer of `level`, for a view `screen` pixels large.
    pub fn paint(level: &LdtkLevel, screen: Vec2) -> Self {
        Painting::new(level, screen).finish()
    }
}

//? A floor painted a piece at a time, so the web build can spread it over frames: it has no
//? thread to paint on. `Painted::paint` is the same done in one go, and comes out the same.
pub struct Painting {
    level: LdtkLevel,
    seed: u32,
    place: Place,
    windows: Vec<Window>,
    far: Canvas,
    back: Canvas,
    light: Canvas,
    play: Canvas,
    props: Option<Canvas>,
    layer: u8,
    steps: Steps,
}

impl Painting {
    pub fn new(level: &LdtkLevel, screen: Vec2) -> Self {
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
        let (bw, bh) = layer_size(BACK_PARALLAX);
        let place = tone_of(level).place;
        //* The tower's light is a layer of its own; the hall lights its wall from one.
        let light = match place {
            Place::Tower | Place::Hall | Place::Drawing => Canvas::new(bw, bh),
            _ => Canvas::new(1, 1),
        };
        Self {
            level: level.clone(),
            seed,
            place,
            windows: window_rects(bw, bh),
            far: Canvas::new(fw, fh),
            back: Canvas::new(bw, bh),
            light,
            play: Canvas::new(level_w as u32, level_h as u32),
            props: None,
            layer: 0,
            steps: Steps::all(),
        }
    }

    //? Paint until `until` (with none, to the end). True once every layer is done.
    pub fn step(&mut self, until: Option<instant::Instant>) -> bool {
        while self.layer < 4 {
            let st = &mut self.steps;
            st.start(until);
            let seed = self.seed;
            match (self.layer, self.place) {
                (0, Place::Hall) => hall::paint_far(&mut self.far, seed, st),
                (0, Place::Shafts) => shafts::paint_far(&mut self.far, seed, st),
                (0, Place::Furnaces) => furnace::paint_far(&mut self.far, seed, st),
                (0, Place::Casting) => casting::paint_far(&mut self.far, seed, st),
                (0, Place::Pit) => super::pit::paint_far(&mut self.far, seed, st),
                (0, Place::Drawing) => drawing::paint_far(&mut self.far, seed, st),
                (0, Place::Tower) => paint_far(&mut self.far, seed, st),
                (1, Place::Hall) => hall::paint_back(&mut self.back, &mut self.light, seed, st),
                (1, Place::Shafts) => shafts::paint_back(&mut self.back, seed, st),
                (1, Place::Furnaces) => furnace::paint_back(&mut self.back, seed, st),
                (1, Place::Casting) => casting::paint_back(&mut self.back, seed, st),
                (1, Place::Pit) => super::pit::paint_back(&mut self.back, seed, st),
                (1, Place::Drawing) => {
                    drawing::paint_back(&mut self.back, &mut self.light, seed, st)
                }
                (1, Place::Tower) => {
                    paint_back(&mut self.back, &mut self.light, &self.windows, seed, st)
                }
                (2, _) => paint_play(&mut self.play, &self.level, seed, st),
                _ => {
                    if st.take() {
                        self.props = Some(paint_atlas());
                    }
                }
            }
            if !self.steps.finished() {
                return false;
            }
            if self.layer == 1 && matches!(self.place, Place::Hall | Place::Drawing) {
                self.light = Canvas::new(1, 1); //* only lit the wall
            }
            self.layer += 1;
            self.steps = Steps::all();
            //* Out of time between two layers: the next starts next time.
            if until.is_some_and(|t| instant::Instant::now() >= t) && self.layer < 4 {
                return false;
            }
        }
        true
    }

    pub fn finish(mut self) -> Painted {
        while !self.step(None) {}
        let level = &self.level;
        let chain_tops = level
            .entities
            .iter()
            .filter(|e| e.identifier == "Anchor")
            .map(|e| Vec2::new(e.px[0], e.px[1]))
            .map(|a| (a, chain_top(level, a)))
            .collect();

        let shrines = level
            .entities
            .iter()
            .filter(|e| e.identifier == "Bell")
            .map(|e| Vec2::new(e.px[0], floor_below(level, Vec2::new(e.px[0], e.px[1]))))
            .collect();

        Painted {
            level_w: (level.cols as i32 * TILE) as f32,
            level_h: (level.rows as i32 * TILE) as f32,
            chain_tops,
            shrines,
            shafts: self.place == Place::Shafts,
            great_bell: level.look() == "Floor5_CastingFloor",
            pools: pools(level),
            far: self.far,
            back: self.back,
            light: self.light,
            play: self.play,
            props: self.props.unwrap_or_else(paint_atlas),
        }
    }
}

impl WorldArt {
    //? Queue a painted floor's textures.
    pub fn upload(p: Painted, ctx: &mut Context<JourneyAction>) -> Self {
        let mut dark = p.props.px.clone();
        for px in dark.as_chunks_mut::<4>().0 {
            for (v, k) in px.iter_mut().zip([0.17, 0.14, 0.16]) {
                *v = (f32::from(*v) * k) as u8;
            }
        }
        let far = upload(p.far, FAR_PARALLAX, false, "world far", ctx);
        let back = upload(p.back, BACK_PARALLAX, false, "world back", ctx);
        let behind = ctx.create_texture_rgba(p.props.w, p.props.h, dark, "world behind");
        let layers = vec![
            far,
            back,
            upload(p.play, 1.0, false, "world play", ctx),
            upload(p.light, BACK_PARALLAX, true, "world light", ctx),
        ];
        let mut bell = Canvas::new(BELL.w as u32, (BELL.h + YOKE.h) as u32);
        let mut copy = |from: Rect, to: Vec2| {
            for y in 0..from.h as i32 {
                for x in 0..from.w as i32 {
                    if let Some((col, a)) = p.props.get(from.x as i32 + x, from.y as i32 + y)
                        && a > 0.0
                    {
                        bell.set(to.x as i32 + x, to.y as i32 + y, col, 1.0);
                    }
                }
            }
        };
        copy(YOKE, Vec2::new((BELL.w - YOKE.w) / 2.0, 0.0));
        copy(BELL, Vec2::new(0.0, YOKE.h - 2.0));
        let texture = ctx.create_texture_rgba(p.props.w, p.props.h, p.props.px, "world props");
        Self {
            layers,
            atlas: Atlas {
                texture,
                bell,
                behind,
            },
            level_w: p.level_w,
            level_h: p.level_h,
            chain_tops: p.chain_tops,
            shrines: p.shrines,
            shafts: p.shafts,
            great_bell: p.great_bell,
            pools: p.pools,
        }
    }

    //? World y of the bolt an anchor's chain hangs from.
    pub fn chain_top(&self, i: usize, top: f32) -> Option<f32> {
        self.chain_tops.get(i).map(|(_, t)| top + t)
    }

    pub fn level_size(&self) -> Vec2 {
        Vec2::new(self.level_w, self.level_h)
    }

    pub fn draw(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        let rel = Vec2::new(s.camera.x, s.camera.y - s.top);
        for (n, layer) in self.layers.iter().enumerate() {
            //* Between the back wall and the floors she walks.
            if n == 2 && self.shafts {
                self.draw_going_down(ctx, s);
            }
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
        if let Some((e, w)) = s.wader {
            super::wader::draw(ctx, e, w, s.time, self);
        }
        self.draw_pools(ctx, s);
        if self.great_bell {
            self.draw_great_bell(ctx, s);
        }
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

    //? A dent in the lip of the bell in a shrine's frame, as far down as `shown` of it shows.
    fn dent(&self, ctx: &mut Context<JourneyAction>, pos: Vec2, shown: f32) {
        for (x, y, w, dark) in DENT {
            if y < shown {
                let col = if dark {
                    rgb(46, 28, 20)
                } else {
                    rgb(250, 214, 150)
                };
                ctx.draw_rect_layer(
                    RenderLayer::Background,
                    pos + Vec2::new(x, y),
                    Vec2::new(w, 1.0),
                    super::canvas::linear(col, 1.0),
                );
            }
        }
    }

    pub fn glow(
        &self,
        ctx: &mut Context<JourneyAction>,
        center: Vec2,
        radius: f32,
        color: [f32; 4],
    ) {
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

    //? The stolen bells, going down the shafts behind her on endless chains.
    fn draw_going_down(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        const APART: f32 = 372.0;
        const GAP: f32 = 168.0;
        const SPEED: f32 = 15.0;
        let f = 1.0 - BACK_PARALLAX;
        let off = Vec2::new(s.camera.x * f, s.top + (s.camera.y - s.top) * f);
        let first = ((s.camera.x - off.x - 40.0) / APART).floor() as i32;
        let picture = |ctx: &mut Context<JourneyAction>, at: Vec2, rect: Rect| {
            ctx.draw_sprite_from_sheet_layer(
                RenderLayer::Background,
                at.round(),
                Vec2::new(rect.w, rect.h),
                [1.0; 4],
                rect,
                false,
                self.atlas.behind,
            );
        };
        for i in first..=first + (s.screen.x / APART) as i32 + 2 {
            let x = off.x + (i as f32 + 0.28 + 0.3 * rand01(i, 3, 61)) * APART;
            if i < 0 || x > s.camera.x + s.screen.x + 30.0 {
                continue;
            }
            let run = off.y + s.time * SPEED + rand01(i, 1, 61) * GAP;
            let links = (run - s.camera.y).rem_euclid(CHAIN.h);
            let mut y = s.camera.y + links - CHAIN.h;
            while y < s.camera.y + s.screen.y {
                picture(ctx, Vec2::new(x - CHAIN.w * 0.5, y), CHAIN);
                y += CHAIN.h;
            }
            let mut y = s.camera.y + (run - s.camera.y).rem_euclid(GAP) - GAP;
            while y < s.camera.y + s.screen.y {
                let at = Vec2::new(x - BELL.w * 0.5, y);
                let yoke = Vec2::new(x - YOKE.w * 0.5, y - YOKE.h + 2.0);
                picture(ctx, yoke, YOKE);
                picture(ctx, at, BELL);
                y += GAP;
            }
        }
    }

    //? The molten metal's surface, alive: it heaves in lumps a pixel or two at a time, slag
    //? rides on it in plates, and bubbles swell up, burst and throw beads.
    fn draw_pools(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        const STEP: f32 = 2.0;
        //* A bubble's place along the pool, and how long one takes from start to start.
        const ROOM: f32 = 34.0;
        let standing = self
            .pools
            .iter()
            .map(|&(left, right, y)| (left, right, (s.top + y).round(), 18.0, y as i32));
        //* A shallow one just starting to fill heaves less.
        let poured = s.channels.iter().map(|c| {
            let place = 7000 + c.seed as i32 * 31;
            (
                c.left,
                c.right,
                c.surface.round(),
                c.bottom - c.surface.round(),
                place,
            )
        });
        for (left, right, y, depth, place) in standing.chain(poured) {
            if y < s.camera.y - 20.0 || y > s.camera.y + s.screen.y + 120.0 {
                continue;
            }
            let from = left.max((s.camera.x / STEP).floor() * STEP - 16.0);
            let to = right.min(s.camera.x + s.screen.x + 16.0);
            if to <= from {
                continue;
            }
            //? The bubbles in reach: middle, how far up, how wide.
            let first = ((from - left) / ROOM).floor() as i32 - 1;
            let last = ((to - left) / ROOM).ceil() as i32 + 1;
            let calm = (depth / 18.0).clamp(0.0, 1.0);
            let bubbles: Vec<(f32, f32, f32, i32)> = (first..=last)
                .map(|k| {
                    let takes = 2.2 + 3.4 * rand01(k, place, 301);
                    let clock = s.time / takes + rand01(k, place, 302);
                    let round = clock.floor() as i32;
                    let x = left + (k as f32 + 0.1 + 0.8 * rand01(k, round, 303)) * ROOM;
                    let big = 4.0 + 7.0 * rand01(k, round, 304).powi(2);
                    (x, clock.fract(), big, k * 97 + round)
                })
                .filter(|b| b.0 > left + 8.0 && b.0 < right - 8.0)
                .collect();
            let channel = usize::try_from(place - 7000)
                .ok()
                .and_then(|k| s.channels.iter().find(|c| c.seed * 31 == k));
            let lump = |x: f32| {
                let t = s.time;
                let slow = value_noise(x * 0.035 + t * 0.22, t * 0.31, 41) - 0.5;
                let quick = value_noise(x * 0.16 - t * 0.35, t * 0.8, 42) - 0.5;
                let mut up = slow * 11.0 + quick * 5.0;
                for &(bx, part, big, _) in &bubbles {
                    let d = (x - bx).abs();
                    if part < 0.72 {
                        //* Swelling: a dome that gets rounder as it grows.
                        let r = big * (part / 0.72).powf(0.7);
                        if d < r {
                            up += (r * r - d * d).sqrt() * 1.15;
                        }
                    } else if part < 0.86 {
                        //* Burst: a dent with a raised lip.
                        let t = (part - 0.72) / 0.14;
                        let lip = (d - big * 0.9).abs();
                        if d < big * 0.7 {
                            up -= 4.0 * (1.0 - t);
                        } else if lip < 2.5 {
                            up += 3.5 * (1.0 - t);
                        }
                    }
                }
                up *= calm;
                if let Some(c) = channel {
                    let d = (x - c.lands).abs();
                    if c.stirred {
                        //* Heaped under the stream, and rings going out from it.
                        up += 8.0 * (-(d / 13.0).powi(2)).exp();
                        up += 3.0 * (d * 0.22 - t * 13.0).sin() * (-d / 60.0).exp();
                    }
                    //* The wave's nose, rounded, while it is still running out.
                    let nose = ((c.reach - d) / crate::pour::NOSE).clamp(0.0, 1.0);
                    up -= (depth + 5.0) * (1.0 - (1.0 - (1.0 - nose).powi(2)).sqrt());
                }
                //* Waves lift whatever surface they are on.
                for w in s.waves {
                    if w.kind == surge::Kind::Wave && (w.base - y).abs() < 14.0 {
                        up += Surge::WAVE_HIGH * w.at(x);
                    }
                }
                //* It heaps up round who stands in it, most on the side he is going to.
                if let Some((e, w)) = s.wader
                    && (w.surface - y).abs() < 20.0
                {
                    let d = x - e.entity.position.x;
                    let push = (e.entity.velocity.x / 80.0).clamp(-1.0, 1.0);
                    up += 5.0 * (-(d / 34.0).powi(2)).exp();
                    up += 7.0 * push.abs() * (-((d - push * 30.0) / 15.0).powi(2)).exp();
                }
                up.round()
            };
            let rect =
                |ctx: &mut Context<JourneyAction>, x: f32, y: f32, w: f32, h: f32, c: Rgb| {
                    let col = super::canvas::linear(c, 1.0);
                    ctx.draw_rect_layer(RenderLayer::World, Vec2::new(x, y), Vec2::new(w, h), col);
                };
            let mut x = from;
            while x < to {
                let up = lump(x);
                let top = y + 5.0 * calm - up;
                let heat = fbm(x * 0.05 + s.time * 0.12, s.time * 0.2, 51, 2);
                //* Plates of slag, drifting.
                let slag = value_noise(x * 0.07 - s.time * 0.16, 3.0 + s.time * 0.05, 52) > 0.66;
                let deep = y + depth - top;
                if deep < 1.0 {
                    x += STEP;
                    continue;
                }
                let body = mix(rgb(198, 58, 14), rgb(255, 146, 44), heat);
                rect(ctx, x, top, STEP, deep, body);
                if slag {
                    rect(ctx, x, top, STEP, 3.0, rgb(58, 24, 22));
                    rect(ctx, x, top + 3.0, STEP, 1.0, rgb(150, 44, 16));
                } else {
                    rect(ctx, x, top, STEP, 1.0, rgb(255, 244, 190));
                    rect(ctx, x, top + 1.0, STEP, 2.0, rgb(255, 204, 96));
                    rect(
                        ctx,
                        x,
                        top + 3.0,
                        STEP,
                        2.0,
                        mix(body, rgb(255, 170, 60), 0.6),
                    );
                }
                x += STEP;
            }
            //? A channel is deep enough to see into: the metal turns over in slow folds, five
            //? heats of it, dulling towards the bottom.
            if channel.is_some() && depth > 8.0 {
                let heats = [
                    rgb(148, 34, 10),
                    rgb(186, 52, 12),
                    rgb(220, 82, 20),
                    rgb(246, 124, 36),
                    rgb(255, 172, 70),
                ];
                let tops: Vec<f32> = (0..((to - from) / STEP).ceil() as i32)
                    .map(|k| y + 5.0 * calm - lump(from + k as f32 * STEP))
                    .collect();
                //* Measured up from the bottom, so the folds do not slide as it fills.
                let bottom = y + depth;
                let mut up = STEP;
                while bottom - up > y - 20.0 {
                    let row = bottom - up;
                    let mut start = from;
                    let mut heat = None;
                    for (k, under) in tops.iter().enumerate() {
                        let x = from + k as f32 * STEP;
                        let now = (row >= *under + 4.0).then(|| {
                            let t = s.time;
                            let fold = value_noise(x * 0.02 + t * 0.12, up * 0.03 + t * 0.2, 54);
                            let warp = fold * 46.0;
                            let n = value_noise(
                                (x + warp) * 0.030 - t * 0.15,
                                (up * 1.9 + warp) * 0.034 - t * 0.35,
                                55,
                            );
                            let shade = n * 1.25 - 0.12 - 0.28 * ((row - *under) / 110.0);
                            (shade * 5.0).clamp(0.0, 4.0) as usize
                        });
                        if now != heat {
                            if let Some(h) = heat {
                                rect(ctx, start, row, x - start, STEP, heats[h]);
                            }
                            (start, heat) = (x, now);
                        }
                    }
                    if let Some(h) = heat {
                        rect(ctx, start, row, to - start, STEP, heats[h]);
                    }
                    up += STEP;
                }
            }
            for &(bx, part, big, n) in &bubbles {
                let there = |c: &&Channel| (bx - c.lands).abs() + 50.0 < c.reach && depth > 14.0;
                if channel.is_some() && channel.filter(there).is_none() {
                    continue;
                }
                if (0.2..0.72).contains(&part) && big > 6.0 {
                    //* A glint on the dome.
                    let r = big * (part / 0.72).powf(0.7);
                    let top = y + 5.0 - lump(bx);
                    rect(
                        ctx,
                        (bx - r * 0.45).round(),
                        top + r * 0.35,
                        2.0,
                        2.0,
                        rgb(255, 250, 220),
                    );
                } else if part >= 0.72 {
                    let t = (part - 0.72) * 4.0;
                    for k in 0..7 {
                        let side = (k as f32 - 3.0) / 3.0;
                        let up = (26.0 + 22.0 * rand01(n, k, 305)) * t - 62.0 * t * t;
                        if up > 0.0 {
                            let p = Vec2::new(bx + side * big * (0.6 + 2.2 * t), y - up).round();
                            rect(ctx, p.x, p.y, 2.0, 2.0, rgb(255, 190, 84));
                        }
                    }
                }
            }
            //? Its light on the air, thinning upward. A channel's is soft all
            //? round: between islands a column of light would stand there as a box.
            if let Some(c) = channel {
                let strong = 0.34 * calm;
                let mut x = left + 12.0;
                while x < right {
                    let lit = ((c.reach - (x - c.lands).abs()) / 60.0).clamp(0.0, 1.0);
                    if lit > 0.0 && x > from - 60.0 && x < to + 60.0 {
                        let flick = 0.8 + 0.4 * value_noise(x * 0.1, s.time * 1.4, 56);
                        let at = Vec2::new(x, y - 2.0);
                        self.glow(ctx, at, 58.0, [1.0, 0.36, 0.09, strong * lit * flick]);
                    }
                    x += 26.0;
                }
                continue;
            }
            let breathe = 0.85 + 0.15 * (s.time * 1.1 + left).sin();
            for k in 0..26 {
                let a = 0.26 * (1.0 - k as f32 / 26.0).powi(3) * breathe;
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    Vec2::new(from, y - (k + 1) as f32 * 5.0 + 4.0),
                    Vec2::new(to - from, 5.0),
                    [1.0, 0.30, 0.07, a],
                );
            }
        }
    }

    //? The bell turned by `angle` (its mouth to the right, positive): each pixel looked up in
    //? the upright picture, rows of one colour drawn as one.
    fn turned_bell(&self, ctx: &mut Context<JourneyAction>, centre: Vec2, angle: f32) {
        let (sin, cos) = angle.sin_cos();
        let at = centre.round();
        const R: i32 = 24;
        for y in -R..=R {
            let pixel = |x: i32| {
                let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let p = Vec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos) + BELL_MIDDLE;
                self.atlas
                    .bell
                    .get(p.x.floor() as i32, p.y.floor() as i32)
                    .filter(|(_, a)| *a > 0.0)
                    .map(|(col, _)| col)
            };
            let mut x = -R;
            while x <= R {
                let Some(col) = pixel(x) else {
                    x += 1;
                    continue;
                };
                let from = x;
                while x <= R && pixel(x) == Some(col) {
                    x += 1;
                }
                ctx.draw_rect_layer(
                    RenderLayer::World,
                    at + Vec2::new(from as f32, y as f32),
                    Vec2::new((x - from) as f32, 1.0),
                    super::canvas::linear(col, 1.0),
                );
            }
        }
    }

    fn draw_props(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        //? Hanging bells at grapple anchors: the chain from its bolt, and the bell on the end
        //? of it, turned as it swings.
        for (i, bell) in s.bells.iter().enumerate() {
            let t = bell.turned();
            let centre = bell.centre();
            let seen = centre.x > s.camera.x - 80.0
                && centre.x < s.camera.x + s.screen.x + 80.0
                && bell.bolt.y < s.camera.y + s.screen.y
                && centre.y > s.camera.y - 40.0;
            if !seen {
                continue;
            }
            let crown = centre - Vec2::new(t.sin(), t.cos()) * (BELL_MIDDLE.y - 1.0);
            let chain = crown - bell.bolt;
            let links = (chain.length() / CHAIN.h).ceil() as i32;
            for k in 0..=links {
                let at = crown - chain.normalize_or(Vec2::Y) * (k as f32 * CHAIN.h);
                if at.y > bell.bolt.y - CHAIN.h {
                    let corner = at - Vec2::new(CHAIN.w * 0.5, CHAIN.h);
                    self.sprite(ctx, corner.round(), CHAIN, [1.0; 4]);
                }
            }
            self.turned_bell(ctx, centre, t);
            if s.target == Some(i) {
                let pulse = 0.5 + 0.2 * (s.time * 6.0).sin();
                self.glow(
                    ctx,
                    centre,
                    22.0,
                    [TUNER_BLUE[0], TUNER_BLUE[1], TUNER_BLUE[2], pulse],
                );
            }
        }

        //? The tower's bell on its way into the metal, frame and all, on a chain.
        if let Some(o) = s.offering.filter(|o| !o.gone()) {
            let sway = (s.time * 0.9).sin() * 1.5 * (o.over / 40.0).clamp(0.0, 1.0);
            let foot = o.at + Vec2::new(sway, -o.over);
            let pos = Vec2::new(foot.x - SHRINE.w * 0.5, foot.y - SHRINE.h).round();
            let shown = (SHRINE.h + o.over.min(0.0)).round();
            if shown > 1.0 {
                let mut part = SHRINE;
                part.h = shown;
                self.sprite(ctx, pos, part, [1.0; 4]);
                self.dent(ctx, pos, shown);
            }
            let mut y = pos.y - CHAIN.h;
            while y > s.camera.y - CHAIN.h && y > o.at.y - 420.0 {
                if y + CHAIN.h < o.at.y {
                    let at = Vec2::new((foot.x - CHAIN.w * 0.5).round(), y);
                    self.sprite(ctx, at, CHAIN, [1.0; 4]);
                }
                y -= CHAIN.h;
            }
            if o.over < 26.0 {
                //* It takes the heat as it goes.
                let near = 1.0 - (o.over / 26.0).clamp(0.0, 1.0);
                self.glow(ctx, o.at, 56.0, [1.0, 0.5, 0.15, 0.5 * near]);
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
            if n == 0 && s.dented {
                self.dent(ctx, pos, SHRINE.h);
            }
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

    //? The great bell's own light, and the air over it: what it has burnt comes down as ash.
    fn draw_great_bell(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        let lit = 1.0 - s.hush;
        for (at, r, a) in casting::glows(s.time) {
            let at = at + Vec2::new(0.0, s.top);
            let d = at - s.camera;
            if d.x > -r && d.y > -r && d.x < s.screen.x + r && d.y < s.screen.y + r {
                self.glow(ctx, at, r, [1.0, 0.62, 0.22, a * lit]);
            }
        }
        let (w, h) = (s.screen.x, s.screen.y);
        for i in 0..70 {
            let near = rand01(i, 9, 17);
            let drift = s.camera * (0.6 + 0.5 * near);
            let sway = (s.time * (0.5 + near) + i as f32 * 1.7).sin() * 9.0;
            let x = (rand01(i, 1, 17) * w + sway - drift.x).rem_euclid(w);
            let y = (rand01(i, 2, 17) * h + s.time * (9.0 + 16.0 * near) - drift.y).rem_euclid(h);
            let size = if near > 0.72 { 2.0 } else { 1.0 };
            let grey = 0.22 + 0.34 * near;
            ctx.draw_rect_layer(
                RenderLayer::Effects,
                s.camera + Vec2::new(x.round(), y.round()),
                Vec2::new(size, 1.0),
                [
                    grey,
                    grey,
                    grey * 1.04,
                    (0.35 + 0.35 * near) * (0.25 + 0.75 * lit),
                ],
            );
        }
    }

    fn draw_particles(&self, ctx: &mut Context<JourneyAction>, s: &DrawState) {
        //? Particles live in a screen-sized tile that scrolls at half the camera's speed.
        let (w, h) = (s.screen.x, s.screen.y);
        let drift = s.camera * 0.5;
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
        let embers = 12 + (s.embers * 40.0) as i32;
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

pub(crate) fn bayer(x: i32, y: i32) -> f32 {
    (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0
}

//? Pick a colour from a ramp, dithering between neighbouring steps.
pub(crate) fn ramp(colors: &[Rgb], t: f32, x: i32, y: i32) -> Rgb {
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

fn paint_far(c: &mut Canvas, seed: u32, st: &mut Steps) {
    let (w, h) = (c.w, c.h);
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
        if !st.take() {
            continue;
        }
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
    paint_deep(c, s.wrapping_add(40), st);
    //? Early stars, high up.
    for i in 0..50 {
        if !st.take() {
            continue;
        }
        let x = (rand01(i, 0, s.wrapping_add(3)) * w as f32) as i32;
        let y = (rand01(i, 1, s.wrapping_add(3)) * 64.0) as i32;
        if !cloud(x, y) {
            c.set(x, y, rgb(226, 220, 255), 1.0);
            if rand01(i, 2, s) < 0.2 {
                c.set(x + 1, y, rgb(140, 130, 190), 1.0);
            }
        }
    }
}

//? The air below the city, from the dusk mist at its feet to the glow of the foundry.
const DEEP_AIR: [Rgb; 7] = [
    rgb(168, 92, 90),
    rgb(132, 72, 92),
    rgb(98, 58, 90),
    rgb(76, 48, 76),
    rgb(84, 46, 58),
    rgb(116, 54, 42),
    rgb(166, 76, 38),
];

//? Below the city, what the lower windows see on the way down. The windows are narrow, so
//? it is all big plain shapes: the city's feet lost in mist, wooded ridges one behind
//? another, an aqueduct, then the foundry's chimneys and its runs of molten metal.
fn paint_deep(c: &mut Canvas, s: u32, st: &mut Steps) {
    let (w, h) = (c.w as i32, c.h as i32);
    let air = |x: i32, y: i32| {
        let t = (y - HORIZON) as f32 / (h - HORIZON).max(1) as f32;
        let mist = fbm(x as f32 * 0.008, y as f32 * 0.03, s, 3) - 0.5;
        ramp(&DEEP_AIR, t + mist * 0.12, x, y)
    };
    for y in HORIZON..h {
        if !st.take() {
            continue;
        }
        for x in 0..w {
            let t = ((y - HORIZON) as f32 / 42.0).min(1.0);
            let city = c.get(x, y).map_or(CITY_BODY, |(col, _)| col);
            c.set(x, y, mix(city, air(x, y), t * t * (3.0 - 2.0 * t)), 1.0);
        }
    }

    //? A ridge: `near` is how dark it stands against the air; its foot goes into mist.
    let ridge = |c: &mut Canvas,
                 st: &mut Steps,
                 base: i32,
                 rise: f32,
                 near: f32,
                 trees: bool,
                 seed: u32| {
        for x in 0..w {
            if !st.take() {
                continue;
            }
            let line = fbm(x as f32 * 0.011, 2.0, seed, 3);
            let mut top = base - (line * rise) as i32;
            if trees {
                //? Firs: points of different heights along the crest.
                let (tree, lx) = (x.div_euclid(6), x.rem_euclid(6));
                let tall = 3.0 + 6.0 * rand01(tree, 1, seed);
                top -= (tall * (1.0 - (lx as f32 - 2.5).abs() / 3.0)) as i32;
            }
            for y in top.max(0)..(base + 70).min(h) {
                let d = (y - top) as f32 / (base + 70 - top) as f32;
                let body = mix(air(x, y), rgb(24, 18, 30), near * (1.0 - d * d));
                let col = if y == top {
                    mix(body, DEEP_AIR[0], 0.18)
                } else {
                    body
                };
                c.set(x, y, col, 1.0);
            }
        }
    };
    ridge(c, st, 238, 52.0, 0.28, false, s + 10);
    ridge(c, st, 272, 56.0, 0.48, false, s + 11);
    ridge(c, st, 318, 60.0, 0.72, true, s + 12);

    //? The aqueduct across the valley: small arches, so a window shows more than one.
    let (deck, span, pier) = (350, 20, 4);
    for y in deck..(deck + 58).min(h) {
        if !st.take() {
            continue;
        }
        for x in 0..w {
            let (d, lx) = (y - deck, x.rem_euclid(span));
            let half = (span - pier) as f32 / 2.0;
            let off = (lx as f32 + 0.5 - pier as f32 - half) / half;
            let crown = 7.0 + half * (1.0 - (1.0 - off * off).max(0.0).sqrt());
            if lx >= pier && d as f32 > crown {
                continue;
            }
            let stone = if d == 0 {
                rgb(150, 96, 92)
            } else {
                rgb(50, 34, 48)
            };
            let fade = 0.08 + 0.92 * (d as f32 / 58.0).powi(2);
            c.set(x, y, mix(stone, air(x, y), fade), 1.0);
        }
    }
    ridge(c, st, 432, 54.0, 0.4, true, s + 13);

    //? The foundry's chimneys: thin, tapering, a lit mouth, smoke leaning one way.
    for i in 0..w / 24 + 1 {
        if !st.take() {
            continue;
        }
        let r = |k: i32| rand01(i, k, s + 20);
        let x0 = i * 24 + (r(0) * 12.0) as i32;
        let (base, tall) = (548, 46 + (r(1) * 52.0) as i32);
        let top = base - tall;
        for d in 0..64 {
            let spread = 1.5 + d as f32 * 0.16;
            let lean = d as f32 * 0.45 + (d as f32 * 0.1 + r(2) * 6.0).sin() * 2.0;
            for dx in -(spread as i32)..=spread as i32 {
                let (x, y) = (x0 + dx + lean as i32, top - 2 - d);
                let edge = 1.0 - (dx as f32 / (spread + 1.0)).abs();
                if edge * (1.0 - d as f32 / 64.0) > 0.15 + bayer(x, y) * 0.5 {
                    c.blend(x, y, rgb(56, 36, 44), 0.6);
                }
            }
        }
        for y in top..base.min(h) {
            let hw = 1 + (y - top) / 34;
            for x in x0 - hw..=x0 + hw {
                let col = mix(rgb(36, 22, 28), air(x, y), 0.2);
                c.set(x, y, col, 1.0);
            }
        }
        c.fill_rect(x0 - 1, top - 1, 3, 2, MOLTEN, 1.0);
    }
    ridge(c, st, 560, 40.0, 0.8, false, s + 14);

    //? The runs: molten metal winding between banks of slag.
    for (n, base) in [(0, 612), (1, 650), (2, 704)] {
        let wide = 3.5 + n as f32 * 2.5;
        for x in 0..w {
            if !st.take() {
                continue;
            }
            let xf = x as f32;
            let mid = base as f32 + (xf * 0.018 + n as f32 * 2.1).sin() * 7.0;
            for y in (base - 34).max(0)..(base + 60).min(h) {
                let d = (y as f32 - mid).abs();
                if d < wide {
                    let crust = fbm(xf * 0.07, y as f32 * 0.3, s + 30 + n, 3);
                    let hot = mix(rgb(255, 224, 140), rgb(236, 104, 34), d / wide);
                    c.set(x, y, if crust > 0.62 { rgb(150, 52, 24) } else { hot }, 1.0);
                } else {
                    let near = 1.0 - (d - wide) / 30.0;
                    if near > bayer(x, y) {
                        let slag = fbm(xf * 0.1, y as f32 * 0.16, s + 35, 3);
                        c.set(
                            x,
                            y,
                            mix(rgb(28, 15, 15), rgb(150, 62, 28), near * slag),
                            1.0,
                        );
                    }
                }
            }
        }
    }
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
    //* Down the shaft, looking out below the city (paint_deep): no daylight comes in.
    deep: bool,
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

//? A crack: a wandering line down the stone, dark with a lit edge, sometimes forking.
fn crack(c: &mut Canvas, mut x: f32, mut y: f32, len: i32, seed: u32, depth: u32) {
    let mut dir = (rand01(x as i32, y as i32, seed) - 0.5) * 1.2;
    for i in 0..len {
        let (xi, yi) = (x.round() as i32, y.round() as i32);
        let Some((col, a)) = c.get(xi, yi) else {
            return;
        };
        if a == 0.0 {
            return;
        }
        c.set(xi, yi, scale(col, 0.55), 1.0);
        if let Some((side, sa)) = c.get(xi + 1, yi)
            && sa > 0.0
        {
            c.set(xi + 1, yi, scale(side, 1.1), 1.0);
        }
        dir += (rand01(i, seed as i32, seed + 3) - 0.5) * 0.5;
        dir = dir.clamp(-0.9, 0.9);
        x += dir.sin();
        y += dir.cos().max(0.5);
        if depth < 1 && rand01(i, seed as i32, seed + 9) < 0.03 {
            crack(
                c,
                x,
                y,
                len / 3,
                seed.wrapping_mul(31).wrapping_add(i as u32),
                depth + 1,
            );
        }
    }
}

//? Age on the back wall: soot over and under the windows, damp, chipped blocks and cracks.
fn weather_back(c: &mut Canvas, windows: &[Window], s: u32, st: &mut Steps) {
    let (w, h) = (c.w as i32, c.h as i32);
    for y in 0..h {
        if !st.take() {
            continue;
        }
        for x in 0..w {
            let Some((col, a)) = c.get(x, y) else {
                continue;
            };
            if a == 0.0 {
                continue;
            }
            let mut col = col;
            //? Damp: dark, slightly green patches, thicker low down.
            let damp = fbm(x as f32 * 0.02, y as f32 * 0.03, s + 21, 4);
            let low = y as f32 / h as f32;
            if damp > 0.66 - 0.08 * low {
                col = mix(
                    col,
                    scale(rgb(44, 52, 40), 0.6),
                    ((damp - 0.6) * 3.0).min(0.45),
                );
            }
            //? Chipped blocks: a block's face broken back, in shadow.
            let row = y.div_euclid(16);
            let off = if row % 2 == 0 { 0 } else { 16 };
            let block = (x + off).div_euclid(32);
            if rand01(block, row, s + 31) < 0.02 {
                //? Its face spalled off: set back, shadowed under the block above.
                let (ix, iy) = ((x + off).rem_euclid(32), y.rem_euclid(16));
                if ix > 1 && iy > 0 {
                    col = scale(col, if iy <= 3 { 0.55 } else { 0.8 });
                }
            }
            c.set(x, y, col, 1.0);
        }
    }
    //? Soot: streaks down from the sills, a stain over the arches.
    for win in windows.iter().filter(|w| !w.deep) {
        if !st.take() {
            continue;
        }
        for x in win.x - 4..win.x + win.w + 4 {
            let streak = 0.5 + 0.5 * value_noise(x as f32 * 0.4, 0.0, s + 41);
            for d in 0..46 {
                let y = win.y + win.h + 2 + d;
                if let Some((col, a)) = c.get(x, y)
                    && a > 0.0
                {
                    let k = 1.0 - 0.35 * streak * (1.0 - d as f32 / 46.0);
                    c.set(x, y, scale(col, k), 1.0);
                }
            }
            for d in 0..22 {
                let y = win.y - 2 - d;
                if let Some((col, a)) = c.get(x, y)
                    && a > 0.0
                {
                    c.set(x, y, scale(col, 1.0 - 0.3 * (1.0 - d as f32 / 22.0)), 1.0);
                }
            }
        }
    }
    //? Cracks, spread over the wall.
    let n = (w * h / 40000).max(3);
    for i in 0..n {
        if !st.take() {
            continue;
        }
        let x = rand01(i, 1, s + 51) * w as f32;
        let y = rand01(i, 2, s + 51) * h as f32;
        let len = 10 + (rand01(i, 3, s + 51) * 30.0) as i32;
        crack(c, x, y, len, s.wrapping_add(i as u32 * 7), 0);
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
            deep: false,
        });
        bay += 1;
    }
    //? Lower down, the same windows look out below the city, clear of the great bells' beams.
    let open = out.len();
    //? The last row clears the floor of the lowest hall.
    let mut rows = vec![400];
    if h > 1400 {
        rows.extend([1000, h as i32 - 272]);
    }
    for y in rows {
        for i in 0..open {
            out.push(Window {
                y,
                deep: true,
                ..out[i]
            });
        }
    }
    out
}

//* `light` is the layer's light: windows' shafts and the glow from below.
fn paint_back(c: &mut Canvas, light: &mut Canvas, windows: &[Window], seed: u32, st: &mut Steps) {
    let (w, h) = (c.w, c.h);
    let s = seed.wrapping_add(2);
    for y in 0..h as i32 {
        if !st.take() {
            continue;
        }
        let depth = y as f32 / h as f32;
        for x in 0..w as i32 {
            let window = windows.iter().find_map(|win| win.pixel(x, y));
            let window = match window {
                Some(WindowPixel::Open) => continue, //* open to the outside
                other => other,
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

    weather_back(c, windows, s, st);
    //? Chains hanging from the top are not painted: they move (hangings.rs).

    //? Great bells on heavy beams across the shaft.
    for (beam_y, count) in [(232, 3), (820, 2)] {
        if beam_y + 12 >= h as i32 {
            continue;
        }
        for x in 0..w as i32 {
            if !st.take() {
                continue;
            }
            for dy in 0..9 {
                let k = if dy >= 7 { 0.4 } else { 0.62 };
                let grain = value_noise(x as f32 * 0.4, (beam_y + dy) as f32 * 2.0, s) * 0.15;
                let wood = scale(TIMBER_DARK, k * (0.7 + grain));
                c.set(x, beam_y + dy, mix(wood, BACK_FOG, 0.35), 1.0);
            }
        }
        for n in 0..count {
            if !st.take() {
                continue;
            }
            let bx = ((n as f32 + 0.5) / count as f32 * w as f32) as i32
                + (rand01(n, beam_y, s) * 60.0 - 30.0) as i32;
            let bw = 58 + (rand01(n, 1, s) * 26.0) as i32;
            let bh = (bw as f32 * 1.1) as i32;
            //? Yoke and straps.
            c.fill_rect(bx - 6, beam_y + 10, 12, 8, scale(IRON, 0.9), 1.0);
            paint_bell(c, bx - bw / 2, beam_y + 18, bw, bh, 0.42);
        }
    }

    //? Light: shafts from each window falling down-right, and the glow from below.
    for win in windows.iter().filter(|w| !w.deep) {
        let len = 420.0;
        for dy in 0..len as i32 {
            let y = win.y + win.h + dy;
            if y >= h as i32 {
                break;
            }
            if !st.take() {
                continue;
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
        if !st.take() {
            continue;
        }
        let t = (y as f32 / h as f32 - 0.7) / 0.3;
        let a = t * t * 0.10;
        for x in 0..w as i32 {
            let prev = light.get(x, y).map(|(_, a)| a).unwrap_or(0.0);
            if prev < a {
                light.set(x, y, WARM_GLOW, a);
            }
        }
    }
}

pub(crate) const BRONZE_RAMP: [Rgb; 6] = [
    rgb(30, 18, 12),
    rgb(70, 44, 24),
    rgb(122, 82, 42),
    rgb(178, 126, 66),
    rgb(228, 176, 102),
    rgb(252, 228, 162),
];
pub(crate) const BELL_OUTLINE: Rgb = rgb(22, 13, 9);

//? A bell in pixel art: canon loop, shoulder, waist, sound bow and lip, lit from the
//? left with a warm bounce on the right, an inscription band, a dark outline.
pub(crate) fn paint_bell(c: &mut Canvas, ox: i32, oy: i32, w: i32, h: i32, brightness: f32) {
    paint_bell_with(c, (ox, oy, w, h), brightness, |_, x, y| {
        let green = value_noise(x as f32 * 0.4, y as f32 * 0.12, 77) > 0.76;
        ((x - ox) % 3 == 0, green)
    });
}

//? The same bell with its own inscription and green: `marks` is asked how far across the bell
//? a pixel is (-1 to 1) and where, and says whether a letter and whether patina is there.
pub(crate) fn paint_bell_with(
    c: &mut Canvas,
    (ox, oy, w, h): (i32, i32, i32, i32),
    brightness: f32,
    marks: impl Fn(f32, i32, i32) -> (bool, bool),
) {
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
            let (letter, green) = marks(sx, x, y);
            //? Inscription band: two rule lines and a row of raised letters.
            if (t - 0.16).abs() < 0.02 || (t - 0.27).abs() < 0.02 {
                l -= 0.18;
            } else if (t - 0.215).abs() < 0.03 && letter {
                l += 0.24;
            }
            let mut col = ramp(&BRONZE_RAMP, l * brightness, x, y);
            if green {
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

fn stone_pattern(x: i32, y: i32, s: u32, tone: &Tone) -> Rgb {
    let row = y.div_euclid(12);
    let off = if row % 2 == 0 { 0 } else { 12 };
    let in_x = (x + off).rem_euclid(24);
    let in_y = y.rem_euclid(12);
    if in_x == 0 || in_y == 0 {
        return scale(tone.mortar, 0.9 + 0.2 * rand01(x, y, s));
    }
    let block = (x + off).div_euclid(24);
    let k = 0.80 + 0.32 * rand01(block, row, s);
    let grain = fbm(x as f32 * 0.22, y as f32 * 0.22, s, 3) * 0.24 - 0.12;
    let mut c = scale(tone.stone, k + grain);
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

fn brick_pattern(x: i32, y: i32, s: u32, tone: &Tone) -> Rgb {
    let row = y.div_euclid(5);
    let off = if row % 2 == 0 { 0 } else { 5 };
    let in_x = (x + off).rem_euclid(10);
    let in_y = y.rem_euclid(5);
    if in_x == 0 || in_y == 0 {
        return BRICK_MORTAR;
    }
    let k = 0.78 + 0.36 * rand01((x + off).div_euclid(10), row, s);
    let mut c = scale(
        tone.brick,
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

//* `c` is level-sized: `level.cols` by `level.rows` tiles.
fn paint_play(c: &mut Canvas, level: &LdtkLevel, seed: u32, st: &mut Steps) {
    let (w, h) = (c.w, c.h);
    let s = seed.wrapping_add(3);
    let tone = tone_of(level);

    //? The great bell, and the scaffolding up against it, behind everything she touches.
    if level.look() == "Floor5_CastingFloor" {
        for y in 0..h as i32 {
            if !st.take() {
                continue;
            }
            for x in 0..w as i32 {
                let Some(bell) = casting::bell(x, y, s) else {
                    continue;
                };
                let pole = casting::scaffold(x, y, s);
                let col = pole.unwrap_or(bell);
                c.set(x, y, col, 1.0);
            }
        }
    }

    for cy in 0..level.rows as i32 {
        if !st.take() {
            continue;
        }
        for cx in 0..level.cols as i32 {
            match material(level, cx, cy) {
                Some(m @ (Material::Stone | Material::Brick | Material::Bronze)) => {
                    paint_solid_cell(c, level, cx, cy, m, s)
                }
                Some(Material::Timber) => paint_timber_cell(c, level, cx, cy, s),
                Some(Material::Molten) => paint_molten_cell(c, level, cx, cy, s),
                None => {
                    if opaque(level, cx, cy + 1) {
                        paint_debris(c, cx, cy, s, tone);
                        if tone.place == Place::Casting {
                            for x in cx * TILE..(cx + 1) * TILE {
                                let deep = casting::drift(x, s.wrapping_add(cy as u32));
                                //* It runs out in a slope towards a ledge; a wall it banks up on.
                                let ledge = |way: i32| {
                                    (1..=casting::SPILL).find(|k| {
                                        let c = (x + way * k).div_euclid(TILE);
                                        !opaque(level, c, cy) && !opaque(level, c, cy + 1)
                                    })
                                };
                                let walled = |way: i32, far: i32| {
                                    (1..far)
                                        .any(|k| opaque(level, (x + way * k).div_euclid(TILE), cy))
                                };
                                let left = [-1, 1]
                                    .into_iter()
                                    .filter_map(|w| ledge(w).filter(|k| !walled(w, *k)))
                                    .min()
                                    .unwrap_or(casting::SPILL);
                                let deep = deep * casting::spill(left);
                                for up in 0..deep as i32 {
                                    let col = casting::ash(x, up, deep, s);
                                    c.set(x, (cy + 1) * TILE - 1 - up, col, 1.0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    //? Age on the walls and floors: cracks wandering through the stone and brick.
    let stone_cells: Vec<(i32, i32)> = (0..level.rows as i32)
        .flat_map(|cy| (0..level.cols as i32).map(move |cx| (cx, cy)))
        .filter(|&(cx, cy)| {
            matches!(
                material(level, cx, cy),
                Some(Material::Stone | Material::Brick)
            ) && opaque(level, cx, cy - 1) != opaque(level, cx, cy + 1)
                || matches!(
                    material(level, cx, cy),
                    Some(Material::Stone | Material::Brick)
                ) && rand01(cx, cy, s + 61) < 0.05
        })
        .collect();
    for (i, &(cx, cy)) in stone_cells.iter().enumerate() {
        if rand01(cx, cy, s + 62) > 0.12 || !st.take() {
            continue;
        }
        let x = (cx * TILE) as f32 + rand01(i as i32, 1, s + 63) * TILE as f32;
        let y = (cy * TILE) as f32 + rand01(i as i32, 2, s + 63) * 4.0;
        let len = 8 + (rand01(i as i32, 3, s + 63) * 26.0) as i32;
        crack(c, x, y, len, s.wrapping_add(i as u32 * 13), 1);
    }

    if level.look() == "Floor5_CastingFloor" {
        //? Piles in the corners, where a floor meets a wall, and not down in the pits.
        for cy in 12..level.rows as i32 - 2 {
            if !st.take() {
                continue;
            }
            for cx in 2..level.cols as i32 - 2 {
                let floor = |k: i32| {
                    let under = material(level, cx + k, cy + 1);
                    !opaque(level, cx + k, cy)
                        && under.is_some_and(|m| !matches!(m, Material::Molten | Material::Timber))
                };
                for way in [1, -1] {
                    let wall = (0..3).all(|k| opaque(level, cx - way, cy - k));
                    let pit = material(level, cx, cy) == Some(Material::Molten);
                    let room = !pit && (0..5).all(|k| floor(k * way));
                    if wall && room {
                        let face = if way > 0 { cx * TILE } else { (cx + 1) * TILE };
                        casting::pile(c, face, way, (cy + 1) * TILE, s);
                    }
                }
            }
        }
        if st.take() {
            casting::paint_post(c, 27 * TILE, 126 * TILE);
        }
    }
    //? Columns (decor) first: they stand behind the bells.
    for e in level.entities.iter().filter(|e| e.identifier == "Column") {
        if !st.take() {
            continue;
        }
        paint_column(c, level, e.px[0] as i32, e.px[1] as i32, s);
    }
    //? The hall's tools, and the rails and handrails along its floors.
    for e in &level.entities {
        if !st.take() {
            continue;
        }
        let x = e.px[0] as i32;
        let cy = (e.px[1] as i32 - 1).div_euclid(TILE) + 1;
        match e.identifier.as_str() {
            "Lathe" => hall::paint_lathe(c, x, cy * TILE),
            "Cart" => {
                let walkable = |cx: &i32| opaque(level, *cx, cy) && !opaque(level, *cx, cy - 1);
                let here = x.div_euclid(TILE);
                let left = (0..here).rev().take_while(walkable);
                for cx in left.chain((here..level.cols as i32).take_while(walkable)) {
                    hall::paint_rail(c, cx * TILE, cy * TILE);
                }
                hall::paint_cart(c, x, cy * TILE);
            }
            _ => {}
        }
    }
    if tone.place == Place::Drawing {
        let mut hooks: Vec<(i32, i32)> = level
            .entities
            .iter()
            .filter(|e| e.identifier == "Anchor")
            .map(|e| (e.px[0] as i32, e.px[1] as i32))
            .collect();
        hooks.sort_unstable();
        let size = (level.cols as i32, level.rows as i32);
        drawing::paint_measures(c, size, &hooks, |x, y| opaque(level, x, y), st);
    }
    if tone.place == Place::Hall {
        for cy in 1..level.rows as i32 {
            if !st.take() {
                continue;
            }
            for cx in 0..level.cols as i32 {
                if material(level, cx, cy) == Some(Material::Bronze) && !opaque(level, cx, cy - 1) {
                    hall::paint_handrail(c, cx * TILE, cy * TILE);
                }
            }
        }
    }
    //? Great bells are not painted: they hang live, so they can be cut down (hanging_bell.rs).

    //? Contact shadows: air next to a surface darkens, so ledges stand off the wall behind.
    for y in 0..h as i32 {
        if !st.take() {
            continue;
        }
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
        if !st.take() {
            continue;
        }
        let v = y as f32 / h as f32;
        let bright = 1.0 - 0.28 * v;
        let warm = v.powi(3) * tone.below_k;
        for x in 0..w as i32 {
            if let Some((col, a)) = c.get(x, y)
                && a > 0.0
            {
                //* On the casting floor the bell is the light.
                if tone.place == Place::Casting {
                    let mine = opaque(level, x.div_euclid(TILE), y.div_euclid(TILE));
                    if mine {
                        let k = casting::shine(x, y);
                        let warm = scale(rgb(255, 176, 84), k * (col[0] / 255.0) * 0.95);
                        c.set(x, y, add(scale(col, 0.80), warm), a);
                    }
                    continue;
                }
                let lit = add(
                    scale(col, bright),
                    scale(tone.below, warm * (col[0] / 255.0)),
                );
                c.set(x, y, lit, a);
            }
        }
    }
}

//? A column set back from the play plane: darker than anything she can touch, so it reads as
//? behind her. Capital, shaft, base, from the underside of whatever is over `placed` down to
//? the first solid cell, so it always carries something.
fn paint_column(c: &mut Canvas, level: &LdtkLevel, x: i32, placed: i32, s: u32) {
    let tone = tone_of(level);
    let top = column_top(level, x, placed);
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
                scale(tone.stone, k * back * if dx < 0 { 1.1 } else { 0.85 })
            } else {
                //? The shaft: drums of stone, lit from the left.
                let u = (dx + half) as f32 / (2 * half) as f32;
                let light = 1.05 - 0.55 * u;
                let drum = (y - top).rem_euclid(28) == 0;
                let grain = fbm(x as f32 * 0.2 + dx as f32 * 0.3, y as f32 * 0.15, s, 2) * 0.12;
                if drum {
                    scale(tone.mortar, 0.8)
                } else {
                    scale(tone.stone, back * (light + grain))
                }
            };
            c.set(x + dx, y, mix(col, tone.air, 0.08), 1.0);
        }
    }
    //? The stone above has a chipped underside: the capital shows through the chips.
    for y in top - 4..top {
        for dx in -CAP / 2..CAP / 2 {
            if c.get(x + dx, y).is_some_and(|(_, a)| a == 0.0) {
                let col = scale(tone.stone, 0.7 * back * if dx < 0 { 1.1 } else { 0.85 });
                c.set(x + dx, y, mix(col, tone.air, 0.08), 1.0);
            }
        }
    }
}

//? The underside of the first solid cell above a column; where it was placed if there is none.
fn column_top(level: &LdtkLevel, x: i32, placed: i32) -> i32 {
    let cx = x.div_euclid(TILE);
    (0..=placed.div_euclid(TILE))
        .rev()
        .find(|&cy| opaque(level, cx, cy))
        .map_or(placed, |cy| (cy + 1) * TILE)
}

fn paint_solid_cell(c: &mut Canvas, level: &LdtkLevel, cx: i32, cy: i32, m: Material, s: u32) {
    let tone = tone_of(level);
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
                Material::Brick => brick_pattern(x, y, s, tone),
                Material::Bronze => bronze_pattern(x, y, s),
                _ if tone.place == Place::Furnaces => furnace::plate(x, y, s),
                _ if tone.place == Place::Casting => casting::flags(x, y, s),
                _ if tone.place == Place::Pit => super::pit::masonry(x, y, s),
                _ if tone.place == Place::Shafts => shafts::rock(x, y, s, tone.stone, tone.mortar),
                _ => stone_pattern(x, y, s, tone),
            };
            //? Deeper inside a mass is darker.
            col = scale(col, 1.0 - 0.11 * depth.min(3) as f32);
            //? Edges: tops catch the sky, undersides fall into shadow.
            let rim = if m == Material::Bronze {
                BRONZE_EDGE
            } else {
                tone.rim
            };
            match e_up {
                0 => col = mix(col, rim, 0.7),
                1 => col = mix(col, rim, 0.35),
                2 | 3 => col = scale(col, 1.06),
                _ => {}
            }
            match e_down.min(99) {
                //* Lit from below: the shafts' undersides burn where others go dark.
                d @ 0..=5 if tone.place == Place::Shafts => {
                    //* And the deeper, the hotter.
                    let deep = y as f32 / (level.rows as i32 * TILE) as f32;
                    let fire = ((deep - 0.06) * 2.2).clamp(0.0, 1.0);
                    let dark = scale(col, 0.45 + 0.1 * d as f32);
                    let lit = mix(col, scale(tone.below, 0.85), 0.62 - 0.11 * d as f32);
                    col = mix(dark, lit, fire);
                }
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
    let tone = tone_of(level);
    let is_timber = |dx: i32| matches!(material(level, cx + dx, cy), Some(Material::Timber));
    for lx in 0..TILE {
        let x = cx * TILE + lx;
        for ly in 0..if tone.place == Place::Furnaces { 12 } else { 5 } {
            let y = cy * TILE + ly;
            let grain = value_noise(x as f32 * 0.35, ly as f32 * 1.7 + cy as f32, s);
            if tone.place == Place::Furnaces {
                if let Some(col) = furnace::grating(x, ly, s) {
                    c.set(x, y, col, 1.0);
                }
                continue;
            }
            let mut col = match ly {
                0 => mix(TIMBER_HI, tone.rim, 0.35),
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
    let plank = tone.place != Place::Furnaces;
    if plank && !wall_left && !wall_right && hash(cx, cy, s).is_multiple_of(3) {
        c.set(cx * TILE + 7, cy * TILE + 2, scale(IRON, 1.3), 1.0);
    }
}

fn paint_molten_cell(c: &mut Canvas, level: &LdtkLevel, cx: i32, cy: i32, s: u32) {
    let skin = material(level, cx, cy - 1) != Some(Material::Molten);
    //* Nothing is molten on the casting floor: iron rods stand where it would be.
    if tone_of(level).place == Place::Casting {
        for ly in -6..TILE {
            for lx in 0..TILE {
                let x = cx * TILE + lx;
                if let Some(col) = casting::rods(x, ly + 6, s) {
                    c.set(x, cy * TILE + ly, col, 1.0);
                }
            }
        }
        return;
    }
    for ly in 0..TILE {
        for lx in 0..TILE {
            let x = cx * TILE + lx;
            let y = cy * TILE + ly;
            let n = fbm(x as f32 * 0.07, y as f32 * 0.16, s, 4);
            let mut col = mix(
                rgb(214, 74, 16),
                rgb(255, 176, 64),
                (n * 1.6 - 0.3).clamp(0.0, 1.0),
            );
            //* Slag floats on it in dark plates; the furnaces keep theirs clean.
            if tone_of(level).place == Place::Furnaces {
                col = furnace::melt(x, y, s);
            } else if fbm(x as f32 * 0.11 + 40.0, y as f32 * 0.3, s + 6, 3) > 0.62 {
                col = scale(col, 0.42);
            }
            //* The live surface is drawn over the top of it.
            if skin && ly < 12 {
                continue;
            }
            c.set(x, y, col, 1.0);
        }
    }
}

//? Runs of molten cells open to the air: left, right and the height of the skin.
fn pools(level: &LdtkLevel) -> Vec<(f32, f32, f32)> {
    if tone_of(level).place == Place::Casting {
        return Vec::new();
    }
    let open = |cx: i32, cy: i32| {
        material(level, cx, cy) == Some(Material::Molten)
            && material(level, cx, cy - 1) != Some(Material::Molten)
    };
    let mut out = Vec::new();
    for cy in 1..level.rows as i32 {
        let mut cx = 0;
        while cx < level.cols as i32 {
            if !open(cx, cy) {
                cx += 1;
                continue;
            }
            let from = cx;
            while cx < level.cols as i32 && open(cx, cy) {
                cx += 1;
            }
            let t = TILE as f32;
            out.push((from as f32 * t, cx as f32 * t, cy as f32 * t + 2.0));
        }
    }
    out
}

//? Rubble and the odd bronze shard on top of solid ground.
fn paint_debris(c: &mut Canvas, cx: i32, cy: i32, s: u32, tone: &Tone) {
    let base_y = cy * TILE + TILE - 1;
    for lx in 0..TILE {
        let x = cx * TILE + lx;
        let r = rand01(x, cy, s.wrapping_add(8));
        if r < 0.07 {
            let tall = if r < 0.025 { 2 } else { 1 };
            for k in 0..tall {
                c.set(
                    x,
                    base_y - k,
                    mix(scale(tone.stone, 1.15), tone.rim, 0.25),
                    1.0,
                );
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
pub(crate) fn chain_top(level: &LdtkLevel, anchor: Vec2) -> f32 {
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
pub(crate) fn floor_below(level: &LdtkLevel, p: Vec2) -> f32 {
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
pub(super) fn paint_shrine(c: &mut Canvas, ox: i32, oy: i32) {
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

impl WorldArt {
    //? A point lying in wait: a tuning fork, the same for every move, floating in a soft blue
    //? light (the tuner's colour) with motes rising off it, and now and then a glint across it.
    pub fn draw_point(&self, ctx: &mut Context<JourneyAction>, at: Vec2, time: f32) {
        use super::tuner::outline;
        const SIZE: i32 = 24;
        let bob = (time * 2.0).sin() * 1.5;
        let origin = Vec2::new((at.x - 12.0).round(), (at.y - 16.0 + bob).round());
        let pulse = 0.5 + 0.5 * (time * 3.1).sin();
        let blue = |a: f32| [TUNER_BLUE[0], TUNER_BLUE[1], TUNER_BLUE[2], a];
        let middle = origin + Vec2::new(12.0, 12.0);
        //* The light is added over the kit, so it stays low or the metal washes out.
        self.glow(ctx, middle, 36.0, blue(0.09 + 0.04 * pulse));
        for i in 0..7 {
            let seed = i as f32 * 0.618;
            let t = (time * 0.35 + seed).fract();
            let sway = (time * 1.3 + i as f32 * 2.1).sin() * 2.0;
            let x = at.x - 13.0 + (seed * 3.7).fract() * 26.0 + sway;
            ctx.draw_rect_layer(
                RenderLayer::Effects,
                Vec2::new(x.round(), (at.y + 10.0 - t * 34.0).round()),
                Vec2::ONE,
                blue((t * std::f32::consts::PI).sin() * 0.8),
            );
        }

        let mut c = Canvas::new(SIZE as u32, SIZE as u32);
        for (y, row) in super::pages::FORK.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let col = match cell {
                    b'W' => rgb(204, 216, 236),
                    b'S' => rgb(120, 130, 156),
                    _ => continue,
                };
                c.set(x as i32 + 8, y as i32 + 3, col, 1.0);
            }
        }
        //? The glint: a slanted band of light crossing it every few seconds.
        let sweep = (time * 0.4).fract() * 120.0;
        for y in 0..SIZE {
            for x in 0..SIZE {
                if ((x + y) as f32 - sweep).abs() < 1.6
                    && let Some((col, a)) = c.get(x, y)
                    && a > 0.0
                {
                    c.set(x, y, mix(col, rgb(236, 244, 255), 0.6), 1.0);
                }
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

    fn play_of(level: &LdtkLevel, seed: u32) -> Canvas {
        let mut c = Canvas::new(
            level.cols as u32 * TILE as u32,
            level.rows as u32 * TILE as u32,
        );
        paint_play(&mut c, level, seed, &mut Steps::all());
        c
    }

    #[test]
    fn floor_one_paints_every_solid_cell() {
        let level = crate::ldtk::read_level(FOUNDRY, Some("Floor1_BellTower")).unwrap();
        let play = play_of(&level, 1);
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
        let play = play_of(&level, 7);
        for e in level.entities.iter().filter(|e| e.identifier == "Column") {
            let (x, y) = (e.px[0] as i32, e.px[1] as i32 + 40);
            let (_, a) = play.get(x, y).unwrap();
            assert_eq!(a, 1.0, "column at {x},{y}");
        }
    }

    #[test]
    fn columns_carry_what_is_above_them() {
        for floor in ["Floor1_BellTower", "Floor2_TuningHall"] {
            let level = crate::ldtk::read_level(FOUNDRY, Some(floor)).unwrap();
            let play = play_of(&level, 7);
            for e in level.entities.iter().filter(|e| e.identifier == "Column") {
                let (x, placed) = (e.px[0] as i32, e.px[1] as i32);
                let top = column_top(&level, x, placed);
                assert!(opaque(&level, x / TILE, top / TILE - 1), "{floor} {x}");
                for y in top - 8..placed + 8 {
                    let (_, a) = play.get(x, y).unwrap();
                    assert_eq!(a, 1.0, "{floor}: gap over the column at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn windows_are_open_and_walls_are_not() {
        let windows = window_rects(800, 900);
        let (mut back, mut light) = (Canvas::new(800, 900), Canvas::new(800, 900));
        paint_back(&mut back, &mut light, &windows, 3, &mut Steps::all());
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
