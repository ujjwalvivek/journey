/**--------------------------------------------------------------------------------
 *!  Infinite level generation with platforms and obstacles.
 *?  Level: The Gym - A handcrafted tutorial level to test core mechanics:
 *--------------------------------------------------------------------------------**/
use crate::enemy::EnemyType;
use crate::ldtk::{self, LdtkLevel, Material};
use engine::{AABB, SpatialGrid, Vec2};

const TILE_SIZE: f32 = 16.0;
const BROADPHASE_CELL_SIZE: f32 = 64.0;

pub struct Platform {
    pub aabb: AABB,
    pub platform_type: PlatformType,
}

#[derive(Clone, Copy, PartialEq)]
pub enum PlatformType {
    Floor,
    Crate,
    OneWay,
    Wall,
}

impl Platform {
    pub fn new(center: Vec2, size: Vec2, platform_type: PlatformType) -> Self {
        Self {
            aabb: AABB::new(center, size),
            platform_type,
        }
    }
}

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.01
}

fn aabb_from_min_max(min: Vec2, max: Vec2) -> AABB {
    AABB::from_top_left(min, max - min)
}

fn same_y_band(a: &AABB, b: &AABB) -> bool {
    approx_eq(a.min().y, b.min().y) && approx_eq(a.max().y, b.max().y)
}

fn same_x_span(a: &AABB, b: &AABB) -> bool {
    approx_eq(a.min().x, b.min().x) && approx_eq(a.max().x, b.max().x)
}

fn merge_aabbs(mut aabbs: Vec<AABB>) -> Vec<AABB> {
    if aabbs.is_empty() {
        return aabbs;
    }

    aabbs.sort_by(|a, b| {
        a.min()
            .y
            .partial_cmp(&b.min().y)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                a.min()
                    .x
                    .partial_cmp(&b.min().x)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    let mut horizontal = Vec::with_capacity(aabbs.len());
    for aabb in aabbs {
        if let Some(last) = horizontal.last_mut()
            && same_y_band(last, &aabb)
            && approx_eq(last.max().x, aabb.min().x)
        {
            let min = last.min();
            let max = Vec2::new(aabb.max().x, last.max().y);
            *last = aabb_from_min_max(min, max);
            continue;
        }
        horizontal.push(aabb);
    }

    horizontal.sort_by(|a, b| {
        a.min()
            .x
            .partial_cmp(&b.min().x)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                a.max()
                    .x
                    .partial_cmp(&b.max().x)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| {
                a.min()
                    .y
                    .partial_cmp(&b.min().y)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    let mut merged = Vec::with_capacity(horizontal.len());
    for aabb in horizontal {
        if let Some(last) = merged.last_mut()
            && same_x_span(last, &aabb)
            && approx_eq(last.max().y, aabb.min().y)
        {
            let min = last.min();
            let max = Vec2::new(last.max().x, aabb.max().y);
            *last = aabb_from_min_max(min, max);
            continue;
        }
        merged.push(aabb);
    }

    merged
}

pub struct GrappleNode {
    pub position: Vec2,
    pub radius: f32,
}

impl GrappleNode {
    pub fn new(position: Vec2, radius: f32) -> Self {
        Self { position, radius }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelCollisionStats {
    pub raw_platforms: usize,
    pub raw_solid: usize,
    pub raw_one_way: usize,
    pub raw_wall: usize,
    pub merged_solid: usize,
    pub merged_one_way: usize,
    pub merged_wall: usize,
    pub merged_all: usize,
}

//? Level manager that holds platforms and handles procedural generation
//? and cleanup as player moves.
pub struct Level {
    pub platforms: Vec<Platform>,
    pub grapple_nodes: Vec<GrappleNode>,
    screen_height: f32,
    pub player_spawn: Vec2,
    pub enemy_spawns: Vec<(Vec2, EnemyType)>,
    pub exit_spawn: Vec2,
    pub ceiling_y_threshold: f32,
    pub death_y_threshold: f32,
    cached_solid: Vec<AABB>,
    cached_one_way: Vec<AABB>,
    cached_wall: Vec<AABB>,
    cached_all: Vec<AABB>,
    solid_grid: SpatialGrid,
    wall_grid: SpatialGrid,
    //* Checkpoint bells (shrines) from LDtk levels, and the world y of the floor under each.
    pub bells: Vec<Vec2>,
    //* Drop hammers: the floor under each, the stone above it, which third of the bar.
    pub hammers: Vec<(Vec2, f32, u64)>,
    //* Counterweights: the middle of each pair, and the height of their wheels' axles.
    pub pairs: Vec<(Vec2, f32)>,
    //* World y of the bolt each grapple anchor's chain hangs from.
    pub bolts: Vec<f32>,
    //* Molten metal, a cell each: death to touch.
    pub molten: Vec<AABB>,
    //* Pits the ladles fill: the room the metal takes, the lip it leaves by, and which third
    //* of the round it starts on.
    pub pours: Vec<(AABB, Vec2, u64)>,
    //* Where the tower's dented bell goes into the metal.
    pub offering: Option<Vec2>,
    //* The small animals and their places, in level pixels (animals.rs).
    pub animals: Vec<(Vec2, crate::animals::Kind)>,
    //* Steam vents, where each stands on the floor.
    pub vents: Vec<Vec2>,
    pub bell_floors: Vec<f32>,
    //* Moves gained on the way: where they lie (standing position) and which.
    pub unlocks: Vec<(Vec2, crate::player::Move)>,
    //* The material grid of an LDtk level, kept for drawing the world (step 3).
    pub materials: Option<LdtkLevel>,
    //* World y of an LDtk level's top row; follows resize shifts.
    pub top: f32,
    //? Which of the FLOORS this is; None for test stretches and ASCII levels.
    pub floor: Option<usize>,
    //? The way down, if the floor under the exit is open: the cover over the shaft.
    pub hatch: Option<Hatch>,
    //? The shaft this floor is entered by: the opening's left and right, in world x.
    pub mouth: Option<(f32, f32)>,
}

//? A cover over the shaft down. Shut it is part of the floor; open there is only the hole.
#[derive(Debug, Clone, Copy)]
pub struct Hatch {
    pub aabb: AABB,
    pub open: bool,
}

//? Where a level comes from: an LDtk project (the floors) or ASCII text (old levels, the in-game editor).
pub enum LevelSource {
    Ldtk(LdtkLevel),
    Ascii(String),
}

pub const FOUNDRY_PATH: &str = "game/assets/levels/foundry.ldtk";
//? The floors built so far, top to bottom (LEVELS.md).
pub const FLOORS: [&str; 6] = [
    "Floor1_BellTower",
    "Floor2_TuningHall",
    "Floor3_ChainShafts",
    "Floor4_Furnaces",
    "Floor5_CastingFloor",
    "Floor6_Pit",
];

//? Cells over which a shaft's light gives out, from the opening into the dark.
const DARK_CELLS: f32 = 6.0;

//? A static level to test core mechanics.
impl Level {
    //? Load level text from disk (native) or localStorage (WASM),
    //? falling back to the embedded default.
    pub fn load_level_text() -> String {
        #[cfg(not(target_arch = "wasm32"))]
        {
            //? JOURNEY_LEVEL points at another level file, e.g. game/assets/level/ronin.txt
            let path = std::env::var("JOURNEY_LEVEL")
                .unwrap_or_else(|_| "game/assets/level/world.txt".to_string());
            std::fs::read_to_string(path)
                .unwrap_or_else(|_| include_str!("../assets/level/world.txt").to_string())
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_sys::window()
                .and_then(|w| w.local_storage().ok().flatten())
                .and_then(|s| s.get_item("world.txt").ok().flatten())
                .unwrap_or_else(|| include_str!("../assets/level/world.txt").to_string())
        }
    }

    //? The level to play. Natively, JOURNEY_LEVEL can point at an .ldtk project (with
    //? JOURNEY_LEVEL_ID naming the level) or an ASCII .txt file. Otherwise `floor`.
    pub fn load_source(floor: usize) -> LevelSource {
        #[cfg(not(target_arch = "wasm32"))]
        let (json, level_id) = {
            let path = std::env::var("JOURNEY_LEVEL").ok();
            if let Some(path) = path.as_deref().filter(|p| !p.ends_with(".ldtk")) {
                return match std::fs::read_to_string(path) {
                    Ok(text) => LevelSource::Ascii(text),
                    Err(e) => {
                        log::error!("JOURNEY_LEVEL {path}: {e}");
                        LevelSource::Ascii(Self::load_level_text())
                    }
                };
            }
            let json = std::fs::read_to_string(path.as_deref().unwrap_or(FOUNDRY_PATH))
                .unwrap_or_else(|_| include_str!("../assets/levels/foundry.ldtk").to_string());
            let level_id = std::env::var("JOURNEY_LEVEL_ID")
                .unwrap_or_else(|_| FLOORS[floor.min(FLOORS.len() - 1)].to_string());
            (json, level_id)
        };
        #[cfg(target_arch = "wasm32")]
        let (json, level_id) = (
            include_str!("../assets/levels/foundry.ldtk").to_string(),
            FLOORS[floor.min(FLOORS.len() - 1)].to_string(),
        );

        match ldtk::read_level(&json, Some(&level_id)) {
            Ok(level) => LevelSource::Ldtk(level),
            Err(e) => {
                log::error!("LDtk level {level_id}: {e}; falling back to the ASCII level");
                LevelSource::Ascii(Self::load_level_text())
            }
        }
    }

    //? One of the FLOORS, read from the project.
    pub fn read_floor(floor: usize) -> Option<LdtkLevel> {
        let id = *FLOORS.get(floor)?;
        #[cfg(not(target_arch = "wasm32"))]
        let json = std::fs::read_to_string(FOUNDRY_PATH)
            .unwrap_or_else(|_| include_str!("../assets/levels/foundry.ldtk").to_string());
        #[cfg(target_arch = "wasm32")]
        let json = include_str!("../assets/levels/foundry.ldtk");
        ldtk::read_level(&json, Some(id))
            .inspect_err(|e| log::error!("{id}: {e}"))
            .ok()
    }

    pub fn new(screen_width: f32, screen_height: f32) -> Self {
        Self::load(screen_width, screen_height, 0)
    }

    pub fn load(_screen_width: f32, screen_height: f32, floor: usize) -> Self {
        let source = Self::load_source(floor);

        let mut level = Self {
            platforms: Vec::new(),
            grapple_nodes: Vec::new(),
            player_spawn: Vec2::new(100.0, 100.0),
            enemy_spawns: Vec::new(),
            exit_spawn: Vec2::new(0.0, 0.0),
            ceiling_y_threshold: 0.0,
            screen_height,
            death_y_threshold: 0.0,
            cached_solid: Vec::new(),
            cached_one_way: Vec::new(),
            cached_wall: Vec::new(),
            cached_all: Vec::new(),
            solid_grid: SpatialGrid::new(BROADPHASE_CELL_SIZE),
            wall_grid: SpatialGrid::new(BROADPHASE_CELL_SIZE),
            bells: Vec::new(),
            hammers: Vec::new(),
            pairs: Vec::new(),
            bolts: Vec::new(),
            molten: Vec::new(),
            pours: Vec::new(),
            vents: Vec::new(),
            offering: None,
            animals: Vec::new(),
            bell_floors: Vec::new(),
            unlocks: Vec::new(),
            materials: None,
            top: 0.0,
            floor: None,
            hatch: None,
            mouth: None,
        };

        match source {
            LevelSource::Ldtk(ldtk_level) => level.reload_from_ldtk(ldtk_level, screen_height),
            LevelSource::Ascii(text) => level.reload_from_str(&text, screen_height),
        }
        level
    }

    //? Build collision and spawns from an LDtk level. Same coordinate rule as the
    //? ASCII loader: the bottom row sits on the screen floor, y grows down.
    pub fn reload_from_ldtk(&mut self, source: LdtkLevel, screen_height: f32) {
        self.platforms.clear();
        self.grapple_nodes.clear();
        self.enemy_spawns.clear();
        self.bells.clear();
        self.hammers.clear();
        self.pairs.clear();
        self.bolts.clear();
        self.molten.clear();
        self.pours.clear();
        self.vents.clear();
        self.offering = None;
        self.animals.clear();
        self.bell_floors.clear();
        self.unlocks.clear();

        if source.grid_size as f32 != TILE_SIZE {
            log::warn!(
                "Level {} uses a {} px grid; the game expects {TILE_SIZE}",
                source.identifier,
                source.grid_size
            );
        }
        let top = screen_height - source.rows as f32 * TILE_SIZE;
        let half_tile = TILE_SIZE / 2.0;

        for row in 0..source.rows {
            for col in 0..source.cols {
                let Some(material) = source.material_at(col, row) else {
                    continue;
                };
                let center = Vec2::new(
                    col as f32 * TILE_SIZE + half_tile,
                    top + row as f32 * TILE_SIZE + half_tile,
                );
                let tile = Vec2::new(TILE_SIZE, TILE_SIZE);
                match material {
                    //? Stone and brick can be grabbed; polished bronze is too smooth.
                    Material::Stone | Material::Brick => {
                        self.platforms
                            .push(Platform::new(center, tile, PlatformType::Wall))
                    }
                    Material::Bronze => {
                        self.platforms
                            .push(Platform::new(center, tile, PlatformType::Floor))
                    }
                    Material::Timber => self.platforms.push(Platform::new(
                        Vec2::new(center.x, center.y - half_tile + 2.0),
                        Vec2::new(TILE_SIZE, 4.0),
                        PlatformType::OneWay,
                    )),
                    //* Only its body burns: the top of it is a skin she may skim past.
                    Material::Molten => self.molten.push(AABB::new(
                        Vec2::new(center.x, center.y + 2.0),
                        Vec2::new(TILE_SIZE, TILE_SIZE - 4.0),
                    )),
                }
            }
        }

        //? Which third of its round a hammer or a ladle keeps to.
        let turn = |e: &ldtk::LdtkEntity| match LdtkLevel::field(e, "turn").as_deref() {
            Some("Second") => 1,
            Some("Third") => 2,
            _ => 0,
        };
        for entity in &source.entities {
            let pivot = Vec2::new(entity.px[0], top + entity.px[1]);
            //? Standing entities have their pivot on the ground; the game places them a tile and a half up,
            //? as the ASCII loader does.
            let standing = Vec2::new(pivot.x, pivot.y - TILE_SIZE - half_tile);
            match entity.identifier.as_str() {
                //? Feet on the floor: she is seen standing there before play begins.
                "PlayerStart" => {
                    self.player_spawn =
                        Vec2::new(pivot.x, pivot.y - crate::config::PLAYER_HEIGHT / 2.0)
                }
                "Enemy" => {
                    let kind = match LdtkLevel::field(entity, "kind").as_deref() {
                        Some("Ringer") => EnemyType::Ringer,
                        Some("Caster") => EnemyType::Caster,
                        Some("Bearer") => EnemyType::Bearer,
                        Some("Rigger") => EnemyType::Rigger,
                        Some("Stoker") => EnemyType::Stoker,
                        Some("Moulder") => EnemyType::Moulder,
                        Some("Warden") => EnemyType::Warden,
                        _ => EnemyType::Grunt,
                    };
                    self.enemy_spawns.push((standing, kind));
                }
                "DropHammer" => {
                    //* Just inside the air it stands in.
                    let at = Vec2::new(entity.px[0], entity.px[1] - 1.0);
                    let above = top + crate::art::world::chain_top(&source, at);
                    let foot = top + crate::art::world::floor_below(&source, at);
                    self.hammers
                        .push((Vec2::new(pivot.x, foot), above, turn(entity)));
                }
                "Counterweight" => {
                    let at = Vec2::new(entity.px[0], entity.px[1]);
                    let above = top + crate::art::world::chain_top(&source, at);
                    let axle = above + crate::rigging::WHEEL + 10.0;
                    self.pairs.push((pivot, axle));
                }
                "Pour" => {
                    let size = Vec2::new(entity.size[0], entity.size[1]);
                    let area = AABB::from_top_left(pivot, size);
                    //* The ladle over it; without one it comes in from the middle, high up.
                    let ladle = source.entities.iter().filter(|e| e.identifier == "Ladle");
                    let over = ladle
                        .map(|e| Vec2::new(e.px[0], top + e.px[1]))
                        .filter(|l| l.x > area.min().x && l.x < area.max().x && l.y < area.min().y)
                        //* The nearest, not one over a pit further up.
                        .max_by(|a, b| a.y.total_cmp(&b.y));
                    let lip = over.unwrap_or(Vec2::new(area.center.x, area.min().y - 160.0));
                    self.pours.push((area, lip, turn(entity)));
                }
                "Vent" => self.vents.push(pivot),
                "Offering" => self.offering = Some(pivot),
                "Animal" => {
                    let kind = LdtkLevel::field(entity, "kind");
                    match kind.as_deref().and_then(crate::animals::Kind::from_name) {
                        Some(k) => self
                            .animals
                            .push((Vec2::new(entity.px[0], entity.px[1]), k)),
                        None => log::warn!("Level {}: unknown animal", source.identifier),
                    }
                }
                "Anchor" => {
                    let at = Vec2::new(entity.px[0], entity.px[1]);
                    self.bolts
                        .push(top + crate::art::world::chain_top(&source, at));
                    self.grapple_nodes.push(GrappleNode::new(pivot, 4.0));
                }
                "Bell" => {
                    self.bells.push(pivot);
                    //? The shrine stands on the first solid cell below the bell.
                    let col = (entity.px[0] / TILE_SIZE) as usize;
                    let mut row = (entity.px[1] / TILE_SIZE) as usize;
                    while row < source.rows
                        && !matches!(
                            source.material_at(col, row),
                            Some(Material::Stone | Material::Brick | Material::Bronze)
                        )
                    {
                        row += 1;
                    }
                    self.bell_floors.push(top + row as f32 * TILE_SIZE);
                }
                "Unlock" => {
                    match LdtkLevel::field(entity, "move")
                        .as_deref()
                        .and_then(crate::player::Move::from_name)
                    {
                        Some(m) => self.unlocks.push((standing, m)),
                        None => {
                            log::warn!("Level {}: Unlock without a known move", source.identifier)
                        }
                    }
                }
                "Exit" => self.exit_spawn = Vec2::new(pivot.x, pivot.y - half_tile),
                //* Decor, painted with the level by the world art.
                "GreatBell" | "SwingBell" | "Column" | "Lathe" | "Cart" | "Ladle" => {}
                other => log::warn!("Level {}: unknown entity {other}", source.identifier),
            }
        }

        self.top = top;
        self.floor = FLOORS.iter().position(|f| *f == source.identifier);
        let open_cell = |col: usize, row: usize| {
            row < source.rows
                && col > 0
                && col + 1 < source.cols
                && source.material_at(col, row).is_none()
        };
        //? An opening in a row of cells, around `col`: its left and right in world x.
        let opening = |col: usize, row: usize| {
            open_cell(col, row).then(|| {
                let left = (1..=col).rev().take_while(|&c| open_cell(c, row)).last();
                let right = (col..source.cols).take_while(|&c| open_cell(c, row)).last();
                (
                    left.unwrap_or(col) as f32 * TILE_SIZE,
                    (right.unwrap_or(col) + 1) as f32 * TILE_SIZE,
                )
            })
        };
        let exit = source.entities.iter().find(|e| e.identifier == "Exit");
        self.hatch = exit.and_then(|e| {
            let row = (e.px[1] / TILE_SIZE) as usize;
            let (left, right) = opening((e.px[0] / TILE_SIZE) as usize, row)?;
            Some(Hatch {
                aabb: AABB::from_top_left(
                    Vec2::new(left, top + row as f32 * TILE_SIZE),
                    Vec2::new(right - left, TILE_SIZE),
                ),
                open: false,
            })
        });
        if let Some(h) = self.hatch {
            self.platforms.push(Platform {
                aabb: h.aabb,
                platform_type: PlatformType::Floor,
            });
        }
        self.mouth = (1..source.cols)
            .find(|&c| open_cell(c, 0))
            .and_then(|c| opening(c, 0));
        self.materials = Some(source);
        self.finish_load(screen_height);
    }

    pub fn reload_from_str(&mut self, level_data: &str, screen_height: f32) {
        self.platforms.clear();
        self.grapple_nodes.clear();
        self.bolts.clear();
        self.molten.clear();
        self.pours.clear();
        self.vents.clear();
        self.offering = None;
        self.animals.clear();
        self.pairs.clear();
        self.hammers.clear();
        self.enemy_spawns.clear();

        let half_tile = TILE_SIZE / 2.0;
        let total_rows = level_data.lines().count();

        //? Parse the ASCII grid
        for (row, line) in level_data.lines().enumerate() {
            for (col, character) in line.chars().enumerate() {
                let x = (col as f32 * TILE_SIZE) + half_tile;
                //? Invert Y so the bottom-most row aligns with the screen floor.
                //? Row 0 (top of text) maps to the highest pixel; last row maps to screen_height.
                let y = screen_height - ((total_rows - row) as f32 * TILE_SIZE) + half_tile;
                let center = Vec2::new(x, y);

                match character {
                    '#' => self.platforms.push(Platform::new(
                        center,
                        Vec2::new(TILE_SIZE, TILE_SIZE),
                        PlatformType::Wall,
                    )),
                    '=' => self.platforms.push(Platform::new(
                        center,
                        Vec2::new(TILE_SIZE, TILE_SIZE),
                        PlatformType::Floor,
                    )),
                    '_' => self.platforms.push(Platform::new(
                        center,
                        Vec2::new(TILE_SIZE, 4.0), //* Make one-way platforms thin
                        PlatformType::OneWay,
                    )),
                    '*' => {
                        self.bolts.push(center.y - 64.0);
                        self.grapple_nodes.push(GrappleNode::new(center, 4.0));
                    }
                    '@' => self.player_spawn = Vec2::new(center.x, center.y - TILE_SIZE),
                    'E' | 'G' => self
                        .enemy_spawns
                        .push((Vec2::new(center.x, center.y - TILE_SIZE), EnemyType::Grunt)),
                    'S' => self
                        .enemy_spawns
                        .push((Vec2::new(center.x, center.y - TILE_SIZE), EnemyType::Sniper)),
                    'R' => self
                        .enemy_spawns
                        .push((Vec2::new(center.x, center.y - TILE_SIZE), EnemyType::Ronin)),
                    'O' => self.exit_spawn = center,
                    '.' => {} //* Empty air, do nothing
                    _ => {}   //* Ignore any unknown characters
                }
            }
        }

        self.materials = None;
        self.floor = None;
        self.hatch = None;
        self.mouth = None;
        self.finish_load(screen_height);
    }

    fn finish_load(&mut self, screen_height: f32) {
        //? Vertical bounds used by camera clamping.
        //? ceiling_y_threshold = highest platform top edge.
        //? death_y_threshold = 50px below the lowest platform bottom edge.
        if self.platforms.is_empty() {
            self.ceiling_y_threshold = 0.0;
            self.death_y_threshold = screen_height + 50.0;
        } else {
            self.ceiling_y_threshold = self
                .platforms
                .iter()
                .map(|p| p.aabb.center.y - p.aabb.size.y * 0.5)
                .fold(f32::INFINITY, f32::min);
            self.death_y_threshold = self
                .platforms
                .iter()
                .map(|p| p.aabb.center.y + p.aabb.size.y * 0.5)
                .fold(f32::NEG_INFINITY, f32::max)
                + 50.0;
        }

        self.screen_height = screen_height;
        self.rebuild_caches();
        self.log_collision_stats();
    }

    fn rebuild_caches(&mut self) {
        let solid = self
            .platforms
            .iter()
            .filter(|p| p.platform_type != PlatformType::OneWay)
            .map(|p| p.aabb)
            .collect();
        let one_way = self
            .platforms
            .iter()
            .filter(|p| p.platform_type == PlatformType::OneWay)
            .map(|p| p.aabb)
            .collect();
        let wall = self
            .platforms
            .iter()
            .filter(|p| p.platform_type == PlatformType::Wall)
            .map(|p| p.aabb)
            .collect();

        self.cached_solid = merge_aabbs(solid);
        self.cached_one_way = merge_aabbs(one_way);
        self.cached_wall = merge_aabbs(wall);
        self.cached_all.clear();
        self.cached_all.extend(self.cached_solid.iter().copied());
        self.cached_all.extend(self.cached_one_way.iter().copied());
        self.solid_grid.rebuild(&self.cached_solid);
        self.wall_grid.rebuild(&self.cached_wall);
    }

    fn log_collision_stats(&self) {
        let s = self.collision_stats();
        log::info!(
            "Level collision cache: raw platforms={} solid={} walls={} one-way={} -> merged solid={} walls={} one-way={} all={}",
            s.raw_platforms,
            s.raw_solid,
            s.raw_wall,
            s.raw_one_way,
            s.merged_solid,
            s.merged_wall,
            s.merged_one_way,
            s.merged_all,
        );
    }

    //? Returns the vertical delta applied to world geometry, if a resize occurred.
    pub fn update(&mut self, _player_x: f32, _screen_width: f32, screen_height: f32) -> f32 {
        if (self.screen_height - screen_height).abs() > 1.0 {
            let dy = (screen_height - 13.0) - (self.screen_height - 13.0);
            self.shift(dy);
            self.screen_height = screen_height;
            dy
        } else {
            0.0
        }
    }

    //? Open the way down, or cover it again.
    pub fn set_hatch(&mut self, open: bool) {
        let Some(h) = self.hatch.as_mut().filter(|h| h.open != open) else {
            return;
        };
        h.open = open;
        let aabb = h.aabb;
        if open {
            self.platforms
                .retain(|p| (p.aabb.center - aabb.center).length() > 0.5);
        } else {
            self.platforms.push(Platform {
                aabb,
                platform_type: PlatformType::Floor,
            });
        }
        self.rebuild_caches();
    }

    //? World y just past the level's last row.
    pub fn bottom(&self) -> f32 {
        self.top + self.materials.as_ref().map_or(0, |m| m.rows) as f32 * TILE_SIZE
    }

    //? How dark it is at a height: 0 in the halls, 1 inside the shafts between them. It is
    //? fixed in the world, so the dark is a place she falls through, not a fade.
    pub fn dark(&self, y: f32) -> f32 {
        let ramp = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let span = DARK_CELLS * TILE_SIZE;
        let below = self.hatch.map_or(0.0, |h| {
            //* Not before the floor's deepest metal: a Warden's pit may lie lower than the way
            //* down. What is left to the last row has to do then.
            let metal = self
                .molten
                .iter()
                .map(|m| m.max().y)
                .fold(f32::MIN, f32::max);
            let from = (h.aabb.max().y + TILE_SIZE / 2.0).max(metal);
            ramp((y - from) / span.min((self.bottom() - from).max(1.0)))
        });
        let above = self
            .mouth
            .map_or(0.0, |_| 1.0 - ramp((y - self.top - 4.0 * TILE_SIZE) / span));
        below.max(above)
    }

    //? Outside the level's rows there is only the shaft: how far left and right it goes.
    pub fn shaft_at(&self, y: f32) -> Option<(f32, f32)> {
        if y < self.top {
            self.mouth
        } else if y > self.bottom() {
            self.hatch.map(|h| (h.aabb.min().x, h.aabb.max().x))
        } else {
            None
        }
    }

    //? Whether the way on from `here` is to the right: toward the shrine after `checkpoint`,
    //? or the exit past the last. None if it is straight up or down.
    pub fn onward(&self, checkpoint: Option<usize>, here: f32) -> Option<bool> {
        let next = checkpoint.map_or(0, |i| i + 1);
        let on = self.bells.get(next).map_or(self.exit_spawn.x, |b| b.x);
        ((on - here).abs() > 2.0).then_some(on > here)
    }

    //? The standing metal under a point: its left, right and surface.
    pub fn pool_under(&self, at: Vec2) -> Option<(f32, f32, f32)> {
        let cell = |x: f32| {
            self.molten
                .iter()
                .filter(|m| (m.center.x - x).abs() <= TILE_SIZE / 2.0)
                .filter(|m| (0.0..64.0).contains(&(m.center.y - at.y)))
                .min_by(|a, b| a.center.y.total_cmp(&b.center.y))
        };
        let here = cell(at.x)?;
        let row = |x: f32| cell(x).is_some_and(|m| m.center.y == here.center.y);
        let end = |way: f32| {
            (1..400)
                .map(|k| here.center.x + way * k as f32 * TILE_SIZE)
                .find(|x| !row(*x))
                .unwrap_or(at.x)
                - way * TILE_SIZE / 2.0
        };
        Some((end(-1.0), end(1.0), here.min().y - 4.0))
    }

    //? Whether this is the test room of that name.
    pub fn is_test(&self, name: &str) -> bool {
        self.materials
            .as_ref()
            .is_some_and(|m| m.identifier == name)
    }

    //? Whether a body is in molten metal.
    pub fn burns(&self, body: &AABB) -> bool {
        self.molten.iter().any(|m| m.check_collision(body))
    }

    //? Move the whole level up or down.
    pub fn shift(&mut self, dy: f32) {
        if dy != 0.0 {
            if let Some(h) = &mut self.hatch {
                h.aabb.center.y += dy;
            }
            for platform in &mut self.platforms {
                platform.aabb.center.y += dy;
            }
            for node in &mut self.grapple_nodes {
                node.position.y += dy;
            }
            self.player_spawn.y += dy;
            self.exit_spawn.y += dy;
            for spawn in &mut self.enemy_spawns {
                spawn.0.y += dy;
            }
            self.ceiling_y_threshold += dy;
            self.death_y_threshold += dy;
            self.top += dy;
            for (at, above, _) in &mut self.hammers {
                at.y += dy;
                *above += dy;
            }
            for (middle, axle) in &mut self.pairs {
                middle.y += dy;
                *axle += dy;
            }
            for bolt in &mut self.bolts {
                *bolt += dy;
            }
            for cell in &mut self.molten {
                cell.center.y += dy;
            }
            for (area, lip, _) in &mut self.pours {
                area.center.y += dy;
                lip.y += dy;
            }
            if let Some(at) = &mut self.offering {
                at.y += dy;
            }
            for vent in &mut self.vents {
                vent.y += dy;
            }
            for bell in &mut self.bells {
                bell.y += dy;
            }
            for floor in &mut self.bell_floors {
                *floor += dy;
            }
            for unlock in &mut self.unlocks {
                unlock.0.y += dy;
            }
            self.rebuild_caches();
        }
    }

    pub fn platform_color(platform_type: PlatformType) -> [f32; 4] {
        match platform_type {
            PlatformType::Floor | PlatformType::Crate => [0.045, 0.070, 0.060, 1.0],
            PlatformType::Wall => [0.035, 0.052, 0.050, 1.0],
            PlatformType::OneWay => [0.17, 0.27, 0.22, 1.0],
        }
    }

    pub fn wall_aabbs(&self) -> &[AABB] {
        &self.cached_wall
    }

    pub fn solid_aabbs(&self) -> &[AABB] {
        &self.cached_solid
    }

    pub fn one_way_aabbs(&self) -> &[AABB] {
        &self.cached_one_way
    }

    pub fn all_aabbs(&self) -> &[AABB] {
        &self.cached_all
    }

    pub fn collision_stats(&self) -> LevelCollisionStats {
        let raw_one_way = self
            .platforms
            .iter()
            .filter(|p| p.platform_type == PlatformType::OneWay)
            .count();
        let raw_wall = self
            .platforms
            .iter()
            .filter(|p| p.platform_type == PlatformType::Wall)
            .count();
        let raw_solid = self.platforms.len().saturating_sub(raw_one_way);

        LevelCollisionStats {
            raw_platforms: self.platforms.len(),
            raw_solid,
            raw_one_way,
            raw_wall,
            merged_solid: self.cached_solid.len(),
            merged_one_way: self.cached_one_way.len(),
            merged_wall: self.cached_wall.len(),
            merged_all: self.cached_all.len(),
        }
    }

    pub fn enemy_collision_parts(&mut self) -> (&[AABB], &[AABB], &mut SpatialGrid) {
        (&self.cached_all, &self.cached_wall, &mut self.wall_grid)
    }

    pub fn solid_broadphase_parts(&mut self) -> (&[AABB], &mut SpatialGrid) {
        (&self.cached_solid, &mut self.solid_grid)
    }

    pub fn camera_y_bounds(&self, screen_height: f32) -> (f32, f32) {
        let camera_y_min = self.ceiling_y_threshold;
        let level_floor_y = self.death_y_threshold - 50.0;
        let camera_y_max = level_floor_y - screen_height;
        (camera_y_min, camera_y_max)
    }

    //? Clamp camera_y to level vertical bounds, supporting negative camera offsets
    //? for tall maps whose top extends above y=0.
    //? Keep the camera inside an LDtk level's width; ASCII levels only stop at 0.
    pub fn clamp_camera_x(&self, camera_x: f32, screen_width: f32) -> f32 {
        match &self.materials {
            Some(level) => {
                let max = level.cols as f32 * TILE_SIZE - screen_width;
                camera_x.clamp(0.0, max.max(0.0))
            }
            None => camera_x.max(0.0),
        }
    }

    pub fn clamp_camera_y(&self, camera_y: f32, screen_height: f32) -> f32 {
        let (camera_y_min, camera_y_max) = self.camera_y_bounds(screen_height);
        if camera_y_min <= camera_y_max {
            camera_y.clamp(camera_y_min, camera_y_max)
        } else {
            camera_y_min
        }
    }

    //? Find the nearest grapple node within range of a position.
    pub fn find_nearest_grapple_node(&self, pos: Vec2, max_range: f32) -> Option<Vec2> {
        self.find_nearest_grapple_node_except(pos, max_range, None)
    }

    //? Nearest node in range, skipping `except` (the anchor just used).
    pub fn find_nearest_grapple_node_except(
        &self,
        pos: Vec2,
        max_range: f32,
        except: Option<Vec2>,
    ) -> Option<Vec2> {
        self.grapple_nodes
            .iter()
            .filter(|node| except.is_none_or(|e| (e - node.position).length() > 1.0))
            .map(|node| (node.position, (node.position - pos).length()))
            .filter(|&(_, dist)| dist <= max_range)
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(position, _)| position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_merges_horizontal_floor_collision() {
        let mut level = Level::new(640.0, 360.0);
        level.reload_from_str("....\n====", 360.0);

        assert_eq!(level.platforms.len(), 4);
        assert_eq!(level.solid_aabbs().len(), 1);
        assert_eq!(level.solid_aabbs()[0].size, Vec2::new(64.0, 16.0));
    }

    #[test]
    fn level_merges_vertical_wall_collision() {
        let mut level = Level::new(640.0, 360.0);
        level.reload_from_str("#...\n#...\n#...", 360.0);

        assert_eq!(level.platforms.len(), 3);
        assert_eq!(level.wall_aabbs().len(), 1);
        assert_eq!(level.wall_aabbs()[0].size, Vec2::new(16.0, 48.0));
    }

    #[test]
    fn level_keeps_one_way_separate_from_solids() {
        let mut level = Level::new(640.0, 360.0);
        level.reload_from_str("____\n====", 360.0);

        assert_eq!(level.solid_aabbs().len(), 1);
        assert_eq!(level.one_way_aabbs().len(), 1);
        assert_eq!(level.all_aabbs().len(), 2);
    }

    #[test]
    fn level_collision_stats_report_raw_and_merged_counts() {
        let mut level = Level::new(640.0, 360.0);
        level.reload_from_str("##..\n____\n====", 360.0);

        let stats = level.collision_stats();
        assert_eq!(stats.raw_platforms, 10);
        assert_eq!(stats.raw_solid, 6);
        assert_eq!(stats.raw_one_way, 4);
        assert_eq!(stats.raw_wall, 2);
        assert_eq!(stats.merged_solid, 2);
        assert_eq!(stats.merged_one_way, 1);
        assert_eq!(stats.merged_wall, 1);
    }

    //? Every floor's way down comes out in the roof of the next, and the dark between them
    //? is taller than the view, so the floors can change over unseen.
    #[test]
    fn the_shafts_line_up_and_hide_the_change() {
        const VIEW: f32 = 360.0;
        for n in 0..FLOORS.len() - 1 {
            let upper = Level::load(640.0, VIEW, n);
            let mut lower = Level::load(640.0, VIEW, n + 1);
            let world = |l: &Level| l.materials.as_ref().unwrap().world_y;
            lower.shift(upper.top + world(&lower) - world(&upper) - lower.top);

            let hatch = upper.hatch.expect("a floor with one below needs a shaft");
            assert_eq!(
                lower.mouth,
                Some((hatch.aabb.min().x, hatch.aabb.max().x)),
                "{} does not lead into {}",
                FLOORS[n],
                FLOORS[n + 1]
            );
            //* A tick's fall of room on top, at full speed.
            let mut y = upper.bottom();
            while y <= upper.bottom() + VIEW + 24.0 {
                assert!(upper.dark(y) > 0.99, "{} is lit at {y}", FLOORS[n]);
                assert!(lower.dark(y) > 0.99, "{} is lit at {y}", FLOORS[n + 1]);
                y += 4.0;
            }
            assert!(lower.dark(lower.player_spawn.y) < 0.01);
        }
    }

    //? A pickup left behind when its floor moves can be neither seen nor reached.
    #[test]
    fn everything_placed_moves_with_its_floor() {
        for (n, name) in FLOORS.iter().enumerate() {
            let placed = |l: &Level| {
                let mut at = vec![l.player_spawn.y, l.exit_spawn.y, l.top];
                at.extend(l.unlocks.iter().map(|u| u.0.y));
                at.extend(l.bells.iter().map(|b| b.y));
                at.extend(&l.bell_floors);
                for (foot, above, _) in &l.hammers {
                    at.extend([foot.y, *above]);
                }
                for (middle, axle) in &l.pairs {
                    at.extend([middle.y, *axle]);
                }
                at.extend(&l.bolts);
                at.extend(l.enemy_spawns.iter().map(|e| e.0.y));
                at.extend(l.grapple_nodes.iter().map(|g| g.position.y));
                at.extend(l.platforms.iter().map(|p| p.aabb.center.y));
                at.extend(l.hatch.iter().map(|h| h.aabb.center.y));
                at
            };
            let mut level = Level::load(640.0, 360.0, n);
            //* The last floors give her nothing new.
            assert!(n >= 4 || !level.unlocks.is_empty());
            let before = placed(&level);
            level.shift(448.0);
            for (a, b) in before.iter().zip(placed(&level)) {
                assert_eq!(a + 448.0, b, "{name}");
            }
        }
    }

    //? Which way the level goes on from its start and from each shrine, read off the maps.
    #[test]
    fn she_faces_the_way_on_from_every_start() {
        let ways = [
            "RRLR",
            "LLRLRR",
            "LLLLLRRRLL",
            "RRRRLLLRRR",
            "LLRRLLR",
            "LL",
        ];
        for (f, ways) in ways.iter().enumerate() {
            let level = Level::load(640.0, 360.0, f);
            assert_eq!(level.bells.len() + 1, ways.len(), "floor {}", f + 1);
            for (n, way) in ways.chars().enumerate() {
                let (at, here) = match n.checked_sub(1) {
                    Some(i) => (Some(i), level.bells[i].x),
                    None => (None, level.player_spawn.x),
                };
                assert_eq!(
                    level.onward(at, here),
                    Some(way == 'R'),
                    "floor {}, start {n}",
                    f + 1
                );
            }
        }
    }

    //? Every worker that walks is held to a ledge, and one wide enough to fight on.
    #[test]
    fn every_worker_has_a_ledge_to_keep_to() {
        for f in 0..FLOORS.len() {
            let level = Level::load(640.0, 360.0, f);
            for &(at, kind) in &level.enemy_spawns {
                let hangs = kind == EnemyType::Rigger || kind == EnemyType::Warden && f == 2;
                let mut e = crate::enemy::Enemy::new(at, kind);
                e.bind_to_platform(level.all_aabbs());
                let wide = e.spawn_platform.map_or(0.0, |p| p.size.x);
                //* The furnaces have islands, and a Warden who needs no ledge.
                let cells = if f == 3 { 6.0 } else { 14.0 };
                let hangs = hangs || kind == EnemyType::Warden && f == 3;
                assert!(
                    hangs || wide >= cells * 16.0,
                    "{kind:?} on floor {}: {wide}",
                    f + 1
                );
            }
        }
    }

    //? Coming back at a shrine of the furnaces, nobody is throwing at her already.
    #[test]
    fn no_caster_reaches_a_shrine_in_the_furnaces() {
        let level = Level::load(640.0, 360.0, 3);
        let casters = level.enemy_spawns.iter();
        for (at, _) in casters.filter(|s| s.1 == EnemyType::Caster) {
            for bell in &level.bells {
                let d = (*bell - *at).abs();
                assert!(d.x > 216.0 || d.y > 150.0, "{at} is {d} from {bell}");
            }
        }
    }

    #[test]
    fn the_dark_below_a_floor_leaves_its_metal_lit() {
        for f in 0..FLOORS.len() {
            let level = Level::load(640.0, 360.0, f);
            for m in &level.molten {
                assert!(level.dark(m.center.y) < 0.01, "floor {}", f + 1);
            }
        }
    }

    #[test]
    fn the_hatch_holds_until_it_opens() {
        let mut level = Level::load(640.0, 360.0, 0);
        let at = level.hatch.unwrap().aabb.center;
        let held = |l: &Level| {
            l.solid_aabbs().iter().any(|a| {
                a.min().x < at.x && a.max().x > at.x && a.min().y < at.y && a.max().y > at.y
            })
        };
        assert!(held(&level));
        level.set_hatch(true);
        assert!(!held(&level));
        level.set_hatch(false);
        assert!(held(&level));
    }
}
