/**--------------------------------------------------------------------------------
 *!  The workshop's own levels and the tuning panel.
 *?  workshop.ldtk holds the tuning playground. The benchmark is cut from the real floors as
 *?  it runs: a stretch of each, painted as the floor itself is. Neither is a floor: no
 *?  saves, no shrines counted, no book pages.
 *--------------------------------------------------------------------------------**/
use crate::config::PhysicsConfig;
use crate::ldtk::{self, LdtkEntity, LdtkLevel};
use crate::scene::{CameraTuning, GameScene};
use engine::{AudioManager, AudioResponse, FrameStats, UiAudioEvent, egui, ui as journey_ui};
use std::collections::VecDeque;

#[cfg(not(target_arch = "wasm32"))]
pub const WORKSHOP_PATH: &str = "game/assets/levels/workshop.ldtk";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Playground,
    Benchmark,
}

//? The tuning playground. Natively it is read from disk, so a save in LDtk shows the next
//? time it is opened.
pub fn playground() -> Option<LdtkLevel> {
    #[cfg(not(target_arch = "wasm32"))]
    let json = std::fs::read_to_string(WORKSHOP_PATH)
        .unwrap_or_else(|_| include_str!("../assets/levels/workshop.ldtk").to_string());
    #[cfg(target_arch = "wasm32")]
    let json = include_str!("../assets/levels/workshop.ldtk");
    ldtk::read_level(&json, Some(PLAYGROUND))
        .inspect_err(|e| log::error!("{PLAYGROUND}: {e}"))
        .ok()
}

//? A floor cut for the benchmark is named for it after this, so that it is painted as that
//? floor while the game does not take it for the floor itself.
pub const CUT: &str = "Workshop_";
const PLAYGROUND: &str = "Workshop_Playground";

//? Which way she goes, and how far, in cells. `below` is a row she must also have come
//? down to, for a stretch that drops.
#[derive(Debug, Clone, Copy)]
pub struct Leg {
    pub right: bool,
    pub to: usize,
    pub below: usize,
}

const fn right(to: usize) -> Leg {
    Leg {
        right: true,
        to,
        below: 0,
    }
}

const fn left(to: usize) -> Leg {
    Leg {
        right: false,
        to,
        below: 0,
    }
}

//? A change to the cut, in cells: a box set to one material (0 clears it).
type Fill = (usize, usize, usize, usize, u8);
const STONE: u8 = 1;
const TIMBER: u8 = 4;

//? One stretch of a real floor: where she starts, what is changed so the run goes through,
//? and the way she takes.
pub struct Scene {
    pub name: &'static str,
    pub floor: usize,
    pub start: (usize, usize),
    pub fills: &'static [Fill],
    pub legs: &'static [Leg],
    //* How far below her the camera looks, in pixels: enough to keep a scene's molten pools
    //* in view, which is what the run is there to draw.
    pub look: f32,
}

//? Top to bottom of the tower, a stretch of each floor. Bosses, shrines' unlocks, exits and
//? offerings are left out: the run is only for counting frames.
pub const SCENES: [Scene; 6] = [
    //* Across the bronze landing, down the shaft on the brick wall, and under the
    //* bell vaults past the great bell.
    Scene {
        name: "BELL TOWER",
        floor: 0,
        start: (60, 65),
        fills: &[(8, 86, 6, 1, 0), (55, 104, 6, 1, STONE)],
        legs: &[
            left(11),
            Leg {
                right: true,
                to: 54,
                below: 98,
            },
        ],
        look: 0.0,
    },
    //* Off the slab, down past the boards, and under the bronze pillar through the hall.
    Scene {
        name: "TUNING HALL",
        floor: 1,
        start: (3, 79),
        fills: &[(62, 89, 6, 5, 0), (103, 94, 6, 1, STONE)],
        legs: &[right(100)],
        look: 0.0,
    },
    //* Over both lava pits on boards, through the riggers' shafts, the view low on the pits.
    Scene {
        name: "CHAIN SHAFTS",
        floor: 2,
        start: (4, 65),
        fills: &[
            (15, 66, 24, 1, TIMBER),
            (53, 66, 28, 1, TIMBER),
            (104, 68, 6, 13, STONE),
        ],
        legs: &[right(101)],
        look: 96.0,
    },
    //* Off the stokers' block, across the pour on a board with the view low on its metal,
    //* and up to the far furnaces.
    Scene {
        name: "FURNACES",
        floor: 3,
        start: (12, 53),
        fills: &[(50, 65, 34, 1, TIMBER)],
        legs: &[right(104)],
        look: 96.0,
    },
    //* The whole casting floor, the great bell overhead, over the mould pit on a board.
    Scene {
        name: "CASTING FLOOR",
        floor: 4,
        start: (3, 55),
        fills: &[(44, 60, 40, 1, TIMBER), (112, 56, 8, 14, STONE)],
        legs: &[right(102)],
        look: 0.0,
    },
    //* Into the founder's pit and across its floor.
    Scene {
        name: "THE PIT",
        floor: 5,
        start: (115, 53),
        fills: &[],
        legs: &[Leg {
            right: false,
            to: 14,
            below: 100,
        }],
        look: 0.0,
    },
];

//? The real floor with the scene's changes, her start, and nothing that would end the run.
pub fn cut(scene: &Scene, floor: LdtkLevel) -> LdtkLevel {
    let mut level = floor;
    let cols = level.cols;
    for &(x, y, w, h, value) in scene.fills {
        for row in y..(y + h).min(level.rows) {
            for col in x..(x + w).min(cols) {
                level.materials[row * cols + col] = value;
            }
        }
    }
    let tile = level.grid_size as f32;
    let solid = |l: &LdtkLevel, e: &LdtkEntity| {
        let col = (e.px[0] / tile) as usize;
        let row = ((e.px[1] - 1.0).max(0.0) / tile) as usize;
        matches!(l.materials.get(row * cols + col), Some(1..=3))
    };
    let kept: Vec<LdtkEntity> = level
        .entities
        .iter()
        .filter(|e| {
            !matches!(
                e.identifier.as_str(),
                "PlayerStart" | "Exit" | "Unlock" | "Offering" | "SwingBell"
            ) && LdtkLevel::field(e, "kind").as_deref() != Some("Warden")
                && !solid(&level, e)
        })
        .cloned()
        .collect();
    level.entities = kept;
    let (col, row) = scene.start;
    level.entities.push(LdtkEntity {
        identifier: "PlayerStart".to_string(),
        px: [col as f32 * tile + tile / 2.0, (row + 1) as f32 * tile],
        size: [tile, tile * 2.0],
        fields: Vec::new(),
    });
    level.identifier = format!("{CUT}{}", level.identifier);
    level
}

//? Recent frame times, for the numbers an average hides: the 1% low and the slowest frame.
#[derive(Debug, Clone)]
pub struct Frames {
    ms: VecDeque<f32>,
    keep: usize,
}

impl Frames {
    pub fn new(keep: usize) -> Self {
        Self {
            ms: VecDeque::new(),
            keep,
        }
    }

    pub fn push(&mut self, ms: f32) {
        if self.ms.len() == self.keep {
            self.ms.pop_front();
        }
        self.ms.push_back(ms);
    }

    pub fn clear(&mut self) {
        self.ms.clear();
    }

    pub fn len(&self) -> usize {
        self.ms.len()
    }

    pub fn average_fps(&self) -> f32 {
        let total: f32 = self.ms.iter().sum();
        if total > 0.0 {
            1000.0 * self.ms.len() as f32 / total
        } else {
            0.0
        }
    }

    pub fn slowest_ms(&self) -> f32 {
        self.ms.iter().copied().fold(0.0, f32::max)
    }

    //? The frame rate of the slowest 1% of frames.
    pub fn one_percent_low(&self) -> f32 {
        if self.ms.is_empty() {
            return 0.0;
        }
        let mut sorted: Vec<f32> = self.ms.iter().copied().collect();
        sorted.sort_by(|a, b| b.total_cmp(a));
        let worst = sorted.len().div_ceil(100);
        let mean = sorted[..worst].iter().sum::<f32>() / worst as f32;
        if mean > 0.0 { 1000.0 / mean } else { 0.0 }
    }
}

//? The benchmark: she runs a stretch of each floor on her own while every frame is counted.
//? The first moments of each, while it is painted and comes out of the dark, are not.
pub struct Bench {
    pub elapsed: f32,
    pub scene: usize,
    leg: usize,
    scene_time: f32,
    //* Frames still to pass over after a scene is put in: its painting lands in one of them.
    settle: u8,
    frames: Frames,
    update_ms: f64,
    draw_ms: f64,
    sprites: u64,
    most_sprites: usize,
    //* Each scene's frames and their total time, in milliseconds.
    floors: Vec<(usize, f32)>,
    //* For a stretch she cannot get on with: where she was, and how long she has been there.
    was: (f32, f32),
    still: f32,
    hop: f32,
    stalled: bool,
}

//? What the benchmark found, for the results board.
#[derive(Debug, Clone, PartialEq)]
pub struct Results {
    pub finished: bool,
    pub seconds: f32,
    pub frames: usize,
    pub average_fps: f32,
    pub one_percent_low: f32,
    pub slowest_ms: f32,
    pub average_ms: f32,
    pub update_ms: f32,
    pub draw_ms: f32,
    pub sprites: usize,
    pub most_sprites: usize,
    pub floors: Vec<(&'static str, f32)>,
}

impl Results {
    //? The board's lines: a name and its figure.
    pub fn lines(&self) -> Vec<(&'static str, String)> {
        vec![
            ("AVERAGE FPS", format!("{:.0}", self.average_fps)),
            ("1% LOW", format!("{:.0} FPS", self.one_percent_low)),
            ("SLOWEST FRAME", format!("{:.1} MS", self.slowest_ms)),
            ("AVERAGE FRAME", format!("{:.2} MS", self.average_ms)),
            ("UPDATE", format!("{:.2} MS", self.update_ms)),
            ("DRAW", format!("{:.2} MS", self.draw_ms)),
            ("SPRITES", self.sprites.to_string()),
            ("MOST SPRITES", self.most_sprites.to_string()),
            (
                if self.finished {
                    "RUN"
                } else {
                    "RUN - CUT SHORT"
                },
                format!("{:.1} S - {} FRAMES", self.seconds, self.frames),
            ),
        ]
    }

    //? Each floor's average frame rate, for the board's other side.
    pub fn by_floor(&self) -> Vec<(&'static str, String)> {
        self.floors
            .iter()
            .map(|(name, fps)| (*name, format!("{fps:.0}")))
            .collect()
    }
}

//? Longest any one floor's stretch may take; past it she is moved on to the next.
pub const SCENE_LONGEST: f32 = 40.0;
const BENCH_WARMUP: f32 = 0.6;
//? How long she may stand against something before she jumps.
const STUCK: f32 = 0.3;

//? What happens after this frame of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Run,
    Scene(usize),
    Done,
}

//? What she holds this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hold {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub attack: bool,
}

impl Default for Bench {
    fn default() -> Self {
        Self::new()
    }
}

impl Bench {
    pub fn new() -> Self {
        Self {
            elapsed: 0.0,
            scene: 0,
            leg: 0,
            scene_time: 0.0,
            settle: 2,
            //* Four minutes at 240 frames a second.
            frames: Frames::new(57_600),
            update_ms: 0.0,
            draw_ms: 0.0,
            sprites: 0,
            most_sprites: 0,
            floors: vec![(0, 0.0); SCENES.len()],
            was: (0.0, 0.0),
            still: 0.0,
            hop: 0.0,
            stalled: false,
        }
    }

    //? Count one frame. `dt` is this frame's time in seconds.
    pub fn record(&mut self, dt: f32, perf: FrameStats) {
        if self.settle > 0 {
            self.settle -= 1;
            return;
        }
        self.elapsed += dt;
        self.scene_time += dt;
        if self.scene_time < BENCH_WARMUP {
            return;
        }
        let ms = dt * 1000.0;
        self.frames.push(ms);
        let floor = &mut self.floors[self.scene];
        floor.0 += 1;
        floor.1 += ms;
        self.update_ms += f64::from(perf.update_ms);
        self.draw_ms += f64::from(perf.draw_ms);
        self.sprites += perf.sprites as u64;
        self.most_sprites = self.most_sprites.max(perf.sprites);
    }

    //? What she holds now, standing at `at` in world pixels: the way of this stretch, a jump
    //? when she has stood against something, and a swing now and then for the sparks.
    pub fn drive(&mut self, dt: f32, at: (f32, f32)) -> Hold {
        if self.scene_time < BENCH_WARMUP * 0.5 {
            self.was = at;
            return Hold::default();
        }
        let Some(leg) = SCENES[self.scene].legs.get(self.leg) else {
            return Hold::default();
        };
        let moved = (at.0 - self.was.0).abs() + (at.1 - self.was.1).abs();
        self.was = at;
        self.still = if moved < 0.5 { self.still + dt } else { 0.0 };
        if self.still > STUCK {
            self.still = 0.0;
            self.hop = 0.35;
        }
        self.hop = (self.hop - dt).max(0.0);
        let t = self.scene_time;
        Hold {
            left: !leg.right,
            right: leg.right,
            jump: self.hop > 0.0,
            attack: (t + 0.2) % 0.7 < 0.08,
        }
    }

    //? Whether she is through this stretch, and what comes next. `cell` is where she is,
    //? in the scene's cells.
    pub fn progress(&mut self, cell: (f32, f32)) -> Next {
        let scene = &SCENES[self.scene];
        if let Some(leg) = scene.legs.get(self.leg) {
            let along = if leg.right {
                cell.0 >= leg.to as f32
            } else {
                cell.0 <= leg.to as f32
            };
            if along && cell.1 >= leg.below as f32 {
                self.leg += 1;
            }
        }
        let late = self.scene_time > SCENE_LONGEST;
        if self.leg < scene.legs.len() && !late {
            return Next::Run;
        }
        self.stalled |= late;
        if self.scene + 1 < SCENES.len() {
            self.scene += 1;
            self.leg = 0;
            self.scene_time = 0.0;
            self.settle = 2;
            self.still = 0.0;
            self.hop = 0.0;
            Next::Scene(self.scene)
        } else {
            Next::Done
        }
    }

    pub fn results(&self) -> Results {
        let n = self.frames.len();
        let per = |total: f64| {
            if n > 0 {
                (total / n as f64) as f32
            } else {
                0.0
            }
        };
        let total_ms: f32 = self.frames.ms.iter().sum();
        Results {
            finished: !self.stalled,
            seconds: total_ms / 1000.0,
            frames: n,
            average_fps: self.frames.average_fps(),
            one_percent_low: self.frames.one_percent_low(),
            slowest_ms: self.frames.slowest_ms(),
            average_ms: if n > 0 { total_ms / n as f32 } else { 0.0 },
            update_ms: per(self.update_ms),
            draw_ms: per(self.draw_ms),
            sprites: if n > 0 {
                (self.sprites / n as u64) as usize
            } else {
                0
            },
            most_sprites: self.most_sprites,
            floors: SCENES
                .iter()
                .zip(&self.floors)
                .map(|(scene, &(count, ms))| {
                    let fps = if ms > 0.0 {
                        1000.0 * count as f32 / ms
                    } else {
                        0.0
                    };
                    (scene.name, fps)
                })
                .collect(),
        }
    }
}

//? What she is doing this tick, for the debug box.
pub struct Readout {
    pub state: String,
    pub phase: String,
    pub combat_move: String,
    pub frame: u16,
    pub invincible: bool,
    pub wall: Option<&'static str>,
    pub dash_ready: u8,
    pub dash_progress: f32,
    pub air_dashed: bool,
    pub wall_grab: u16,
    pub grapple: Option<engine::Vec2>,
    pub buffered: usize,
}

pub struct Panel<'a> {
    pub physics: &'a mut PhysicsConfig,
    pub scene: &'a mut GameScene,
    pub audio: &'a mut AudioManager,
    pub perf: FrameStats,
    pub frames: &'a Frames,
    pub readout: Readout,
    pub note: &'a mut Option<String>,
    pub pending_audio: &'a mut Vec<UiAudioEvent>,
}

//? The tuning panel: everything that moves her and the camera, live, over the playground.
pub fn tuning_panel(ctx: &egui::Context, p: Panel<'_>) {
    let Panel {
        physics,
        scene,
        audio,
        perf,
        frames,
        readout,
        note,
        pending_audio,
    } = p;
    let theme = journey_ui::theme();
    let area = ctx.available_rect();
    let width = 300.0f32.min(area.width() * 0.4);

    egui::Window::new(
        egui::RichText::new("TUNING")
            .font(egui::FontId::new(16.0, egui::FontFamily::Monospace))
            .strong()
            .color(theme.text),
    )
    .id(egui::Id::new("workshop_tuning"))
    .default_width(width)
    .default_height(area.height() - 84.0)
    // Below the FPS counter, which sits in the top right corner.
    .default_pos([area.right() - width - 16.0, area.top() + 48.0])
    .constrain(true)
    .collapsible(true)
    .show(ctx, |ui| {
        let scale = (ui.ctx().viewport_rect().height() / 1080.0).clamp(0.6, 1.0);
        egui::ScrollArea::vertical()
            .max_height(area.height() - 130.0)
            .show(ui, |ui| {
                section(ui, "Performance", true, |ui| {
                    performance(ui, perf, frames, scale);
                });
                section(ui, "Debug", false, |ui| {
                    let mut toggle = |ui: &mut egui::Ui, on: &mut bool, label: &str| {
                        let r = journey_ui::toggle(ui, on, label, scale);
                        r.with_checkbox_sound(*on, pending_audio);
                    };
                    toggle(ui, &mut scene.show_collision_box, "Collision boxes");
                    toggle(ui, &mut scene.show_combat, "Combat state");
                    toggle(ui, &mut scene.show_dead_zone, "Camera dead zone");
                    ui.add_space(4.0);
                    journey_ui::divider(ui);
                    debug_readout(ui, &readout, scale);
                });
                section(ui, "Movement", false, |ui| movement(ui, physics, scale));
                section(ui, "Jump", false, |ui| jump(ui, physics, scale));
                section(ui, "Dash", false, |ui| dash(ui, physics, scale));
                section(ui, "Wall", false, |ui| wall(ui, physics, scale));
                section(ui, "Grapple", false, |ui| grapple(ui, physics, scale));
                section(ui, "Camera", false, |ui| {
                    camera(ui, &mut scene.camera, scale)
                });
                section(ui, "Audio", false, |ui| sound(ui, audio, scale));

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let size = [ui.available_width() * 0.48, 30.0 * scale];
                    if ui
                        .add_sized(size, journey_ui::command_button("Reset", false, scale))
                        .clicked()
                    {
                        *physics = PhysicsConfig::default();
                        scene.camera = CameraTuning::default();
                        *note = Some("Back to the defaults.".to_string());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    if ui
                        .add_sized(
                            size,
                            journey_ui::command_button("Save as defaults", false, scale),
                        )
                        .clicked()
                    {
                        *note = Some(match save_defaults(physics, &scene.camera) {
                            Ok(0) => "Nothing differs from the defaults.".to_string(),
                            Ok(n) => format!("Saved {n} values. They take hold on the next build."),
                            Err(e) => e,
                        });
                    }
                });
                if let Some(text) = note.as_deref() {
                    ui.label(journey_ui::muted(text, 12.0 * scale));
                }
            });
    });
}

fn section(ui: &mut egui::Ui, title: &str, open: bool, add: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(journey_ui::command_label(title, 13.0))
        .id_salt(title)
        .default_open(open)
        .show(ui, add);
}

fn performance(ui: &mut egui::Ui, perf: FrameStats, frames: &Frames, scale: f32) {
    let theme = journey_ui::theme();
    let kv = |ui: &mut egui::Ui, k: &str, v: String| journey_ui::key_value(ui, k, v, scale);
    kv(ui, "FPS", format!("{:.1}", perf.fps));
    kv(ui, "Average", format!("{:.1}", perf.avg_fps));
    kv(ui, "1% low", format!("{:.1}", frames.one_percent_low()));
    kv(ui, "Frame", format!("{:.2} ms", perf.frame_time_ms));
    kv(
        ui,
        "Average frame",
        format!("{:.2} ms", perf.avg_frame_time_ms),
    );
    kv(
        ui,
        "Slowest frame",
        format!("{:.2} ms", frames.slowest_ms()),
    );
    kv(ui, "Update", format!("{:.2} ms", perf.update_ms));
    kv(ui, "Draw", format!("{:.2} ms", perf.draw_ms));
    kv(ui, "Sprites", perf.sprites.to_string());
    kv(
        ui,
        "Fixed steps",
        format!("{}/{}", perf.fixed_steps, perf.max_fixed_steps),
    );
    let debt = format!("{:.2} ms", perf.fixed_debt_ms);
    if perf.hit_fixed_step_cap {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("STEP DEBT")
                    .font(egui::FontId::new(12.0 * scale, egui::FontFamily::Monospace))
                    .color(theme.accent),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(debt)
                        .font(egui::FontId::new(12.0 * scale, egui::FontFamily::Monospace))
                        .strong()
                        .color(theme.accent),
                );
            });
        });
    } else {
        kv(ui, "Step debt", debt);
    }
    ui.label(journey_ui::muted(
        format!("Over the last {} frames.", frames.len()),
        11.0 * scale,
    ));
}

fn debug_readout(ui: &mut egui::Ui, r: &Readout, scale: f32) {
    let kv = |ui: &mut egui::Ui, k: &str, v: String| journey_ui::key_value(ui, k, v, scale);
    kv(ui, "State", r.state.clone());
    kv(ui, "Phase", r.phase.clone());
    kv(ui, "Move", r.combat_move.clone());
    kv(ui, "Frame", r.frame.to_string());
    kv(ui, "I-frames", yes_no(r.invincible));
    kv(ui, "Wall", r.wall.unwrap_or("-").to_string());
    let dash = if r.dash_ready > 0 {
        format!("{} ready", r.dash_ready)
    } else {
        format!("{:.0}%", r.dash_progress * 100.0)
    };
    kv(ui, "Dash", dash);
    kv(ui, "Air dash used", yes_no(r.air_dashed));
    kv(ui, "Wall grab", format!("{} ticks", r.wall_grab));
    kv(
        ui,
        "Grapple",
        r.grapple
            .map_or("-".to_string(), |g| format!("{:.0}, {:.0}", g.x, g.y)),
    );
    kv(ui, "Input buffer", r.buffered.to_string());
}

fn yes_no(b: bool) -> String {
    if b { "yes" } else { "no" }.to_string()
}

fn whole(v: f32) -> String {
    format!("{v:.0}")
}

fn movement(ui: &mut egui::Ui, c: &mut PhysicsConfig, s: f32) {
    journey_ui::slider_f32(
        ui,
        "Run speed",
        &mut c.movement_speed,
        50.0..=1200.0,
        s,
        whole,
    );
    journey_ui::slider_f32_log(
        ui,
        "Acceleration",
        &mut c.acceleration,
        100.0..=20000.0,
        s,
        whole,
    );
    journey_ui::slider_f32_log(
        ui,
        "Ground decel",
        &mut c.ground_decel,
        100.0..=20000.0,
        s,
        whole,
    );
    journey_ui::slider_f32_log(ui, "Air decel", &mut c.air_decel, 10.0..=5000.0, s, whole);
    journey_ui::slider_f32(
        ui,
        "Grounding force",
        &mut c.grounding_force,
        0.0..=200.0,
        s,
        whole,
    );
}

fn jump(ui: &mut egui::Ui, c: &mut PhysicsConfig, s: f32) {
    journey_ui::slider_f32(
        ui,
        "Jump power",
        &mut c.jump_power,
        100.0..=1500.0,
        s,
        whole,
    );
    journey_ui::slider_f32_log(ui, "Gravity", &mut c.gravity, 10.0..=5000.0, s, whole);
    journey_ui::slider_f32(
        ui,
        "Early release gravity",
        &mut c.jump_end_early_gravity_mod,
        1.0..=10.0,
        s,
        |v| format!("{v:.2}"),
    );
    journey_ui::slider_f32(
        ui,
        "Max fall speed",
        &mut c.max_fall_speed,
        50.0..=2000.0,
        s,
        whole,
    );
    journey_ui::slider_u16(ui, "Coyote ticks", &mut c.coyote_ticks, 0..=20, s);
    journey_ui::slider_u16(ui, "Jump buffer ticks", &mut c.jump_buffer_ticks, 0..=20, s);
}

fn dash(ui: &mut egui::Ui, c: &mut PhysicsConfig, s: f32) {
    journey_ui::slider_f32_log(
        ui,
        "Dash speed",
        &mut c.dash_speed,
        100.0..=3000.0,
        s,
        whole,
    );
    journey_ui::slider_u16(ui, "Dash ticks", &mut c.dash_duration_frames, 1..=30, s);
}

fn wall(ui: &mut egui::Ui, c: &mut PhysicsConfig, s: f32) {
    journey_ui::slider_f32(
        ui,
        "Slide speed",
        &mut c.wall_slide_speed,
        5.0..=200.0,
        s,
        whole,
    );
    journey_ui::slider_f32(
        ui,
        "Wall jump out",
        &mut c.wall_jump_power_x,
        50.0..=800.0,
        s,
        whole,
    );
    journey_ui::slider_f32(
        ui,
        "Wall jump up",
        &mut c.wall_jump_power_y,
        100.0..=1000.0,
        s,
        whole,
    );
    journey_ui::slider_u16(
        ui,
        "Grab timeout ticks",
        &mut c.wall_grab_timeout_ticks,
        5..=120,
        s,
    );
    journey_ui::slider_u16(
        ui,
        "Jump lock ticks",
        &mut c.wall_jump_lock_ticks,
        5..=60,
        s,
    );
}

fn grapple(ui: &mut egui::Ui, c: &mut PhysicsConfig, s: f32) {
    journey_ui::slider_f32(
        ui,
        "Pull speed",
        &mut c.grapple_pull_speed,
        50.0..=2000.0,
        s,
        whole,
    );
    journey_ui::slider_f32(
        ui,
        "Slingshot force",
        &mut c.grapple_slingshot_force,
        50.0..=2000.0,
        s,
        whole,
    );
    journey_ui::slider_u16(
        ui,
        "Slingshot ticks",
        &mut c.grapple_slingshot_ticks,
        1..=30,
        s,
    );
    journey_ui::slider_f32(
        ui,
        "Bounce out",
        &mut c.grapple_bounce_velocity_x,
        100.0..=1500.0,
        s,
        whole,
    );
    journey_ui::slider_f32(
        ui,
        "Bounce up",
        &mut c.grapple_bounce_velocity_y,
        -1500.0..=0.0,
        s,
        whole,
    );
}

fn camera(ui: &mut egui::Ui, c: &mut CameraTuning, s: f32) {
    journey_ui::slider_f32(ui, "Lookahead", &mut c.lookahead_x, 0.0..=160.0, s, whole);
    journey_ui::slider_f32(
        ui,
        "Dead zone across",
        &mut c.dead_zone_x,
        0.0..=240.0,
        s,
        whole,
    );
    journey_ui::slider_f32(
        ui,
        "Dead zone up",
        &mut c.dead_zone_y,
        0.0..=240.0,
        s,
        whole,
    );
    journey_ui::slider_f32(
        ui,
        "Vertical bias",
        &mut c.vertical_bias,
        -120.0..=120.0,
        s,
        whole,
    );
    journey_ui::slider_f32(
        ui,
        "Follow speed",
        &mut c.catchup_speed,
        1.0..=30.0,
        s,
        |v| format!("{v:.1}"),
    );
}

//? Ambience, effects and the menus' own sounds. Players set master and music in Settings.
fn sound(ui: &mut egui::Ui, audio: &mut AudioManager, s: f32) {
    let pct = |v: f32| format!("{:.0}%", v * 100.0);
    let mut ambience = audio.ambience_volume() as f32;
    if journey_ui::slider_f32(ui, "Ambience", &mut ambience, 0.0..=1.0, s, pct).changed() {
        audio.set_ambience_volume(ambience as f64);
    }
    let mut effects = audio.sfx_volume() as f32;
    if journey_ui::slider_f32(ui, "Effects", &mut effects, 0.0..=1.0, s, pct).changed() {
        audio.set_sfx_volume(effects as f64);
    }
    let mut menus = audio.ui_volume() as f32;
    if journey_ui::slider_f32(ui, "Menu sounds", &mut menus, 0.0..=1.0, s, pct).changed() {
        audio.set_ui_volume(menus as f64);
    }
    ui.label(journey_ui::muted(
        "These last until the game closes.",
        11.0 * s,
    ));
    //? On the web the sound tools open beside the game.
    #[cfg(target_arch = "wasm32")]
    {
        ui.add_space(6.0);
        let size = [ui.available_width(), 28.0 * s];
        if ui
            .add_sized(
                size,
                journey_ui::command_button("Open synthesizer", false, s),
            )
            .clicked()
        {
            crate::start_sequence::open_resonance_panel();
        }
    }
}

//? Write the tuned values back into the source as the new defaults. Only values that differ
//? are touched. The game has to run from the repository for the files to be found.
#[cfg(not(target_arch = "wasm32"))]
fn save_defaults(p: &PhysicsConfig, camera: &CameraTuning) -> Result<usize, String> {
    const CONFIG: &str = "game/src/config.rs";
    const SCENE: &str = "game/src/scene.rs";
    let d = PhysicsConfig::default();
    let f = |v: f32| Value::Float(v);
    let t = |v: u16| Value::Ticks(v);
    let consts: [(&str, Value, Value); 22] = [
        ("GRAVITY", f(p.gravity), f(d.gravity)),
        ("MAX_FALL_SPEED", f(p.max_fall_speed), f(d.max_fall_speed)),
        ("MOVEMENT_SPEED", f(p.movement_speed), f(d.movement_speed)),
        ("ACCELERATION", f(p.acceleration), f(d.acceleration)),
        ("GROUND_DECEL", f(p.ground_decel), f(d.ground_decel)),
        ("AIR_DECEL", f(p.air_decel), f(d.air_decel)),
        (
            "GROUNDING_FORCE",
            f(p.grounding_force),
            f(d.grounding_force),
        ),
        ("JUMP_POWER", f(p.jump_power), f(d.jump_power)),
        (
            "JUMP_END_EARLY_GRAVITY_MOD",
            f(p.jump_end_early_gravity_mod),
            f(d.jump_end_early_gravity_mod),
        ),
        ("COYOTE_TICKS", t(p.coyote_ticks), t(d.coyote_ticks)),
        (
            "JUMP_BUFFER_TICKS",
            t(p.jump_buffer_ticks),
            t(d.jump_buffer_ticks),
        ),
        ("DASH_SPEED", f(p.dash_speed), f(d.dash_speed)),
        (
            "DASH_DURATION_TICKS",
            t(p.dash_duration_frames),
            t(d.dash_duration_frames),
        ),
        (
            "WALL_SLIDE_SPEED",
            f(p.wall_slide_speed),
            f(d.wall_slide_speed),
        ),
        (
            "WALL_JUMP_POWER_X",
            f(p.wall_jump_power_x),
            f(d.wall_jump_power_x),
        ),
        (
            "WALL_JUMP_POWER_Y",
            f(p.wall_jump_power_y),
            f(d.wall_jump_power_y),
        ),
        (
            "WALL_GRAB_TIMEOUT_TICKS",
            t(p.wall_grab_timeout_ticks),
            t(d.wall_grab_timeout_ticks),
        ),
        (
            "WALL_JUMP_LOCK_TICKS",
            t(p.wall_jump_lock_ticks),
            t(d.wall_jump_lock_ticks),
        ),
        (
            "GRAPPLE_PULL_SPEED",
            f(p.grapple_pull_speed),
            f(d.grapple_pull_speed),
        ),
        (
            "GRAPPLE_SLINGSHOT_FORCE",
            f(p.grapple_slingshot_force),
            f(d.grapple_slingshot_force),
        ),
        (
            "GRAPPLE_SLINGSHOT_TICKS",
            t(p.grapple_slingshot_ticks),
            t(d.grapple_slingshot_ticks),
        ),
        (
            "GRAPPLE_BOUNCE_VELOCITY_X",
            f(p.grapple_bounce_velocity_x),
            f(d.grapple_bounce_velocity_x),
        ),
    ];
    let bounce_y = (
        "GRAPPLE_BOUNCE_VELOCITY_Y",
        f(p.grapple_bounce_velocity_y),
        f(d.grapple_bounce_velocity_y),
    );
    let missing = |path: &str, e: std::io::Error| {
        format!("Couldn't open {path} ({e}). Run the game from the repository folder.")
    };

    let mut changed = 0;
    let mut text = std::fs::read_to_string(CONFIG).map_err(|e| missing(CONFIG, e))?;
    for (name, now, was) in consts.into_iter().chain([bounce_y]) {
        if now != was {
            text = set_const(&text, name, now)?;
            changed += 1;
        }
    }

    let c = CameraTuning::default();
    let fields = [
        ("lookahead_x", camera.lookahead_x, c.lookahead_x),
        ("dead_zone_x", camera.dead_zone_x, c.dead_zone_x),
        ("dead_zone_y", camera.dead_zone_y, c.dead_zone_y),
        ("vertical_bias", camera.vertical_bias, c.vertical_bias),
        ("catchup_speed", camera.catchup_speed, c.catchup_speed),
    ];
    let mut scene = None;
    if fields.iter().any(|(_, now, was)| now != was) {
        let mut s = std::fs::read_to_string(SCENE).map_err(|e| missing(SCENE, e))?;
        for (name, now, was) in fields {
            if now != was {
                s = set_camera_field(&s, name, now)?;
                changed += 1;
            }
        }
        scene = Some(s);
    }

    if changed > 0 {
        std::fs::write(CONFIG, text).map_err(|e| format!("Couldn't write {CONFIG}: {e}"))?;
        if let Some(s) = scene {
            std::fs::write(SCENE, s).map_err(|e| format!("Couldn't write {SCENE}: {e}"))?;
        }
    }
    Ok(changed)
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq)]
enum Value {
    Float(f32),
    Ticks(u16),
}

//? A number as Rust source: at most four decimals, always with a point.
#[cfg(not(target_arch = "wasm32"))]
fn literal(v: f32) -> String {
    let mut s = format!("{:.4}", v);
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.push('0');
    }
    if s == "-0.0" { "0.0".to_string() } else { s }
}

//? Replace the value of `pub const NAME: T = ...;`, keeping it in units when it was.
#[cfg(not(target_arch = "wasm32"))]
fn set_const(text: &str, name: &str, value: Value) -> Result<String, String> {
    let start = format!("pub const {name}: ");
    let at = text
        .find(&start)
        .ok_or_else(|| format!("{name} isn't in config.rs any more."))?;
    let eq = at + text[at..].find(" = ").ok_or("config.rs: no value")? + 3;
    let end = eq + text[eq..].find(';').ok_or("config.rs: no semicolon")?;
    let old = &text[eq..end];
    let new = match value {
        Value::Ticks(n) => n.to_string(),
        Value::Float(v) if old.contains("PIXELS_PER_UNIT") => {
            format!(
                "{} * PIXELS_PER_UNIT",
                literal(v / crate::config::PIXELS_PER_UNIT)
            )
        }
        Value::Float(v) => literal(v),
    };
    Ok(format!("{}{}{}", &text[..eq], new, &text[end..]))
}

//? Replace one field of `impl Default for CameraTuning`.
#[cfg(not(target_arch = "wasm32"))]
fn set_camera_field(text: &str, name: &str, value: f32) -> Result<String, String> {
    let block = text
        .find("impl Default for CameraTuning")
        .ok_or("scene.rs: the camera's defaults moved")?;
    let key = format!("{name}: ");
    let at = block
        + text[block..]
            .find(&key)
            .ok_or("scene.rs: camera field missing")?
        + key.len();
    let end = at + text[at..].find(',').ok_or("scene.rs: no comma")?;
    Ok(format!("{}{}{}", &text[..at], literal(value), &text[end..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_percent_low_is_the_slowest_frames() {
        let mut f = Frames::new(1000);
        for _ in 0..198 {
            f.push(10.0);
        }
        f.push(50.0);
        f.push(30.0);
        //* 200 frames: the worst 2 average 40 ms.
        assert!((f.one_percent_low() - 25.0).abs() < 0.01);
        assert_eq!(f.slowest_ms(), 50.0);
    }

    #[test]
    fn frames_keep_only_the_last() {
        let mut f = Frames::new(3);
        for ms in [1.0, 2.0, 3.0, 4.0] {
            f.push(ms);
        }
        assert_eq!(f.len(), 3);
        assert_eq!(f.slowest_ms(), 4.0);
    }

    #[test]
    fn consts_keep_their_units() {
        let src = "pub const JUMP_POWER: f32 = 37.5 * PIXELS_PER_UNIT;\npub const COYOTE_TICKS: u16 = 9;\npub const JUMP_END_EARLY_GRAVITY_MOD: f32 = 6.0;\n";
        let s = set_const(src, "JUMP_POWER", Value::Float(640.0)).unwrap();
        assert!(s.contains("JUMP_POWER: f32 = 40.0 * PIXELS_PER_UNIT;"));
        let s = set_const(&s, "COYOTE_TICKS", Value::Ticks(11)).unwrap();
        assert!(s.contains("COYOTE_TICKS: u16 = 11;"));
        let s = set_const(&s, "JUMP_END_EARLY_GRAVITY_MOD", Value::Float(4.25)).unwrap();
        assert!(s.contains("= 4.25;"));
    }

    #[test]
    fn workshop_levels_read() {
        let level = playground().expect("the playground reads");
        assert_eq!(
            level
                .entities
                .iter()
                .filter(|e| e.identifier == "PlayerStart")
                .count(),
            1
        );
        for scene in &SCENES {
            let floor = crate::level::Level::read_floor(scene.floor).expect("the floor reads");
            let cut = cut(scene, floor);
            let starts = cut
                .entities
                .iter()
                .filter(|e| e.identifier == "PlayerStart")
                .count();
            assert_eq!(starts, 1, "{}", scene.name);
            assert!(
                !cut.entities.iter().any(|e| e.identifier == "Exit"),
                "{}",
                scene.name
            );
        }
    }
}
