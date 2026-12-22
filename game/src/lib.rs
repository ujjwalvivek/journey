/**--------------------------------------------------------------------------------
 *!  Main game logic for Journey.
 *--------------------------------------------------------------------------------**/
pub mod anchor_bell;
pub mod animals;
pub mod art;
pub mod audio;
#[cfg(not(target_arch = "wasm32"))]
pub mod autoplay;
pub mod beat;
pub mod book;
mod bot;
pub mod combat;
pub mod config;
pub mod duel;
pub mod enemy;
pub mod entity;
pub mod entrance;
pub mod foley;
pub mod founder;
pub mod great_swing;
pub mod hammer;
pub mod hanging_bell;
pub mod input;
pub mod ldtk;
pub mod level;
pub mod met;
pub mod molten;
pub mod offering;
pub mod overture;
pub mod pages;
mod panel;
mod player;
pub mod pour;
pub mod projectile;
pub mod rigger;
pub mod rigging;
pub mod ripple;
pub mod rope;
pub mod save;
pub mod score;
pub mod screens;
pub mod surge;
pub mod tuning;
pub mod wader;
pub mod whirl;
use audio::{AudioAssets, AudioEvent};
use combat::moves::MoveDatabase;
use config::PhysicsConfig;
use enemy::Enemy;
use engine::egui;
use engine::{Context, FixedTime, GameApp};
use input::JourneyAction;
use level::{Level, PlatformType};
use player::Player;
use projectile::ProjectilePool;
use std::collections::{HashMap, HashSet};
mod scene;
mod start_sequence;
mod workshop;
use scene::GameScene;

//? How long before arriving at a staggered enemy an attack press still executes it.
const EXECUTE_WINDOW_TICKS: u64 = 15;
//? How far a strike reaches for a staggered enemy, and how close it brings her.
const SNAP_RANGE: f32 = 88.0;
const SNAP_DISTANCE: f32 = 14.0;
const SNAP_LEAP: f32 = 72.0;

//? How long the title takes to fade into play after BEGIN.
const TITLE_FADE_SECONDS: f32 = 0.8;
//? How long a floor's name stays stamped on screen when you enter it.
const FLOOR_TITLE_SECONDS: f32 = 3.5;
//? How long the button for the pages is held to go straight to the skills.
const HOLD_SECONDS: f32 = 0.35;
//? Ticks the line of her cut hangs in the air.
const CUT_SEEN: u8 = 14;
//? A move's stamp: the kit's name, the button and what it does (CAST.md gear list).
fn unlock_words(m: player::Move) -> (&'static str, screens::Button, &'static str) {
    use player::Move;
    use screens::Button;
    match m {
        Move::Hook => ("THE HOOK", Button::Grapple, "GRAPPLE"),
        Move::Dash => ("GREAVES", Button::Dash, "DASH"),
        Move::DownStrike => ("THE PAULDRON", Button::DownStrike, "STRIKE DOWN"),
        Move::Swing => ("THE LONG CAPE", Button::Grapple, "HOLD TO SWING"),
        Move::Through => ("THROUGH", Button::Dash, "DASH THROUGH A BLOW"),
        Move::Sling => ("THE SLING", Button::Grapple, "CATCH AND THROW"),
        Move::Note => ("THE LONG NOTE", Button::Note, "HOLD, THEN LET GO"),
    }
}

//? The line of her cut back through somebody: a long thin blade of light, widest in the
//? middle, closing from where she began.
fn draw_cut(ctx: &mut Context<JourneyAction>, from: engine::Vec2, to: engine::Vec2, age: u8) {
    let left = 1.0 - f32::from(age) / f32::from(CUT_SEEN);
    let [r, g, b] = art::world::TUNER_BLUE;
    let long = (to.x - from.x).abs();
    let dir = (to.x - from.x).signum();
    for i in 0..(long / 2.0) as i32 {
        let t = i as f32 * 2.0 / long.max(1.0);
        if t < (1.0 - left) * 0.9 {
            continue;
        }
        let thick = (6.0 * (t * std::f32::consts::PI).sin() * left).max(1.0);
        let at = engine::Vec2::new(from.x + dir * t * long, from.y + (to.y - from.y) * t);
        for (k, a) in [(1.0, 0.45), (0.4, 1.0)] {
            let h = (thick * k).max(1.0).round();
            let white = if k < 1.0 { 1.0 } else { 0.0f32 };
            ctx.draw_rect_additive_layer(
                engine::RenderLayer::Effects,
                (at - engine::Vec2::new(1.0, 3.0 + h / 2.0)).round(),
                engine::Vec2::new(2.0, h),
                [r.max(white), g.max(white), b.max(white), a * left],
            );
        }
    }
}

//? Floor names by LDtk level (LEVELS.md).
//? JOURNEY_BARE: the picture without menus or anything in its corners, for films.
pub(crate) fn bare() -> bool {
    static BARE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *BARE.get_or_init(|| std::env::var_os("JOURNEY_BARE").is_some())
}

fn floor_name(level_id: &str) -> Option<&'static str> {
    match level_id {
        "Floor1_BellTower" => Some("THE BELL TOWER"),
        "Floor2_TuningHall" => Some("THE TUNING HALL"),
        "Floor3_ChainShafts" => Some("THE CHAIN SHAFTS"),
        "Floor4_Furnaces" => Some("THE FURNACES"),
        "Floor5_CastingFloor" => Some("THE CASTING FLOOR"),
        "Floor6_Pit" => Some("THE PIT"),
        _ => None,
    }
}

//? Ticks since the rope parted, and since the bell landed.
#[derive(Debug, Clone, Copy, Default)]
struct Ending {
    t: u16,
    landed: Option<u16>,
}

//? From the bell landing: when it cracks, how long that takes, when the dark comes down, and
//? when it is all over. The note is nine seconds long and nothing talks over it.
const CRACKS: u16 = 210;
const CRACKING: u16 = 80;
const DARKENS: u16 = 400;
const OVER: u16 = 520;

#[derive(Default)]
struct FrameLog {
    count: u32,
    total: f32,
    worst: f32,
    slow: u32,
}

struct VfxBurst {
    position: engine::Vec2,
    timer: u16,
    max_timer: u16,
}

fn tile_cell(platform: &level::Platform) -> (i32, i32) {
    let pos = platform.aabb.top_left();
    ((pos.x / 16.0).round() as i32, (pos.y / 16.0).round() as i32)
}

fn render_platform_tile(
    ctx: &mut Context<JourneyAction>,
    platform: &level::Platform,
    solid_cells: &HashSet<(i32, i32)>,
) {
    let pos = platform.aabb.top_left();
    let size = platform.aabb.size;
    let cell = tile_cell(platform);
    let has_left = solid_cells.contains(&(cell.0 - 1, cell.1));
    let has_right = solid_cells.contains(&(cell.0 + 1, cell.1));
    let has_up = solid_cells.contains(&(cell.0, cell.1 - 1));
    let has_down = solid_cells.contains(&(cell.0, cell.1 + 1));

    match platform.platform_type {
        PlatformType::Floor | PlatformType::Crate => {
            ctx.draw_rect(pos, size, [0.045, 0.070, 0.060, 1.0]);
            if !has_up {
                ctx.draw_rect(pos, engine::Vec2::new(size.x, 3.0), [0.72, 0.64, 0.34, 1.0]);
                ctx.draw_rect_additive(
                    pos - engine::Vec2::new(0.0, 1.0),
                    engine::Vec2::new(size.x, 3.0),
                    [0.95, 0.72, 0.28, 0.16],
                );
            }
            if !has_down {
                ctx.draw_rect(
                    pos + engine::Vec2::new(0.0, size.y - 3.0),
                    engine::Vec2::new(size.x, 3.0),
                    [0.018, 0.026, 0.024, 1.0],
                );
            }
            if !has_left {
                ctx.draw_rect(pos, engine::Vec2::new(2.0, size.y), [0.13, 0.20, 0.16, 1.0]);
            }
            if !has_right {
                ctx.draw_rect(
                    pos + engine::Vec2::new(size.x - 2.0, 0.0),
                    engine::Vec2::new(2.0, size.y),
                    [0.018, 0.028, 0.026, 1.0],
                );
            }
        }
        PlatformType::Wall => {
            ctx.draw_rect(pos, size, [0.035, 0.052, 0.050, 1.0]);
            if !has_left {
                ctx.draw_rect(pos, engine::Vec2::new(3.0, size.y), [0.22, 0.38, 0.31, 1.0]);
            }
            if !has_right {
                ctx.draw_rect(
                    pos + engine::Vec2::new(size.x - 3.0, 0.0),
                    engine::Vec2::new(3.0, size.y),
                    [0.014, 0.022, 0.020, 1.0],
                );
            }
            if !has_up {
                ctx.draw_rect(pos, engine::Vec2::new(size.x, 2.0), [0.52, 0.62, 0.42, 1.0]);
            }
            if !has_down {
                ctx.draw_rect(
                    pos + engine::Vec2::new(0.0, size.y - 2.0),
                    engine::Vec2::new(size.x, 2.0),
                    [0.014, 0.022, 0.020, 1.0],
                );
            }
        }
        PlatformType::OneWay => {
            ctx.draw_rect(pos, size, [0.17, 0.27, 0.22, 1.0]);
            ctx.draw_rect(
                pos - engine::Vec2::new(0.0, 1.0),
                engine::Vec2::new(size.x, 2.0),
                [0.80, 0.68, 0.34, 1.0],
            );
            ctx.draw_rect_additive(
                pos - engine::Vec2::new(0.0, 2.0),
                engine::Vec2::new(size.x, 4.0),
                [0.90, 0.60, 0.22, 0.12],
            );
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameState {
    //? The title over the live tower; `leave` counts the fade into play after BEGIN.
    Title { leave: Option<f32> },
    //? The full screen: the tree, the book and the settings (pages.rs).
    Pages { from: pages::Opened },
    //? Developer tools: tuning and the benchmark.
    Workshop,
    //? After the last floor there is: credits over the tower.
    End,
    //? Two lines before the title, which finishes the second (art/splash.rs).
    Splash,
    //? Unreachable since step 6: the title and the Workshop replaced it. Kept on purpose, not
    //? deleted (Vivek's call); see docs/steps/06-ui.md.
    StartMenu { animation_progress: f32 },
    InGame,
    Paused,
    //? The benchmark's figures, over the level it ran.
    Results,
}

//? How far the great bell swings in the benchmark's pit, as in the founder's second half.
const PIT_SWING: f32 = 0.22;

//? The main game state
//* @param player: The player character with position, velocity, and animation state
//* @param level: The current level, which handles procedural platform generation
//* @param camera_x: The horizontal offset for the camera to create a smooth follow effect
pub struct JourneyGame {
    pub(crate) player: Player,
    enemies: Vec<Enemy>,
    projectiles: ProjectilePool,
    pub(crate) level: Level,
    camera_x: f32,
    camera_y: f32,
    prev_camera_x: f32,
    prev_camera_y: f32,
    scene: GameScene,
    pub(crate) physics_config: PhysicsConfig,
    enemy_move_db: MoveDatabase,
    warden_move_db: MoveDatabase,
    molten: molten::Molten,
    initial_screen_height: f32,
    screen_initialized: bool,
    init_frame_count: u32,
    //? Fixed-tick clock: the beat and hitstop (beat.rs).
    clock: beat::GameClock,
    //? The floor drawn in code (step 3); None for ASCII levels.
    world_art: Option<art::world::WorldArt>,
    //? Other floors already painted, by floor, and the one being painted.
    stored_art: HashMap<usize, art::world::WorldArt>,
    #[cfg(not(target_arch = "wasm32"))]
    painting: Option<(usize, std::thread::JoinHandle<art::world::Painted>)>,
    //* On the web, a piece at a time between frames; `None` for a level that is no floor.
    #[cfg(target_arch = "wasm32")]
    painting: Option<(Option<usize>, art::world::Painting)>,
    //* When the last frame's work between frames began: how long frames take here.
    #[cfg(target_arch = "wasm32")]
    last_frame: Option<instant::Instant>,
    //? The descent CONTINUE picks up (saved).
    run: Option<save::Run>,
    //? Who she has met this descent, and how it ended.
    met: met::Met,
    //? Fallen workers on their way back to their places, once those are out of sight.
    returning: Vec<usize>,
    //? The tower behind the credits, while they show.
    tower: Option<art::tower::Tower>,
    //? Seconds since the hatch fell open.
    hatch_t: f32,
    //? Between floors: from leaving one until her feet touch the next.
    falling_in: bool,
    //? How thick the embers are, 0 to 1; it follows her depth slowly.
    ember_depth: f32,
    tuner: art::tuner::Tuner,
    //? Floor 5's Warden wears the same figure (duel.rs), and fights the last of it in the dark.
    listener: art::tuner::Tuner,
    //* She was parrying last tick: only the start of a parry draws a Moulder.
    was_parrying: bool,
    hush: f32,
    //? The small animals of this floor, and what has rung or fallen since they last heard.
    animals: Option<animals::Animals>,
    noises: Vec<(engine::Vec2, f32)>,
    //* Light off the last blow that met a blade, going out.
    spark: f32,
    //? Seconds of play shown, for animated art.
    art_time: f32,
    menu_time: f32,
    was_playing: bool,
    was_sliding: bool,
    //? Dev mode (the Workshop plate on the title): JOURNEY_DEV=1 or F1.
    dev_ui: bool,
    //? The workshop level she is in, and the floor to put back when she leaves it.
    workshop: Option<workshop::Place>,
    workshop_from: usize,
    //? The one being painted for her, and the benchmark's stretches still to come.
    getting_ready: Option<workshop::GettingReady>,
    bench_floors: std::collections::VecDeque<(ldtk::LdtkLevel, art::world::WorldArt)>,
    //? Recent frame times for the tuning panel, and the panel.
    frames: workshop::Frames,
    tuning: panel::Tuning,
    //? The benchmark while it runs.
    bench: Option<workshop::Bench>,
    //? The frame limit to put back after it.
    kept_fps: u32,
    //? JOURNEY_BENCH=1 starts it at once (tools/play/bench.sh), JOURNEY_TUNING=1 the
    //? drawing floor (or a group's name, to have it open).
    #[cfg(not(target_arch = "wasm32"))]
    bench_asked: bool,
    //? Title, pause and settings plates; the game's pixel font.
    menus: screens::Menus,
    font: art::font::Font,
    title_art: art::title::TitleArt,
    splash_art: art::splash::Splash,
    //? A button was down on the last frame of the splash: a held one skips nothing.
    splash_held: bool,
    overture: overture::Overture,
    //? Great bells on chains that can be cut down (the Warden's hall).
    great_bells: Vec<hanging_bell::HangingBell>,
    //? The one over the founder's pit that she stands on, and whether she is on it or over it.
    great_swing: Option<great_swing::GreatSwing>,
    //* The sheet it is painted on. After the floor's own art, or it would lie behind it.
    great_art: Option<usize>,
    riding: bool,
    over_swing: bool,
    //* Ticks left in which she cannot land on it again, having just left it.
    off_swing: u16,
    bell_struck: bool,
    //? A boss on its way in, the first time.
    entrance: Option<entrance::Entrance>,
    //? The rope is cut: the bell falls, rings and cracks.
    ending: Option<Ending>,
    //? Chains moving in the depth of the tower, and how far each anchor's bell has swung
    //? (angle, angular speed).
    hangings: Option<art::hangings::Hangings>,
    rigging: rigging::Rigging,
    hammers: Vec<hammer::Hammer>,
    pours: Vec<pour::Pour>,
    surges: Vec<surge::Surge>,
    //? Her long note on its way, and the hook out to a piece of metal: where, and how long ago.
    ripple: Option<ripple::Ripple>,
    //? Let go, and the whole room holding its breath for it.
    note_due: bool,
    //? Seconds since it went off, and how near the view has come while it gathers.
    boom: Option<f32>,
    near: f32,
    whirl: Option<whirl::Whirl>,
    //? The line of her cut: from, to, and ticks since she finished it.
    cut_line: Option<(engine::Vec2, engine::Vec2, u8)>,
    offering: Option<offering::Offering>,
    //? Seconds since the floor's name was stamped on screen, while it shows.
    floor_title_t: Option<f32>,
    //? How dark the view still is after a floor was started from the pages: 1 to 0.
    out_of_dark: f32,
    //? Unlocks already taken this run (indices into level.unlocks).
    collected: Vec<usize>,
    //? Shrines rung this run (indices into level.bells); the last one is where she comes back.
    rung: Vec<usize>,
    checkpoint: Option<usize>,
    //? A move just gained, and seconds its stamp has shown.
    unlock_stamp: Option<(player::Move, f32)>,
    //? A point picked up and not used yet: she can tune wherever she is.
    fresh: bool,
    //? Seconds the popup about it has been up; gone once the skill page has been opened.
    point_popup: Option<f32>,
    //? The points she had at the last tick, and seconds since one was added.
    points: Option<u8>,
    point_came: Option<f32>,
    //? Seconds the button for the pages has been held down.
    pages_held: Option<f32>,
    #[cfg(not(target_arch = "wasm32"))]
    autoplay: Option<autoplay::Autoplay>,
    death_respawn_timer: u32, //* 0 = Godmode, >0 = counting down to respawn
    vfx_bursts: Vec<VfxBurst>,
    using_gamepad: bool,
    menu_index: usize,
    pub state: GameState,
    audio_assets: AudioAssets,
    score: score::Score,
    score_notes: Vec<score::Note>,
    //? The drone loudness last asked for, so it is only changed when it must.
    drone_level: f64,
    //? She has come to a floor with another drone: one gives way to the other.
    //? The piece whose drone is playing.
    drone_of: Option<usize>,
    frame_log: FrameLog,
    tally: save::Tally,
    //? This death is in the tally.
    death_counted: bool,
    audio_music_state: AudioMusicState,
    pending_game_audio: Vec<AudioEvent>,
    //? JOURNEY_AT: where she starts instead of the level's spawn (testing only).
    test_start: Option<engine::Vec2>,
    #[cfg(feature = "bot")]
    bot: bot::Bot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AudioMusicState {
    None,
    StartScreen,
    InGame,
}

impl JourneyGame {
    //? Paint the floor if the level came from LDtk.
    #[cfg(not(target_arch = "wasm32"))]
    fn build_world_art(
        level: &Level,
        ctx: &mut Context<JourneyAction>,
    ) -> Option<art::world::WorldArt> {
        let source = level.materials.as_ref()?;
        let painted = art::world::Painted::paint(source, Self::view());
        Some(art::world::WorldArt::upload(painted, ctx))
    }

    fn view() -> engine::Vec2 {
        let (w, h) = Self::internal_resolution();
        engine::Vec2::new(w as f32, h as f32)
    }

    fn dev_requested() -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::env::var_os("JOURNEY_DEV").is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    //? The menu screen shown in the current state, if any.
    fn current_screen(&self) -> Option<screens::Screen> {
        match self.state {
            GameState::Title { .. } => Some(screens::Screen::Title),
            GameState::Paused => Some(screens::Screen::Pause),
            GameState::Pages { from } => Some(screens::Screen::Pages { from }),
            GameState::Workshop => Some(screens::Screen::Workshop),
            GameState::Results => Some(screens::Screen::Results),
            GameState::End => Some(screens::Screen::End),
            _ => None,
        }
    }

    fn apply_choice(
        &mut self,
        choice: screens::Choice,
        screen: screens::Screen,
        ctx: &mut Context<JourneyAction>,
    ) {
        use screens::{Choice, Screen};
        match choice {
            Choice::Begin => self.start_run(save::Run::default(), ctx),
            Choice::Continue => {
                let run = self.run.clone().unwrap_or_default();
                self.start_run(run, ctx);
            }
            Choice::OpenFloors => {
                self.open_pages(pages::Opened::Title, Some(pages::Page::Floors));
            }
            Choice::StartFloor(n) => {
                let floor = usize::from(n);
                self.start_run(
                    save::Run {
                        floor,
                        ..Default::default()
                    },
                    ctx,
                );
            }
            Choice::Tune(mv) => self.tune(mv),
            Choice::Resume => self.state = GameState::InGame,
            Choice::OpenSettings => {
                let from = if screen == Screen::Pause {
                    pages::Opened::Pause
                } else {
                    pages::Opened::Title
                };
                self.open_pages(from, Some(pages::Page::Settings));
            }
            Choice::ToWorkshop => self.leave_workshop(ctx),
            Choice::ToTitle => {
                self.reset_run();
                self.menus.index = 0;
                self.overture = overture::Overture::struck();
                self.state = GameState::Title { leave: None };
            }
            Choice::Quit => ctx.request_exit = true,
            Choice::Workshop => {
                self.menus.let_down = self.menu_time;
                self.state = GameState::Workshop;
            }
            Choice::Tuning => self.get_ready(workshop::Place::Playground),
            Choice::Benchmark => self.get_ready(workshop::Place::Benchmark),
            Choice::Back => {
                self.state = match screen {
                    Screen::Pages {
                        from: pages::Opened::Play,
                    } => GameState::InGame,
                    Screen::Pages {
                        from: pages::Opened::Pause,
                    } => {
                        self.menus.index = 1;
                        GameState::Paused
                    }
                    Screen::Pages {
                        from: pages::Opened::Title,
                    } => {
                        self.menus.back_to_title_from(screen);
                        GameState::Title { leave: None }
                    }
                    Screen::Workshop => {
                        self.menus.back_to_title_from(screen);
                        GameState::Title { leave: None }
                    }
                    Screen::Results => {
                        self.leave_workshop(ctx);
                        return;
                    }
                    _ => GameState::InGame,
                };
            }
            Choice::Changed => {
                Self::apply_settings(&self.menus.settings, ctx);
                self.save();
            }
        }
    }

    fn open_pages(&mut self, from: pages::Opened, page: Option<pages::Page>) {
        let floor = if from == pages::Opened::Title {
            self.run.as_ref().map(|r| r.floor)
        } else {
            self.level.floor
        };
        let tree = self.tree(self.at_a_shrine() || self.fresh);
        self.pages_held = None;
        self.menus.open_pages(page, tree, floor);
        if self.menus.on_the_tree() {
            self.point_popup = None;
        }
        self.state = GameState::Pages { from };
    }

    fn tree(&self, here: bool) -> pages::Tree {
        let wardens = self.level.enemy_spawns.iter();
        let warden = wardens
            .enumerate()
            .find(|(_, e)| e.1 == enemy::EnemyType::Warden);
        let floor = self.level.floor.unwrap_or(0);
        let beaten = warden.is_some_and(|(i, _)| self.met.get(floor, i).is_some());
        let taken = self.collected.iter();
        let taken = taken.filter_map(|i| self.level.unlocks.get(*i).map(|u| u.1));
        pages::Tree {
            tuned: self.player.abilities,
            purse: tuning::Purse::new(floor, taken, beaten),
            here,
        }
    }

    //? The cut back after a blow went through her: it bites if they are open to it, and if
    //? not it is the answer to that blow, as a parry would have been.
    fn cut_through(&mut self, ctx: &mut Context<JourneyAction>) {
        let her = self.player.position();
        if self.player.state != player::PlayerState::Cut {
            if let Some((_, _, age)) = &mut self.cut_line {
                *age += 1;
                if *age > CUT_SEEN {
                    self.cut_line = None;
                }
            }
            return;
        }
        let from = self.player.streak_from;
        self.cut_line = Some((from, her, 0));
        let dir = self.player.dash_direction;
        let Some(enemy) = self.player.cut_at.and_then(|i| self.enemies.get_mut(i)) else {
            return;
        };
        let at = enemy.entity.position;
        if self.player.cut_met || (her.x - at.x) * dir < -8.0 || (her.y - at.y).abs() > 48.0 {
            return;
        }
        self.player.cut_met = true;
        if !enemy.is_alive() || enemy.is_kneeling() {
            return;
        }
        if enemy.can_be_struck_from(from.x) {
            if !enemy.take_strike() || enemy.is_kneeling() {
                self.pending_game_audio.push(AudioEvent::ParryNote(0));
                self.pending_game_audio.push(AudioEvent::Strike);
            }
            self.pending_game_audio.push(AudioEvent::Hit);
        } else {
            let note = enemy.strike_note;
            let result = enemy.on_parried();
            self.tally.parries += 1;
            if result == enemy::Parried::Opened {
                self.pending_game_audio.push(AudioEvent::ParryNote(0));
                self.pending_game_audio.push(AudioEvent::Strike);
            }
            self.pending_game_audio.push(AudioEvent::ParryNote(note));
            self.score.parried(&self.clock.beat, note);
        }
        log::debug!(
            "PLAY {} cut {:?}: {:?}",
            self.clock.beat.tick(),
            enemy.enemy_type,
            enemy.state
        );
        self.vfx_bursts.push(VfxBurst {
            position: at,
            timer: 18,
            max_timer: 18,
        });
        self.spark = 1.0;
        self.clock.hitstop(8);
        if self.menus.settings.shake {
            ctx.trigger_shake(4.5, 0.18);
        }
    }

    //? The sling: the hook goes out, bites, and the metal comes round on it.
    fn swing_metal(&mut self, ctx: &mut Context<JourneyAction>) {
        let her = self.player.position();
        if std::mem::take(&mut self.player.slung)
            && let Some((at, source)) = self.molten.catch(her, config::SLING_RANGE * 1.2)
        {
            log::debug!("PLAY {} slung", self.clock.beat.tick());
            self.player.entity.facing_right = at.x >= her.x;
            self.whirl = Some(whirl::Whirl::new(at, her, source));
        }
        let Some(mut whirl) = self.whirl.take() else {
            return;
        };
        whirl.t += 1;
        let was = self.molten.held().unwrap_or(whirl.caught);
        let at = whirl.at(her);
        self.molten.carry(at);
        if whirl.t == whirl::OUT {
            self.molten.splash(at);
            self.spark = 1.0;
            self.clock.hitstop(6);
            self.pending_game_audio.push(AudioEvent::ParryNote(4));
            self.pending_game_audio.push(AudioEvent::Turned);
            if self.menus.settings.shake {
                ctx.trigger_shake(3.0, 0.12);
            }
        }
        if whirl.t % 9 == 0 && whirl.t > whirl::OUT {
            self.pending_game_audio.push(AudioEvent::Swing);
        }
        for (i, e) in self.enemies.iter_mut().enumerate() {
            let met = (e.entity.position - at).length() < 20.0;
            let worker = e.enemy_type != enemy::EnemyType::Warden;
            if whirl.t > whirl::OUT
                && met
                && worker
                && e.is_alive()
                && !e.is_staggered()
                && !whirl.met.contains(&i)
            {
                whirl.met.push(i);
                e.hear_note(her);
                self.molten.splash(at);
                self.clock.hitstop(4);
                self.pending_game_audio.push(AudioEvent::Strike);
            }
        }
        if !whirl.done() && !self.player.is_dead {
            self.whirl = Some(whirl);
            return;
        }
        //? Off it goes: to who flung it, or if they are down to whoever is nearest.
        let up = |e: &&Enemy| e.is_alive() && !e.is_kneeling();
        let to = match whirl.source.resolve(&self.enemies).filter(up) {
            Some(_) => Some(whirl.source),
            None => {
                let others = self.enemies.iter().enumerate().filter(|(_, e)| up(e));
                let far = |e: &Enemy| (e.entity.position - her).length();
                others
                    .filter(|(_, e)| far(e) < 340.0)
                    .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
                    .map(|(i, e)| e.handle(i))
            }
        };
        let on = (at - was).normalize_or(engine::Vec2::NEG_Y) * 320.0;
        self.molten.let_fly(to, on);
        log::debug!("PLAY {} let fly", self.clock.beat.tick());
        self.clock.hitstop(3);
        self.pending_game_audio.push(AudioEvent::Fling);
        self.pending_game_audio.push(AudioEvent::ParryNote(6));
        if self.menus.settings.shake {
            ctx.trigger_shake(3.5, 0.12);
        }
    }

    //? Her long note: let go, a held breath, and then on its way through whoever is there.
    fn ring_note(&mut self, ctx: &mut Context<JourneyAction>) {
        if std::mem::take(&mut self.player.note_rung) {
            self.note_due = true;
            self.hush = 1.0;
            self.spark = 0.15;
            self.clock.hitstop(11);
            return;
        }
        if std::mem::take(&mut self.note_due) && !self.player.is_dead {
            let her = self.player.position();
            let right = self.player.facing_right();
            self.ripple = Some(ripple::Ripple::new(her, right));
            self.boom = Some(0.0);
            self.near = 1.0;
            self.hush = 0.0;
            self.spark = 0.0;
            self.pending_game_audio.push(AudioEvent::Boom);
            self.clock.hitstop(5);
            if self.menus.settings.shake {
                ctx.trigger_shake(16.0, 0.65);
            }
        }
        let Some(mut note) = self.ripple.take() else {
            return;
        };
        let goes_on = note.step();
        let her = self.player.position();
        for enemy in &mut self.enemies {
            if note.passes(enemy.entity.position) && enemy.hear_note(her) {
                let tick = self.clock.beat.tick();
                log::debug!("PLAY {tick} {:?} hears the note", enemy.enemy_type);
                self.pending_game_audio
                    .push(AudioEvent::ParryNote(enemy.strike_note));
                self.pending_game_audio.push(AudioEvent::Stagger);
            }
        }
        self.molten.put_out(|at| note.passes(at));
        self.surges.retain(|s| {
            let front = engine::Vec2::new(s.head, s.base - 8.0);
            s.kind == surge::Kind::Wave || !note.passes(front)
        });
        //? Everything that hangs is thrown by it.
        for b in &mut self.rigging.bells {
            if note.crosses(b.centre().x) {
                b.knock(engine::Vec2::new(note.dir() * 900.0, 0.0));
            }
        }
        if self.boom.is_some_and(|t| t < 0.16)
            && let Some(h) = &mut self.hangings
        {
            h.shake(1.0 / 60.0, config::GRAVITY, note.dir());
        }
        self.ripple = goes_on.then_some(note);
    }

    //? Standing by a shrine she has rung.
    fn at_a_shrine(&self) -> bool {
        let her = self.player.position();
        self.player.is_grounded()
            && self.rung.iter().any(|&i| {
                let (bell, floor) = (self.level.bells[i], self.level.bell_floors[i]);
                (bell.x - her.x).abs() < 28.0 && her.y < floor && floor - her.y < 48.0
            })
    }

    //? Tune a move, or undo it, from the tree. Nothing but the tree takes a move away.
    fn tune(&mut self, mv: player::Move) {
        let gained = !self.player.abilities.has(mv);
        self.player.abilities.set(mv, gained);
        if !gained {
            //* What only works with it goes too, and gives its points back.
            for m in player::Move::ALL {
                if m.needs() == Some(mv) {
                    self.player.abilities.set(m, false);
                }
            }
        }
        self.unlock_stamp = gained.then_some((mv, 0.0));
        if gained {
            self.fresh = false;
            self.point_popup = None;
            //* Both are stamped in the same place.
            self.floor_title_t = None;
        }
        let notes: &[u8] = if gained { &[4, 7] } else { &[2] };
        for n in notes {
            self.pending_game_audio.push(AudioEvent::MenuNote(*n));
        }
        self.menus.show_tree(self.tree(true));
        self.record_run();
    }

    fn apply_settings(s: &screens::Settings, ctx: &mut Context<JourneyAction>) {
        ctx.audio.set_master_volume(s.master as f64 / 10.0);
        ctx.audio.set_music_volume(s.music as f64 / 10.0);
        ctx.audio.set_sfx_volume(s.effects as f64 / 10.0);
        ctx.set_fullscreen_enabled(s.fullscreen);
        ctx.input.set_gamepad_xy_swap(s.gamepad_xy.forced());
    }

    fn save(&self) {
        save::store(&save::Saved {
            settings: self.menus.settings,
            run: self.run.clone(),
            finished: self.menus.finished,
            book: self.menus.book,
        });
    }

    //? The moves she starts a floor with: those of the floors above (LEVELS.md); everything in dev
    //? mode and on old ASCII levels.
    fn start_abilities(level: &Level, dev: bool) -> player::Abilities {
        let test_stretch = level.materials.as_ref().is_some_and(|m| {
            m.identifier.starts_with("Test_") || m.identifier.starts_with("Workshop_")
        });
        if dev || level.materials.is_none() || test_stretch {
            player::Abilities::ALL
        } else {
            tuning::Purse::above(level.floor.unwrap_or(0))
        }
    }

    fn build_hangings(level: &Level) -> Option<art::hangings::Hangings> {
        let m = level.materials.as_ref()?;
        let view = Self::view();
        let f = art::world::BACK_PARALLAX;
        Some(art::hangings::Hangings::new(
            f * m.cols as f32 * 16.0 + (1.0 - f) * view.x,
            f * m.rows as f32 * 16.0 + (1.0 - f) * view.y,
            f,
            7 + level.floor.unwrap_or(0) as u32,
        ))
    }

    //? Start or pick up a descent: her floor, shrines and moves as they were, then the
    //? title fades into play.
    fn start_run(&mut self, run: save::Run, ctx: &mut Context<JourneyAction>) {
        let floor = run.floor.min(level::FLOORS.len() - 1);
        //* A test stretch or an edited level has no floor: BEGIN starts it as it is.
        if self.level.floor.is_some_and(|f| f != floor) {
            self.load_floor(floor, ctx);
        }
        self.reset_run();
        self.met = run.met;
        self.tally = run.tally;
        self.enemies = Self::build_enemies(&self.level, &self.met);
        if self.level.floor.is_some() {
            for i in run.taken {
                if let Some((_, mv)) = self.level.unlocks.get(i) {
                    self.player.abilities.grant(*mv);
                    self.collected.push(i);
                }
            }
            if let Some(tuned) = run.tuned.filter(|_| !self.dev_ui) {
                self.player.abilities = player::Abilities::NONE;
                tuned
                    .into_iter()
                    .for_each(|m| self.player.abilities.grant(m));
            }
            self.rung = run.rung;
            self.rung.retain(|i| *i < self.level.bells.len());
            self.checkpoint = self.rung.last().copied();
            if self.checkpoint.is_some() {
                let at = self.respawn_point();
                self.player.respawn(at);
                self.look_at(at, ctx);
            }
        }
        self.face_onward();
        //? From the title the scene fades into play; from a page opened in play there is no
        //? title to fade, so the floor comes up out of the dark.
        if let GameState::Pages {
            from: pages::Opened::Play | pages::Opened::Pause,
        } = self.state
        {
            self.state = GameState::InGame;
            self.floor_title_t = Some(0.0);
            self.out_of_dark = 1.0;
        } else {
            self.state = GameState::Title { leave: Some(0.0) };
        }
    }

    fn look_at(&mut self, at: engine::Vec2, ctx: &Context<JourneyAction>) {
        let x = at.x - ctx.screen_width / 2.0;
        let y = at.y - ctx.screen_height / 2.0;
        self.camera_x = self.level.clamp_camera_x(x, ctx.screen_width);
        self.camera_y = self.level.clamp_camera_y(y, ctx.screen_height);
        self.prev_camera_x = self.camera_x;
        self.prev_camera_y = self.camera_y;
    }

    //? Put another floor in place of this one, where it lies in the LDtk world: nothing
    //? else has to move. Her position and the camera are left alone.
    fn load_floor(&mut self, floor: usize, ctx: &mut Context<JourneyAction>) {
        let Some(source) = Level::read_floor(floor) else {
            return;
        };
        let old_y = self.level.materials.as_ref().map_or(0.0, |m| m.world_y);
        let top = self.level.top + source.world_y - old_y;
        let art = self.take_art(floor, &source, ctx);
        self.put_in_place(source, art, Some(top), ctx);
        log::debug!("floor {} in place, top at {top}", floor + 1);
    }

    //? A level and its art in place of the one there now. `top` keeps it where it lies in the
    //? LDtk world; without it the level stands as it would if the game had opened on it.
    fn put_in_place(
        &mut self,
        source: ldtk::LdtkLevel,
        art: art::world::WorldArt,
        top: Option<f32>,
        ctx: &mut Context<JourneyAction>,
    ) {
        self.great_art = None;
        if let (Some(old), Some(f)) = (self.world_art.replace(art), self.level.floor) {
            self.stored_art.insert(f, old);
        }
        self.level.reload_from_ldtk(source, ctx.screen_height);
        if let Some(top) = top {
            self.level.shift(top - self.level.top);
        }
        self.enemies = Self::build_enemies(&self.level, &self.met);
        self.returning.clear();
        self.great_bells = Self::build_great_bells(&self.level);
        self.great_swing = Self::build_great_swing(&self.level);
        self.hangings = Self::build_hangings(&self.level);
        self.rigging = rigging::Rigging::default();
        self.hammers.clear();
        self.pours.clear();
        self.surges.clear();
        self.ripple = None;
        self.note_due = false;
        self.whirl = None;
        self.cut_line = None;
        self.offering = None;
        self.hang_bells();
        self.projectiles = ProjectilePool::new();
        self.molten = molten::Molten::default();
        self.player.grapple_target = None;
        self.player.grapple_chain = None;
        self.player.last_anchor = None;
        self.player.last_bell = None;
        self.player.last_worker = None;
        self.collected.clear();
        self.rung.clear();
        self.checkpoint = None;
        self.test_start = None;
        self.tune_in();
    }

    //? One of the workshop's levels was chosen on its board: have it painted.
    fn get_ready(&mut self, place: workshop::Place) {
        if self.getting_ready.is_some() {
            return;
        }
        let levels = match place {
            workshop::Place::Playground => workshop::playground().into_iter().collect(),
            workshop::Place::Benchmark => (0..bot::play::STRETCHES.len())
                .filter_map(Self::bench_cut)
                .collect(),
        };
        self.getting_ready = Some(workshop::GettingReady::new(place, levels, Self::view()));
    }

    //? In, once it is painted. Leaving the board calls it off.
    fn when_ready(&mut self, ctx: &mut Context<JourneyAction>) {
        self.menus.readying = None;
        if self.state != GameState::Workshop {
            self.getting_ready = None;
        }
        let Some(getting) = &mut self.getting_ready else {
            return;
        };
        let place = getting.place;
        let Some(painted) = getting.poll() else {
            let item = match place {
                workshop::Place::Playground => screens::Item::Tuning,
                workshop::Place::Benchmark => screens::Item::Benchmark,
            };
            self.menus.readying = Some((item, getting.progress()));
            return;
        };
        self.getting_ready = None;
        self.bench_floors = painted
            .into_iter()
            .map(|(level, painted)| (level, art::world::WorldArt::upload(painted, ctx)))
            .collect();
        self.enter_workshop(place, ctx);
    }

    //? Into one of the workshop's levels, from the workshop board. The floor she was on is
    //? kept to put back when she leaves.
    fn enter_workshop(&mut self, place: workshop::Place, ctx: &mut Context<JourneyAction>) {
        let Some((source, art)) = self.bench_floors.pop_front() else {
            return;
        };
        if self.workshop.is_none() {
            self.workshop_from = self.level.floor.unwrap_or(0);
        }
        self.workshop = Some(place);
        self.menus.in_workshop = true;
        //* The drawing floor has her saved values; the benchmark is always the game's own.
        self.set_tuned(match place {
            workshop::Place::Playground => panel::load(),
            workshop::Place::Benchmark => Default::default(),
        });
        self.frames.clear();
        self.bench = (place == workshop::Place::Benchmark).then(workshop::Bench::new);
        self.open_workshop_level(source, art, ctx);
        //* As fast as the machine can, or every one of them would read what the screen does.
        self.kept_fps = ctx.target_fps;
        if self.bench.is_some() {
            ctx.vsync = false;
            ctx.target_fps = 0;
        }
        self.state = GameState::InGame;
    }

    //? In or out of the workshop: these values, the panel as new, nothing drawn over her.
    fn set_tuned(&mut self, tuned: panel::Tuned) {
        self.physics_config = tuned.physics;
        self.scene = scene::GameScene {
            camera: tuned.camera,
            ..Default::default()
        };
        self.tuning = Default::default();
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(group) = std::env::var("JOURNEY_TUNING") {
            self.tuning.open(&group);
        }
        self.player.mouse_is_taken = false;
    }

    //? One of the benchmark's stretches of a real floor.
    fn bench_cut(floor: usize) -> Option<ldtk::LdtkLevel> {
        let stretch = bot::play::STRETCHES.get(floor)?;
        Level::read_floor(floor).map(|source| workshop::cut(stretch, source))
    }

    fn open_workshop_level(
        &mut self,
        source: ldtk::LdtkLevel,
        art: art::world::WorldArt,
        ctx: &mut Context<JourneyAction>,
    ) {
        let started = instant::Instant::now();
        self.put_in_place(source, art, None, ctx);
        self.reset_run();
        self.face_onward();
        self.out_of_dark = 0.0;
        ctx.dissolve(workshop::DISSOLVE_SECONDS);
        log::debug!("workshop level put up in {:?}", started.elapsed());
        if self.bench.is_some() {
            //* The same tick, the same moves and nothing left over: every run is the same run.
            let bpm = score::piece(self.level.floor).bpm;
            self.clock = beat::GameClock::new(bpm);
            self.player.abilities = player::Abilities::ALL;
            self.player.let_go();
        }
    }

    //? The benchmark's tick: her next buttons, and on to the next floor when she is through.
    fn play_bench(&mut self, ctx: &mut Context<JourneyAction>) {
        let Some(mut bench) = self.bench.take() else {
            return;
        };
        let next = bench.progress(self.player.is_dead, self.player.position());
        if next == workshop::Next::Run {
            //* In the pit there is nobody but her, and the machine swings the bell.
            if let Some(bell) = &mut self.great_swing {
                bell.drive = PIT_SWING;
            }
            bench.play(self);
            self.player.played(&bench.hands.keys);
        }
        if next == workshop::Next::Done {
            let results = bench.results();
            log::debug!("BENCH {results:?}");
            self.menus.results = results.lines();
            self.menus.by_floor = results.by_floor();
            self.end_bench(ctx);
            self.menus.let_down = self.menu_time;
            self.menus.index = 0;
            ctx.dissolve(workshop::DISSOLVE_SECONDS);
            self.state = GameState::Results;
            return;
        }
        self.bench = Some(bench);
        if let workshop::Next::Scene(_) = next
            && let Some((source, art)) = self.bench_floors.pop_front()
        {
            self.open_workshop_level(source, art, ctx);
        }
    }

    //? Her buttons and the screen's own pace back to the player.
    fn end_bench(&mut self, ctx: &mut Context<JourneyAction>) {
        self.bench = None;
        self.bench_floors.clear();
        self.player.by_bot = false;
        self.player.let_go();
        ctx.vsync = true;
        ctx.target_fps = self.kept_fps;
    }

    //? Back to the floor she came from, as the game opened it, and to the workshop board.
    fn leave_workshop(&mut self, ctx: &mut Context<JourneyAction>) {
        if self.workshop.take().is_none() {
            return;
        }
        self.menus.in_workshop = false;
        self.set_tuned(Default::default());
        if self.bench.is_some() {
            self.end_bench(ctx);
        }
        let floor = self.workshop_from;
        if let Some(source) = Level::read_floor(floor) {
            let art = self.take_art(floor, &source, ctx);
            self.put_in_place(source, art, None, ctx);
        }
        self.reset_run();
        self.menus.let_down = self.menu_time;
        self.menus.index = 0;
        ctx.dissolve(workshop::DISSOLVE_SECONDS);
        self.state = GameState::Workshop;
    }

    //? What hangs on this floor, its hammers and its ladles.
    fn hang_bells(&mut self) {
        self.rigging.place(&self.level);
        let source = self.level.materials.as_ref();
        self.animals = source
            .filter(|_| !self.level.animals.is_empty())
            .map(|m| animals::Animals::new(m, &self.level.animals));
        match (&mut self.offering, self.level.offering) {
            (Some(o), Some(at)) => o.at = at,
            (o, at) => *o = at.map(offering::Offering::new),
        }
        if self.pours.len() != self.level.pours.len() {
            let made = self.level.pours.iter();
            self.pours = made
                .map(|&(area, lip, turn)| pour::Pour::new(area, lip, turn))
                .collect();
        }
        if self.hammers.len() != self.level.hammers.len() {
            let made = self.level.hammers.iter();
            self.hammers = made
                .map(|&(foot, above, turn)| hammer::Hammer::new(foot, above, turn))
                .collect();
        }
    }

    //? The floor's own tempo, key and music.
    fn tune_in(&mut self) {
        let piece = score::piece(self.level.floor);
        let place = score::pieces()
            .iter()
            .position(|p| std::ptr::eq(*p, piece))
            .unwrap_or(0);
        self.audio_assets.piece = place;
        self.audio_assets.want_piece(place);
        self.clock.set_bpm(piece.bpm);
        self.score = score::Score::new(piece);
        self.score_notes.clear();
    }

    //? A floor's art: painted before, being painted, or painted now.
    fn take_art(
        &mut self,
        floor: usize,
        source: &ldtk::LdtkLevel,
        ctx: &mut Context<JourneyAction>,
    ) -> art::world::WorldArt {
        if let Some(art) = self.stored_art.remove(&floor) {
            return art;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((_, job)) = self.painting.take_if(|(f, _)| *f == floor)
            && let Ok(painted) = job.join()
        {
            return art::world::WorldArt::upload(painted, ctx);
        }
        #[cfg(target_arch = "wasm32")]
        if let Some((_, job)) = self.painting.take_if(|(f, _)| *f == Some(floor)) {
            log::debug!(
                "floor {} painted the rest of the way on the spot",
                floor + 1
            );
            return art::world::WorldArt::upload(job.finish(), ctx);
        }
        log::debug!("floor {} painted on the spot", floor + 1);
        art::world::WorldArt::upload(art::world::Painted::paint(source, Self::view()), ctx)
    }

    //? Have the next floor painted before she gets there, on a thread of its own. The web
    //? build has none and paints it between frames (`between_frames`).
    #[cfg(not(target_arch = "wasm32"))]
    fn paint_next(&mut self, ctx: &mut Context<JourneyAction>) {
        #[cfg(not(target_arch = "wasm32"))]
        if self
            .painting
            .as_ref()
            .is_some_and(|(_, job)| job.is_finished())
            && let Some((floor, job)) = self.painting.take()
            && let Ok(painted) = job.join()
        {
            let started = instant::Instant::now();
            let art = art::world::WorldArt::upload(painted, ctx);
            self.stored_art.insert(floor, art);
            log::debug!(
                "floor {} painted ahead, handed over in {:?}",
                floor + 1,
                started.elapsed()
            );
        }
        let Some(next) = self.level.floor.map(|f| f + 1) else {
            return;
        };
        if self.stored_art.contains_key(&next) {
            return;
        }
        if self.painting.is_none()
            && let Some(source) = Level::read_floor(next)
        {
            let view = Self::view();
            let job = std::thread::spawn(move || art::world::Painted::paint(&source, view));
            self.painting = Some((next, job));
        }
    }

    //? The web build has no threads: what native makes on them is made here, a piece at a
    //? time, in a few milliseconds of each frame. The sounds still to be made share them with
    //? the floor being painted: this one at first, while the splash plays, then the ones a
    //? press on the title can take her to, then the one below hers.
    #[cfg(target_arch = "wasm32")]
    fn between_frames(&mut self, ctx: &mut Context<JourneyAction>) {
        use std::time::Duration;
        let now = instant::Instant::now();
        let frame = self.last_frame.replace(now).map(|last| now - last);
        //* Playing, a little each frame. Before that, part of a frame, at most 50 ms: where
        //* frames are slow for want of a fast GPU, the CPU mostly waits. The splash draws
        //* little, so it gives the most: her floor should be up when it ends.
        let part = |f: Duration, of: u128| (f.as_millis() / of) as u64;
        let ms = match self.state {
            GameState::InGame => 4,
            GameState::Splash => frame.map_or(12, |f| part(f, 2).clamp(12, 50)),
            _ => frame.map_or(8, |f| part(f, 3).clamp(8, 50)),
        };
        let until = now + Duration::from_millis(ms);
        if self.painting.is_none() {
            self.painting = self.next_to_paint();
        }
        let half = now + Duration::from_millis(ms / 2);
        //* The title's tune first; then sounds and painting share.
        let share = self.painting.is_some() && !self.audio_assets.tune_next();
        let sounds_until = if share { half } else { until };
        let sounds_left = !self.audio_assets.all_made() && self.audio_assets.work(sounds_until);
        if let Some((_, job)) = &mut self.painting {
            if job.step(Some(until))
                && let Some((floor, job)) = self.painting.take()
            {
                self.hang(floor, job.finish(), ctx);
            }
        } else if sounds_left {
            self.audio_assets.work(until);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn next_to_paint(&self) -> Option<(Option<usize>, art::world::Painting)> {
        let view = Self::view();
        if self.world_art.is_none()
            && let Some(here) = &self.level.materials
        {
            return Some((self.level.floor, art::world::Painting::new(here, view)));
        }
        let here = self.level.floor?;
        //* From the title: CONTINUE, then on her way down; BEGIN starts at the top.
        let mut wanted = vec![here + 1];
        if self.before_play() && here != 0 {
            wanted.push(0);
        }
        wanted
            .into_iter()
            .filter(|f| *f < level::FLOORS.len() && !self.stored_art.contains_key(f))
            .find_map(|f| {
                let source = Level::read_floor(f)?;
                Some((Some(f), art::world::Painting::new(&source, view)))
            })
    }

    //? A floor painted between frames: up now if it is hers, kept for later if not.
    #[cfg(target_arch = "wasm32")]
    fn hang(
        &mut self,
        floor: Option<usize>,
        painted: art::world::Painted,
        ctx: &mut Context<JourneyAction>,
    ) {
        let art = art::world::WorldArt::upload(painted, ctx);
        if floor == self.level.floor && self.world_art.is_none() {
            self.world_art = Some(art);
        } else if let Some(f) = floor {
            self.stored_art.insert(f, art);
        }
    }

    //? Her floor must be up before anything draws it: what is left of it, painted now.
    #[cfg(target_arch = "wasm32")]
    fn paint_here_now(&mut self, ctx: &mut Context<JourneyAction>) {
        let Some(source) = self
            .level
            .materials
            .as_ref()
            .filter(|_| self.world_art.is_none())
        else {
            return;
        };
        let here = self.level.floor;
        let job = match self.painting.take_if(|(f, _)| *f == here) {
            Some((_, job)) => job,
            None => art::world::Painting::new(source, Self::view()),
        };
        log::debug!("this floor painted the rest of the way on the spot");
        self.hang(here, job.finish(), ctx);
    }

    //? Everyone in their places, but for a Warden already beaten: on its knees, or gone.
    fn build_enemies(level: &Level, met: &met::Met) -> Vec<Enemy> {
        //? JOURNEY_EMPTY=1: nobody home, to look at a floor or test the way down.
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var_os("JOURNEY_EMPTY").is_some() {
            return Vec::new();
        }
        let places = level.enemy_spawns.iter().enumerate();
        places
            .map(|(i, &(pos, kind))| {
                let mut enemy = Enemy::new(pos, kind);
                if kind == enemy::EnemyType::Warden {
                    enemy.stage_side = Self::side_of_her(level, pos);
                }
                //* The hall's Warden adds a blow to the tower's three.
                if kind == enemy::EnemyType::Warden && level.floor == Some(1) {
                    enemy.phrase = enemy::HALL_PHRASE;
                }
                enemy.bind_to_platform(level.all_aabbs());
                //* The shafts' Warden fights from a chain too.
                let hangs = kind == enemy::EnemyType::Rigger
                    || kind == enemy::EnemyType::Warden && level.floor == Some(2);
                if hangs && let Some(m) = &level.materials {
                    let top = art::world::chain_top(m, pos - engine::Vec2::new(0.0, level.top));
                    let hang = rigger::Hang::new(pos, top + level.top);
                    enemy.entity.position = hang.body();
                    enemy.hang = Some(hang);
                }
                //* Over standing metal, a Warden is in it.
                if kind == enemy::EnemyType::Warden
                    && !hangs
                    && let Some((lo, hi, surface)) = level.pool_under(pos)
                {
                    enemy.wade = Some(wader::Wade::new(lo, hi, surface));
                    enemy.entity.position.y = surface - wader::CHEST;
                }
                //* The last of them is the founder, and he is never found already beaten.
                if kind == enemy::EnemyType::Warden && level.floor == Some(5) {
                    //* Under the wheel, where a hand can get at it.
                    if let Some(bell) = Self::build_great_swing(level) {
                        enemy.entity.position.x = bell.wheel().x + entrance::AT_WHEEL;
                        enemy.spawn_position.x = enemy.entity.position.x;
                    }
                    let pos = enemy.spawn_position;
                    enemy.founder = Some(founder::Founder::new(pos));
                    enemy.entity.facing_right = false;
                    enemy.entity.hurtbox_size = engine::Vec2::new(36.0, 60.0);
                    Self::founder_from(&mut enemy);
                    if enemy.cracks == 0 {
                        Self::wait_for_her(&mut enemy, level, met);
                    }
                    return enemy;
                }
                //* The casting floor's has ears.
                if kind == enemy::EnemyType::Warden
                    && (level.floor == Some(4) || level.is_test("Test_Listener"))
                {
                    enemy.duel = Some(duel::Duel::new());
                }
                if kind == enemy::EnemyType::Warden {
                    match level.floor.and_then(|f| met.get(f, i)) {
                        Some(true) => enemy.kneel(),
                        Some(false) => {
                            enemy.kill();
                            enemy.death_flash_timer = 0;
                        }
                        None => Self::wait_for_her(&mut enemy, level, met),
                    }
                }
                enemy
            })
            .collect()
    }

    //? Which way she comes from: the last shrine.
    fn side_of_her(level: &Level, here: engine::Vec2) -> f32 {
        let far = |p: &engine::Vec2| (*p - here).length();
        let nearest = level.bells.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.map_or(1.0, |b| (b.x - here.x).signum())
    }

    //? Not met before: it waits for its entrance. JOURNEY_ENTRANCES=0 does without them.
    fn wait_for_her(enemy: &mut Enemy, level: &Level, met: &met::Met) {
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var("JOURNEY_ENTRANCES").is_ok_and(|v| v == "0") {
            return;
        }
        if level.floor.is_some_and(|f| !met.has_entered(f)) {
            enemy.wait_for_her();
        }
    }

    //? JOURNEY_FOUNDER=n starts him n blows in, for testing: 2 on the bell, 5 on the rope.
    #[cfg(not(target_arch = "wasm32"))]
    fn founder_from(enemy: &mut Enemy) {
        let n = std::env::var("JOURNEY_FOUNDER").ok();
        if let (Some(n), Some(f)) = (n.and_then(|n| n.parse().ok()), &mut enemy.founder) {
            enemy.cracks = n;
            f.awake = n > 0;
            if n >= founder::ON_RIM {
                f.stage = founder::Stage::Bell;
                enemy.state = enemy::EnemyState::Approach;
            }
            if n >= founder::BLOWS {
                f.stage = founder::Stage::Rope;
                enemy.state = enemy::EnemyState::Kneeling;
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn founder_from(_: &mut Enemy) {}

    //? She has rung a shrine: the fallen get up again, each once its place is out of sight.
    fn bring_back(&mut self, ctx: &Context<JourneyAction>) {
        if self.returning.is_empty() {
            return;
        }
        let margin = 48.0;
        let (left, top) = (self.camera_x - margin, self.camera_y - margin);
        let (right, bottom) = (
            self.camera_x + ctx.screen_width + margin,
            self.camera_y + ctx.screen_height + margin,
        );
        let seen = |p: engine::Vec2| p.x > left && p.x < right && p.y > top && p.y < bottom;
        let spawns = &self.level.enemy_spawns;
        let (here, back): (Vec<usize>, Vec<usize>) = self
            .returning
            .iter()
            .partition(|i| spawns.get(**i).is_some_and(|s| seen(s.0)));
        self.returning = here;
        if !back.is_empty() {
            let mut fresh = Self::build_enemies(&self.level, &self.met);
            for i in back {
                if i < fresh.len() && i < self.enemies.len() {
                    std::mem::swap(&mut self.enemies[i], &mut fresh[i]);
                    log::debug!("worker {i} is back in its place");
                }
            }
        }
    }

    //? A place in the tower for every worker there is, and who has come.
    fn tower_places(&self) -> Vec<art::tower::Place> {
        //* Not the last: the founder goes down with his bell.
        (0..level::FLOORS.len() - 1)
            .filter_map(|f| Some((f, Level::read_floor(f)?)))
            .flat_map(|(f, source)| {
                let workers = source.entities.iter().filter(|e| e.identifier == "Enemy");
                workers
                    .enumerate()
                    .map(|(i, e)| art::tower::Place {
                        warden: ldtk::LdtkLevel::field(e, "kind").as_deref() == Some("Warden"),
                        came: self.met.get(f, i) == Some(true),
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    //? Remember where she has got to. Test stretches are not part of a descent.
    fn record_run(&mut self) {
        if let Some(floor) = self.level.floor {
            self.run = Some(save::Run {
                floor,
                rung: self.rung.clone(),
                taken: self.collected.clone(),
                tuned: Some(self.player.abilities.list().collect()),
                met: self.met.clone(),
                tally: self.tally,
            });
            self.menus.can_continue = true;
            self.save();
        }
    }

    //? The hatch, and the fall to the next floor. The floors change over once the whole
    //? view is in the dark between them.
    fn descend(&mut self, warden_standing: bool, ctx: &mut Context<JourneyAction>) {
        let next = self.level.floor.map(|f| f + 1);
        let next = next.filter(|n| *n < level::FLOORS.len());
        if let (Some(hatch), Some(_)) = (self.level.hatch, next)
            && hatch.open == warden_standing
        {
            self.level.set_hatch(!warden_standing);
            if !warden_standing {
                self.hatch_t = 0.0;
                self.pending_game_audio.push(AudioEvent::Strike);
                self.pending_game_audio.push(AudioEvent::ParryNote(0));
            }
        }

        let her = self.player.position();
        if let Some((left, right)) = self.level.shaft_at(her.y) {
            //* Further from the walls than a tick's dash takes her, or she would end up standing
            //* on the lip where the next roof begins.
            let half = config::PLAYER_WIDTH / 2.0 + config::DASH_SPEED / 60.0 + 1.0;
            self.player.entity.position.x = her.x.clamp(left + half, right - half);
        }
        if let Some(next) = next
            && her.y > self.level.bottom()
            && self.camera_y > self.level.bottom()
        {
            self.menus.finished = self.menus.finished.max(next as u8);
            self.load_floor(next, ctx);
            self.falling_in = true;
            self.record_run();
        }
        if self.falling_in && self.player.entity.is_grounded {
            self.falling_in = false;
            self.face_onward();
            self.floor_title_t = Some(0.0);
            self.pending_game_audio.push(AudioEvent::Strike);
            if self.menus.settings.shake {
                ctx.trigger_shake(6.0, 0.3);
            }
        }
    }

    //? Back to the floor's start: player, enemies, moves and pickups.
    //? The level's great bells, hanging whole again.
    fn build_great_bells(level: &Level) -> Vec<hanging_bell::HangingBell> {
        let Some(source) = level.materials.as_ref() else {
            return Vec::new();
        };
        source
            .entities
            .iter()
            .filter(|e| e.identifier == "GreatBell")
            .map(|e| {
                let crown = engine::Vec2::new(e.px[0], e.px[1]);
                let top = |dx: f32| {
                    art::world::chain_top(source, crown + engine::Vec2::new(dx, 0.0)) + level.top
                };
                hanging_bell::HangingBell::new(
                    crown + engine::Vec2::new(0.0, level.top),
                    [top(-14.0), top(14.0)],
                )
            })
            .collect()
    }

    fn build_great_swing(level: &Level) -> Option<great_swing::GreatSwing> {
        let source = level.materials.as_ref()?;
        let mut all = source.entities.iter();
        let e = all.find(|e| e.identifier == "SwingBell")?;
        let crown = engine::Vec2::new(e.px[0], e.px[1]);
        let bolt = art::world::chain_top(source, crown) + level.top;
        let crown = crown + engine::Vec2::new(0.0, level.top);
        let mut bell = great_swing::GreatSwing::new(crown, bolt);
        let over = bell.wheel() + engine::Vec2::new(great_swing::WHEEL_R, 0.0);
        bell.rim =
            art::world::floor_below(source, over - engine::Vec2::new(0.0, level.top)) + level.top;
        Some(bell)
    }

    //? The clock the bells sway to: the game's, not the picture's, so it is the same at any
    //? frame rate.
    fn breeze(&self) -> f32 {
        self.clock.beat.tick() as f32 / 60.0
    }

    //? The bell over the pit swings, and takes her with it if she stands on it. Gives the
    //? ground it makes under her, for the physics to land her on.
    fn swing_bell(&mut self, dt: f32) -> Option<engine::AABB> {
        let bell = self.great_swing.as_mut()?;
        let feet = engine::Vec2::new(0.0, config::PLAYER_HEIGHT / 2.0);
        let her = self.player.position();
        let stood = bell.local(her + feet);
        bell.step(dt, self.riding.then_some(her + feet), f32::MAX);
        if self.player.hangs_or_flies() {
            (self.riding, self.over_swing) = (false, false);
            return None;
        }
        self.off_swing = self.off_swing.saturating_sub(1);
        if self.off_swing > 0 {
            return None;
        }
        let p = &mut self.player.entity;
        if self.riding {
            p.position = bell.at(stood) - feet;
            if let Some(g) = bell.ground(p.position.x) {
                p.position.x += great_swing::GreatSwing::slide(g.slope) * dt;
            }
        }
        let g = bell.ground(p.position.x)?;
        let sole = p.position.y + feet.y;
        let closing = p.velocity.y - bell.velocity(p.position + feet).y;
        //* It came up into her feet, or she stands on it: she is on it, however it moves.
        if self.riding || (self.over_swing && sole >= g.y && closing >= 0.0) {
            p.position.y = g.y - feet.y;
            p.velocity.y = p.velocity.y.max(config::GROUNDING_FORCE);
        } else if sole > g.y + 1.0 {
            return None;
        }
        let top = engine::Vec2::new(p.position.x - 24.0, g.y);
        Some(engine::AABB::from_top_left(
            top,
            engine::Vec2::new(48.0, 12.0),
        ))
    }

    //? After her own step: she has landed on it, runs over its curve, or has left it with the
    //? speed it had.
    fn ride_bell(&mut self, came_from: engine::Vec2) {
        let Some(bell) = self.great_swing.as_mut() else {
            return;
        };
        let feet = engine::Vec2::new(0.0, config::PLAYER_HEIGHT / 2.0);
        let was = std::mem::take(&mut self.riding);
        if self.player.hangs_or_flies() || self.player.is_dead {
            return;
        }
        let at = self.player.position() + feet;
        let ground = bell.ground(at.x);
        //* As far as the curve can fall away under a dash in one tick.
        let near = |g: &great_swing::Ground| (at.y - g.y).abs() < if was { 14.0 } else { 3.0 };
        match ground.filter(near) {
            Some(g) if self.player.is_grounded() => {
                self.riding = true;
                self.player.entity.position.y = g.y - feet.y;
                if !was {
                    log::debug!("PLAY on the bell, angle {:.2}", bell.angle);
                }
                let x = bell.local(at).x;
                if bell.tolls_at(x) {
                    //* It jumps under her and throws her clear: off it, not dead.
                    let way = if x >= bell.tolled_from() { 1.0 } else { -1.0 };
                    self.player
                        .thrown_off(engine::Vec2::new(way * 350.0, -470.0));
                    self.riding = false;
                    self.off_swing = 24;
                    log::debug!("PLAY tolled off the bell at {x:.0}");
                    return;
                }
            }
            _ if was => {
                let v = bell.velocity(at);
                self.player.thrown_by(v);
                self.off_swing = 10;
                log::debug!("PLAY off the bell with {v}, angle {:.2}", bell.angle);
            }
            _ => {}
        }
        if was {
            self.player.came_from(came_from);
        }
        let at = self.player.position() + feet;
        //* Running up the curve of a shoulder, it is higher than her feet for a moment.
        let under = if self.over_swing { 12.0 } else { 1.0 };
        self.over_swing = self.riding || ground.is_some_and(|g| at.y <= g.y + under);
    }

    //? The founder is where the great bell carries him, and tells the machine how high to
    //? swing it.
    fn seat_founder(&mut self, ctx: &mut Context<JourneyAction>) {
        use founder::Stage;
        let Some(bell) = self.great_swing.as_mut() else {
            return;
        };
        let feet = engine::Vec2::new(0.0, 16.0);
        for e in &mut self.enemies {
            let cracks = e.cracks;
            let Some(f) = &mut e.founder else {
                continue;
            };
            f.she_rides = self.riding || self.over_swing;
            match f.stage {
                Stage::Rim => {
                    //* Waiting for her, he has a hand on the wheel.
                    let turned = e.stage.map(entrance::heaves);
                    let foot = e.entity.position + feet;
                    f.grip =
                        turned.and_then(|(_, k)| Some(founder::hand_on_bar(foot, bell.tooth(k?))));
                    if let Some((turned, _)) = turned {
                        bell.pushed = turned;
                    }
                    let done = turned.map_or(1.0, |(t, _)| t / entrance::ALL_OF_IT);
                    bell.hang_low(great_swing::WOUND * (1.0 - done));
                }
                Stage::Leap { t, from } => {
                    let k = f32::from(t + 1) / f32::from(founder::LEAP);
                    let to = bell.at(engine::Vec2::ZERO) - feet;
                    let up = engine::Vec2::new(0.0, -150.0 * 4.0 * k * (1.0 - k));
                    e.entity.position = from + (to - from) * k + up;
                    e.entity.velocity = engine::Vec2::ZERO;
                    e.entity.facing_right = to.x > from.x;
                    f.stage = Stage::Leap { t: t + 1, from };
                    if t + 1 >= founder::LEAP {
                        f.stage = Stage::Bell;
                        f.along = 0.0;
                        bell.since_struck = 0;
                        log::debug!("PLAY the founder is on the bell");
                        self.pending_game_audio.push(AudioEvent::Toll);
                        self.pending_game_audio.push(AudioEvent::Hammer);
                        if self.menus.settings.shake {
                            ctx.trigger_shake(7.0, 0.35);
                        }
                    }
                }
                Stage::Bell | Stage::Rope => {
                    let x = bell.at(engine::Vec2::new(f.along, 0.0)).x;
                    if let Some(g) = bell.ground(x) {
                        e.entity.position = engine::Vec2::new(x, g.y) - feet;
                        e.entity.velocity = engine::Vec2::ZERO;
                        f.slope = g.slope;
                    }
                }
            }
            bell.drive = match f.stage {
                Stage::Bell => {
                    let n = usize::from(cracks.saturating_sub(founder::ON_RIM));
                    founder::SWINGS[n.min(founder::SWINGS.len() - 1)]
                }
                //* Once he has got it going it goes on going.
                Stage::Rim | Stage::Leap { .. }
                    if e.stage.is_none_or(|t| t >= entrance::CATCHES) =>
                {
                    entrance::IDLES
                }
                _ => 0.0,
            };
        }
    }

    //? The last of it, with nothing left to press: she hangs on what is left of the rope, the
    //? bell goes down into the pit with the founder on it, rings its one note, and cracks.
    fn play_ending(&mut self, ctx: &mut Context<JourneyAction>) {
        let (Some(mut end), Some(bell)) = (self.ending, self.great_swing.as_mut()) else {
            return;
        };
        end.t += 1;
        let floor = self.level.materials.as_ref().map_or(f32::MAX, |m| {
            let under = bell.at(engine::Vec2::new(0.0, great_swing::TALL - 4.0));
            art::world::floor_below(m, under - engine::Vec2::new(0.0, self.level.top))
                + self.level.top
        });
        let landed = bell.step(ctx.delta_time, None, floor);
        let feet = engine::Vec2::new(0.0, 16.0);
        for e in self.enemies.iter_mut().filter(|e| e.founder.is_some()) {
            e.entity.position = bell.at(engine::Vec2::ZERO) - feet;
        }
        if let Some(rope) = bell.end_of_rope() {
            let was = self.player.position();
            let hold = rope + engine::Vec2::new(0.0, 6.0);
            self.player.state = player::PlayerState::ChainHang;
            self.player.entity.velocity = engine::Vec2::ZERO;
            self.player.entity.combat = combat::CombatState::default();
            self.player.set_position(was + (hold - was) * 0.22);
            self.player.came_from(was);
        }
        if landed {
            end.landed = Some(0);
            log::debug!("PLAY the great bell rings");
            bell.since_struck = 0;
            self.pending_game_audio.push(AudioEvent::GreatBell);
            self.pending_game_audio.push(AudioEvent::Hammer);
            if self.menus.settings.shake {
                ctx.trigger_shake(13.0, 1.1);
            }
        } else if let Some(since) = &mut end.landed {
            *since += 1;
            if *since == CRACKS {
                self.pending_game_audio.push(AudioEvent::Crack);
                if self.menus.settings.shake {
                    ctx.trigger_shake(4.0, 0.3);
                }
            }
            bell.crack = (f32::from(since.saturating_sub(CRACKS)) / f32::from(CRACKING)).min(1.0);
        }
        self.prev_camera_x = self.camera_x;
        self.prev_camera_y = self.camera_y;
        if end.t > 10 {
            //* Down after it, and there it stays.
            let on = bell.at(engine::Vec2::new(0.0, great_swing::TALL * 0.204));
            let x = on.x - ctx.screen_width / 2.0;
            let y = on.y - ctx.screen_height / 2.0;
            let x = self.level.clamp_camera_x(x, ctx.screen_width);
            let y = self.level.clamp_camera_y(y, ctx.screen_height);
            self.camera_x += (x - self.camera_x) * 0.10;
            self.camera_y += (y - self.camera_y) * 0.14;
        }
        self.ending = Some(end);
        if end.landed.is_some_and(|s| s >= OVER) {
            self.ending = None;
            self.finish(ctx);
        }
    }

    //? She has come to where the last fight of the floor begins, for the first time.
    fn begin_entrance(&mut self) {
        use entrance::Who;
        if self.entrance.is_some() || self.player.is_dead || !self.player.is_grounded() {
            return;
        }
        let her = self.player.position();
        let found = self.enemies.iter().enumerate().find_map(|(i, e)| {
            let who = e.who().filter(|_| e.stage == Some(0) && e.is_alive())?;
            let d = her - e.spawn_position;
            let near = |x: f32, y: f32| d.x.abs() < x && d.y.abs() < y;
            let comes = match who {
                Who::Tower | Who::Hall | Who::Listener => near(230.0, 60.0),
                Who::Shafts => near(250.0, 90.0),
                //* From the bank, before she is over the metal.
                Who::Furnaces => e.wade.is_some_and(|w| {
                    her.x > w.lo - 110.0
                        && her.x < w.hi + 110.0
                        && (0.0..220.0).contains(&(w.still - her.y))
                }),
                Who::Founder => near(330.0, 60.0),
            };
            comes.then_some((i, who))
        });
        if let Some((enemy, who)) = found {
            log::debug!("PLAY {} {:?} comes in", self.clock.beat.tick(), who);
            self.entrance = Some(entrance::Entrance {
                enemy,
                who,
                t: 0,
                from: engine::Vec2::new(self.camera_x, self.camera_y),
                skipped: false,
                back: None,
                last: (her, 1.0),
                zoom: 1.0,
            });
            self.floor_title_t = None;
            self.unlock_stamp = None;
        }
    }

    //? Everything else holds still but what keeps the floor's time.
    fn play_entrance(&mut self, ctx: &mut Context<JourneyAction>, tick_rate: u32) {
        use entrance::{Spot, Who};
        let Some(mut scene) = self.entrance else {
            return;
        };
        let over = scene.step();
        for h in &mut self.hammers {
            h.step(&self.clock.beat);
        }
        for p in &mut self.pours {
            p.step(&self.clock.beat);
        }
        self.fill_pits();
        let breeze = self.breeze();
        if let Some(h) = &mut self.hangings {
            h.step(ctx.delta_time, config::GRAVITY, breeze);
        }
        self.rigging
            .step(&self.level, ctx.delta_time, breeze, None, None);
        self.swing_bell(ctx.delta_time);
        self.seat_founder(ctx);

        //? She comes to a stand.
        self.player.let_go();
        self.player.fixed_update(
            ctx.delta_time,
            self.clock.play_tick(),
            tick_rate,
            self.level.solid_aabbs(),
            self.level.one_way_aabbs(),
            self.level.wall_aabbs(),
            &self.physics_config,
        );
        self.pending_game_audio
            .append(&mut self.player.pending_audio);

        let Some(e) = self.enemies.get_mut(scene.enemy) else {
            self.entrance = None;
            return;
        };
        e.beat = Some(self.clock.beat);
        e.stage = Some(scene.t);
        e.fixed_update(
            ctx.delta_time,
            self.player.position(),
            self.level.all_aabbs(),
            self.level.wall_aabbs(),
            self.physics_config.gravity,
            self.physics_config.max_fall_speed,
            &self.warden_move_db,
            tick_rate,
        );
        let at = e.entity.position;
        if scene.back.is_none() {
            for sound in scene.who.sounds(scene.t) {
                match sound {
                    AudioEvent::Splash => {
                        let top = e.wade.map_or(at.y, |w| w.surface);
                        self.molten.splash(engine::Vec2::new(at.x - 14.0, top));
                        self.molten.splash(engine::Vec2::new(at.x + 16.0, top));
                    }
                    AudioEvent::Hammer if self.menus.settings.shake => {
                        ctx.trigger_shake(3.0, 0.2);
                    }
                    AudioEvent::Toll => {
                        if let Some(bell) = &mut self.great_swing {
                            bell.toll(0.0);
                        }
                        if self.menus.settings.shake {
                            ctx.trigger_shake(7.0, 0.6);
                        }
                    }
                    _ => {}
                }
                self.pending_game_audio.push(sound);
            }
        }
        self.molten.cool();

        let home = e.spawn_position;
        let on = e.stage_side;
        let still = e.wade.map(|w| w.still);
        let bell = self.great_swing.as_ref();
        let size = engine::Vec2::new(ctx.screen_width, ctx.screen_height);
        let level = &self.level;
        let who = scene.who;
        let spot = |spot: Spot, zoom: f32| {
            let at = match (spot, who) {
                (Spot::Rack, _) => home + engine::Vec2::new(on * entrance::ROW, 4.0),
                (Spot::Wheel, _) => {
                    bell.map_or(home, |b| b.wheel()) + engine::Vec2::new(-30.0, -14.0)
                }
                (Spot::Both, _) => {
                    let crown = bell.map_or(home, |b| b.crown());
                    engine::Vec2::new((crown.x + home.x) * 0.5, home.y - 60.0)
                }
                (_, Who::Furnaces) => engine::Vec2::new(home.x, still.unwrap_or(home.y) - 26.0),
                (_, Who::Listener) => home + engine::Vec2::new(0.0, 4.0),
                (_, Who::Founder) => home + engine::Vec2::new(-34.0, -34.0),
                _ => home + engine::Vec2::new(0.0, -6.0),
            };
            let seen = size / zoom;
            engine::Vec2::new(
                level.clamp_camera_x(at.x - seen.x / 2.0, seen.x),
                level.clamp_camera_y(at.y - seen.y / 2.0, seen.y),
            ) + seen / 2.0
        };
        let (view, zoom) = scene.view(scene.from + size / 2.0, spot);
        scene.zoom = zoom;
        (self.prev_camera_x, self.prev_camera_y) = (self.camera_x, self.camera_y);
        (self.camera_x, self.camera_y) = (view.x - size.x / 2.0, view.y - size.y / 2.0);

        if !over {
            self.entrance = Some(scene);
            return;
        }
        e.stage = None;
        if scene.who != Who::Founder {
            e.state = enemy::EnemyState::Approach;
        }
        self.entrance = None;
        if let Some(floor) = self.level.floor {
            self.met.enter(floor);
            if floor > 0 || !self.rung.is_empty() {
                self.record_run();
            }
        }
    }

    //? The metal where a Warden stands, as high as the ladles have filled it.
    fn fill_pits(&mut self) {
        for enemy in &mut self.enemies {
            let at = enemy.entity.position.x;
            if let Some(w) = &mut enemy.wade {
                w.surface = self
                    .pours
                    .iter()
                    .filter(|p| p.fills(engine::Vec2::new(at, w.still)))
                    .filter_map(|p| p.surface())
                    .fold(w.still, f32::min);
            }
        }
    }

    //? Bars above and below, and the name stamped between them.
    fn draw_entrance(&self, ctx: &mut Context<JourneyAction>) {
        let Some(scene) = self
            .entrance
            .as_ref()
            .filter(|_| self.state == GameState::InGame)
        else {
            return;
        };
        let cam = engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
        let (w, h) = (ctx.screen_width, ctx.screen_height);
        //* All of this is on the glass: as big whatever the view is doing behind it.
        let near = ctx.camera_zoom;
        let mid = cam + engine::Vec2::new(w, h) / 2.0;
        let glass = |x: f32, y: f32| mid + engine::Vec2::new(x - w / 2.0, y - h / 2.0) / near;
        let bar = (entrance::BARS * scene.away()).round();
        //* Wider than the view, for when it shakes.
        for y in [-20.0, h - bar] {
            ctx.draw_rect_layer(
                engine::RenderLayer::Debug,
                glass(-20.0, y),
                engine::Vec2::new(w + 40.0, bar + 20.0) / near,
                [0.0, 0.0, 0.0, 1.0],
            );
        }
        let Some((since, left)) = scene.stamp() else {
            return;
        };
        //? It comes down hot and cools to bronze.
        let name = scene.who.name();
        let heat = (1.0 - f32::from(since) / 26.0).max(0.0);
        let size = if since < 3 { 4.0 } else { 3.0 };
        let wide = art::font::Font::width(name, size);
        let tall = art::font::Font::height(size);
        let at = glass(((w - wide) / 2.0).round(), h - 62.0 - (tall / 2.0).round());
        let bronze = art::canvas::rgb(226, 176, 102);
        let white = art::canvas::rgb(255, 244, 214);
        let colour = art::canvas::mix(bronze, white, heat);
        for (down, col, a) in [(3.0, art::canvas::rgb(12, 8, 8), 0.8), (0.0, colour, 1.0)] {
            let at = at + engine::Vec2::new(0.0, down / near);
            self.font.draw(ctx, name, at, size / near, col, a * left);
        }
    }

    //? What a boss leaves standing where it waited.
    fn draw_stage(&self, ctx: &mut Context<JourneyAction>) {
        use entrance::Who;
        let Some((e, who)) = self.enemies.iter().find_map(|e| Some((e, e.who()?))) else {
            return;
        };
        let home = e.spawn_position;
        let floor = e.spawn_platform.map_or(home.y + 16.0, |p| p.min().y);
        let foot = engine::Vec2::new(home.x.round(), floor);
        let away = -e.stage_side;
        match who {
            Who::Tower => {
                let full = e.held().is_some_and(|h| h.bell.is_none());
                //* How much room a fallen bell leaves it.
                let post = foot.x + away * 24.0;
                let high = self
                    .great_bells
                    .iter()
                    .filter(|b| b.is_loose() && (b.centre_x() - post).abs() < 46.0)
                    .map(|b| ((foot.y - b.centre().y - 28.0) / 47.0).clamp(0.12, 1.0))
                    .fold(1.0, f32::min);
                art::ringer::draw_stand(ctx, foot, away, full, high);
            }
            Who::Listener => {
                let whole = e.listens().is_none_or(|(_, has)| !has);
                let near = foot - engine::Vec2::new(away * entrance::ROW, 0.0);
                art::casting::draw_rack(ctx, near, away, whole, e.row(), self.art_time);
            }
            Who::Founder => {
                let (Some(bell), Some(t)) = (&self.great_swing, e.stage) else {
                    return;
                };
                let feet = e.entity.position + engine::Vec2::new(0.0, 16.0);
                let (_, k) = entrance::heaves(t);
                let tooth = bell.tooth(k.unwrap_or(1.0));
                let hand = founder::hand_on_bar(feet, tooth);
                let n = (tooth - hand).normalize_or_zero();
                let mid = hand + n * 12.0;
                //* The machine has it: out of his hand, over and over, and down.
                let s = f32::from(t.saturating_sub(entrance::CATCHES)) / 60.0;
                let mid = mid + engine::Vec2::new(-150.0 * s, -130.0 * s + 420.0 * s * s);
                if s < 2.0 {
                    art::founder::draw_bar(ctx, mid, n.y.atan2(n.x) - 9.0 * s);
                }
            }
            _ => {}
        }
    }

    //? Rings of it going out through the pit, the flash of it, and the dark coming down.
    fn draw_ending(&self, ctx: &mut Context<JourneyAction>) {
        let (Some(end), Some(bell)) = (self.ending, &self.great_swing) else {
            return;
        };
        let Some(since) = end.landed else {
            return;
        };
        let (cam, size) = (
            engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y),
            engine::Vec2::new(ctx.screen_width, ctx.screen_height),
        );
        let t = f32::from(since);
        let from = bell.at(engine::Vec2::new(0.0, great_swing::TALL));
        for k in 0..5 {
            let age = t - k as f32 * 26.0;
            let r = age * 7.0;
            if !(0.0..900.0).contains(&r) {
                continue;
            }
            let n = (r * 1.6) as i32 + 8;
            let a = 0.5 * (1.0 - r / 900.0) * (1.0 - 0.15 * k as f32);
            for i in 0..n {
                let turn = std::f32::consts::PI * (1.0 + i as f32 / n as f32);
                let q = from + engine::Vec2::new(turn.cos(), turn.sin()) * r;
                let off = q - cam;
                if off.x > 0.0 && off.y > 0.0 && off.x < size.x && off.y < size.y {
                    ctx.draw_rect_additive_layer(
                        engine::RenderLayer::Effects,
                        q.round(),
                        engine::Vec2::splat(2.0),
                        [1.0, 0.82, 0.52, a],
                    );
                }
            }
        }
        let flash = (1.0 - t / 22.0).max(0.0);
        if flash > 0.0 {
            ctx.draw_rect_additive_layer(
                engine::RenderLayer::Effects,
                cam,
                size,
                [1.0, 0.86, 0.62, 0.55 * flash * flash],
            );
        }
        let dark = (t - f32::from(DARKENS)) / f32::from(OVER - DARKENS - 20);
        if dark > 0.0 {
            ctx.draw_rect_layer(
                engine::RenderLayer::Debug,
                cam - engine::Vec2::splat(20.0),
                size + engine::Vec2::splat(40.0),
                [0.0, 0.0, 0.0, dark.min(1.0)],
            );
        }
    }

    //? The descent is over: the credits, over the tower and whoever has come up into it.
    fn finish(&mut self, ctx: &mut Context<JourneyAction>) {
        let done = self.level.floor.map_or(0, |f| f as u8 + 1);
        self.menus.finished = self.menus.finished.max(done);
        self.menus.book.open(book::Leaf::Founder);
        self.run = None;
        self.menus.can_continue = false;
        self.save();
        self.menus.index = 0;
        self.menus.ignore_held_stick();
        let places = self.tower_places();
        log::debug!("the tower: {places:?}");
        self.tower = Some(art::tower::Tower::new(ctx, places));
        self.state = GameState::End;
    }

    fn reset_run(&mut self) {
        self.ending = None;
        self.entrance = None;
        self.met = met::Met::default();
        self.tally = save::Tally::default();
        self.tower = None;
        self.player
            .respawn(self.test_start.unwrap_or(self.level.player_spawn));
        self.respawn_at_spawn();
        self.player.abilities = Self::start_abilities(&self.level, self.dev_ui);
        self.collected.clear();
        self.rung.clear();
        self.checkpoint = None;
        self.unlock_stamp = None;
        self.fresh = false;
        self.point_popup = None;
        self.points = None;
        self.point_came = None;
        self.floor_title_t = None;
    }

    //? Where she comes back after dying: beside the last shrine she rang, else the start.
    fn respawn_point(&self) -> engine::Vec2 {
        match self.checkpoint {
            Some(i) => engine::Vec2::new(
                self.level.bells[i].x + 14.0,
                self.level.bell_floors[i] - config::PLAYER_HEIGHT / 2.0 - 1.0,
            ),
            None => self.test_start.unwrap_or(self.level.player_spawn),
        }
    }

    //? She starts, and comes back, looking the way the floor goes: toward the next shrine,
    //? or from the last one toward the way out.
    fn face_onward(&mut self) {
        let here = self.player.position().x;
        if let Some(right) = self.level.onward(self.checkpoint, here) {
            self.player.entity.facing_right = right;
        }
    }

    fn starts_with_splash() -> bool {
        std::env::var_os("JOURNEY_SPLASH").is_some() || !Self::autoplay_requested()
    }

    fn autoplay_requested() -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::env::var_os("JOURNEY_SCRIPT").is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    //? Her blade coming down on something: it throws her up again. A worker's helm rings and
    //? it reels; nothing dies of it.
    fn strike_down(&mut self, ctx: &mut Context<JourneyAction>) {
        if self.player.is_dead || self.player.state != player::PlayerState::AttackDown {
            return;
        }
        let Some(blade) = self
            .player
            .entity
            .hitbox_volume
            .as_ref()
            .filter(|v| v.active)
            .map(|v| v.world_aabb(self.player.entity.position, self.player.facing_right()))
        else {
            return;
        };
        let her = self.player.position();
        let mut on = None;
        if self.molten.struck(&blade) {
            on = Some(("drop", 5));
        } else if let Some(enemy) = self.enemies.iter_mut().find(|e| {
            e.is_alive()
                && !e.is_kneeling()
                && match e.wade {
                    Some(w) => {
                        let helm = w.helm(e.entity.position.x, e.entity.facing_right);
                        her.y < helm.center.y && blade.check_collision(&helm)
                    }
                    None => {
                        her.y < e.entity.position.y - 8.0
                            && blade.check_collision(&e.entity.hurtbox())
                    }
                }
        }) {
            on = if enemy.wade.is_some() {
                if enemy.crack_helm() {
                    self.clock.hitstop(9);
                    self.pending_game_audio.push(AudioEvent::ParryNote(0));
                    self.pending_game_audio.push(AudioEvent::Hit);
                    Some(("cracked helm", 0))
                } else {
                    Some(("helm", 2))
                }
            } else {
                enemy.ring_helm();
                Some(("helm", 3))
            };
        } else if let Some(bell) = self.rigging.bells.iter_mut().find(|b| {
            let body = engine::AABB::new(b.centre(), engine::Vec2::new(26.0, 26.0));
            her.y < b.centre().y - 6.0 && blade.check_collision(&body)
        }) {
            let side = (bell.centre().x - her.x).clamp(-1.0, 1.0);
            bell.knock(engine::Vec2::new(
                side * 60.0 - self.player.velocity().x * 0.4,
                0.0,
            ));
            on = Some(("bell", 2));
        } else if self
            .hammers
            .iter()
            .any(|h| her.y < h.head().min().y && blade.check_collision(&h.head()))
        {
            on = Some(("hammer", 1));
        }
        let Some((what, note)) = on else {
            return;
        };
        log::debug!("PLAY {} bounce off {what}", self.clock.beat.tick());
        self.player.bounce();
        self.clock.hitstop(3);
        if self.menus.settings.shake {
            ctx.trigger_shake(1.5, 0.08);
        }
        self.pending_game_audio.push(AudioEvent::Turned);
        self.pending_game_audio.push(AudioEvent::ParryNote(note));
    }

    //? A Moulder sees her raise a parry. Not one thrown at somebody else's blow, or at a drop:
    //? what she has to answer, she can answer.
    fn show_flinch(&mut self) {
        let combat = &self.player.entity.combat;
        let parrying = combat.current_move == Some(combat::moves::MoveId::Parry);
        let raised = parrying && !self.was_parrying;
        self.was_parrying = parrying;
        let her = self.player.position();
        if !raised || self.molten.near(her, 70.0) {
            return;
        }
        let near = |e: &Enemy| e.is_alive() && (e.entity.position - her).length() < 90.0;
        let meant = |e: &Enemy| {
            let coming = matches!(
                e.state,
                enemy::EnemyState::MeleeWindup { .. } | enemy::EnemyState::Attacking
            );
            coming && (e.enemy_type != enemy::EnemyType::Moulder || e.glints())
        };
        if self.enemies.iter().any(|e| near(e) && meant(e)) {
            return;
        }
        for e in self.enemies.iter_mut().filter(|e| near(e)) {
            e.sees_parry = true;
        }
    }

    //? A mould gone to pieces: loam and sparks, and the crack of it.
    fn burst_moulds(&mut self, ctx: &mut Context<JourneyAction>, tick_rate: u32) {
        let mut any = false;
        for e in self.enemies.iter_mut().filter(|e| e.burst) {
            e.burst = false;
            any = true;
            let long = config::scale_ticks(26, tick_rate);
            for up in [-12.0, 6.0] {
                let position = e.entity.position + engine::Vec2::new(0.0, up);
                self.vfx_bursts.push(VfxBurst {
                    position,
                    timer: long,
                    max_timer: long,
                });
                self.molten.splash(position);
            }
        }
        if any {
            self.pending_game_audio.push(AudioEvent::Hit);
            self.pending_game_audio.push(AudioEvent::Turned);
            self.clock.hitstop(6);
            if self.menus.settings.shake {
                ctx.trigger_shake(6.0, 0.25);
            }
        }
    }

    //? The dark the Listener fights in: everything but a little round her rod, and more of it
    //? for a moment whenever bronze meets bronze.
    fn draw_hush(&self, ctx: &mut Context<JourneyAction>) {
        if self.hush < 0.02 {
            return;
        }
        const CELL: f32 = 8.0;
        let cam = engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
        let her = self.player.interp_position(ctx.interpolation_alpha);
        let reach = 22.0 + 130.0 * self.spark;
        let at = |n: i32, from: f32| ((from / CELL).floor() + n as f32) * CELL;
        for j in 0..=(ctx.screen_height / CELL) as i32 + 1 {
            let y = at(j, cam.y);
            let mut run: Option<(f32, f32)> = None;
            let last = (ctx.screen_width / CELL) as i32 + 2;
            for i in 0..=last {
                let x = at(i, cam.x);
                let d = (engine::Vec2::new(x + 4.0, y + 4.0) - her).length();
                let lit = (1.0 - (d - reach * 0.4).max(0.0) / reach).clamp(0.0, 1.0);
                //* In steps, so that rows of cells draw as one.
                let a = ((1.0 - 0.85 * lit) * 8.0).round() / 8.0;
                let same = run.is_some_and(|(_, was)| was == a);
                if same && i < last {
                    continue;
                }
                if let Some((from, was)) = run {
                    ctx.draw_rect_layer(
                        engine::RenderLayer::World,
                        engine::Vec2::new(from, y),
                        engine::Vec2::new(x - from, CELL),
                        [0.004, 0.004, 0.006, 0.93 * was * self.hush],
                    );
                }
                run = Some((x, a));
            }
        }
    }

    fn respawn_at_spawn(&mut self) {
        self.player.entity.position = self.level.player_spawn;
        self.player.entity.velocity = engine::Vec2::ZERO;
        self.camera_x = (self.level.player_spawn.x - self.initial_screen_height / 2.0).max(0.0);
        self.camera_y = self.level.clamp_camera_y(
            self.level.player_spawn.y - self.initial_screen_height / 2.0,
            self.initial_screen_height,
        );
        self.prev_camera_x = self.camera_x;
        self.prev_camera_y = self.camera_y;
        self.enemies = Self::build_enemies(&self.level, &self.met);
        self.returning.clear();
        self.great_bells = Self::build_great_bells(&self.level);
        self.great_swing = Self::build_great_swing(&self.level);
        self.molten = molten::Molten::default();
    }

    fn update_music_state(&mut self, ctx: &mut Context<JourneyAction>) {
        let desired = match self.state {
            GameState::StartMenu { .. } => AudioMusicState::StartScreen,
            GameState::InGame
            | GameState::Paused
            | GameState::Splash
            | GameState::Title { .. }
            | GameState::Pages { .. }
            | GameState::Workshop
            | GameState::Results
            | GameState::End => AudioMusicState::InGame,
        };

        if desired != self.audio_music_state {
            ctx.audio.stop_loop_sfx(0.1);

            match desired {
                AudioMusicState::None => {
                    ctx.audio.stop_music(1.0);
                    ctx.audio.stop_ambience(1.0);
                }
                AudioMusicState::StartScreen => {
                    if let Some(data) = self.audio_assets.start_audio.get() {
                        ctx.audio.play_music(data, 1.0);
                    }
                    ctx.audio.stop_ambience(1.0);
                }
                AudioMusicState::InGame => {
                    if let Some(data) = self.floor_music() {
                        ctx.audio.play_music(data, 1.0);
                    }
                    if let Some(data) = self.audio_assets.ambient_audio.get() {
                        ctx.audio.play_ambience(data, 1.0);
                    }
                }
            }
            self.audio_music_state = desired;
        }

        //? WASM autoplay unlock recovery:
        //* State may already match `desired` while no loop is active. Re-attempt the desired loops.
        match desired {
            AudioMusicState::None => {}
            AudioMusicState::StartScreen => {
                if !ctx.audio.has_active_music()
                    && let Some(data) = self.audio_assets.start_audio.get()
                {
                    ctx.audio.play_music(data, 0.25);
                }
            }
            AudioMusicState::InGame => {
                if !ctx.audio.has_active_music()
                    && let Some(data) = self.floor_music()
                {
                    ctx.audio.play_music(data, 0.25);
                }
                if !ctx.audio.has_active_ambience()
                    && let Some(data) = self.audio_assets.ambient_audio.get()
                {
                    ctx.audio.play_ambience(data, 0.25);
                }
            }
        }
    }

    //? Play by play, for working out why she dies (RUST_LOG=game=debug): every press that
    //? matters in a fight and what she was doing when it came.
    //? The metal standing in the channels, for drawing: each stretch of open cells, down to
    //? the stone under it.
    fn channels(&self) -> Vec<art::world::Channel> {
        let Some(m) = &self.level.materials else {
            return Vec::new();
        };
        let top = self.level.top;
        let mut out: Vec<art::world::Channel> = Vec::new();
        for (n, p) in self.pours.iter().enumerate() {
            let Some(surface) = p.surface() else {
                continue;
            };
            let row = ((surface - top) / 16.0).floor() as usize;
            let last = ((p.area.max().y - top) / 16.0).round() as usize;
            let cols = (p.area.min().x / 16.0) as usize..(p.area.max().x / 16.0) as usize;
            for col in cols {
                let deep = (row..last)
                    .take_while(|&r| {
                        matches!(m.material_at(col, r), None | Some(ldtk::Material::Timber))
                    })
                    .count();
                if deep == 0 {
                    continue;
                }
                //* Over standing metal it covers that one's skin: one body, no seam.
                let on = m.material_at(col, row + deep) == Some(ldtk::Material::Molten);
                let under = if on { 16.0 } else { 0.0 };
                let left = col as f32 * 16.0;
                let bottom = top + (row + deep) as f32 * 16.0 + under;
                match out.last_mut() {
                    Some(c) if c.seed == n && c.right == left && c.bottom == bottom => {
                        c.right += 16.0;
                    }
                    _ => out.push(art::world::Channel {
                        left,
                        right: left + 16.0,
                        surface,
                        bottom,
                        seed: n,
                        lands: p.lands(),
                        reach: p.reach(),
                        stirred: p.stream().is_some_and(|s| s.max().y >= surface - 2.0),
                    }),
                }
            }
        }
        out
    }

    fn note_presses(&self, ctx: &Context<JourneyAction>) {
        for (action, name) in [
            (JourneyAction::Block, "parry"),
            (JourneyAction::Attack, "attack"),
            (JourneyAction::Dash, "dash"),
        ] {
            if ctx.input.is_action_just_pressed(action) {
                let combat = &self.player.entity.combat;
                log::debug!(
                    "PLAY {} press {name} busy={:?}/{:?}/{} dead={}",
                    self.clock.beat.tick(),
                    combat.current_move,
                    combat.phase,
                    combat.frame_timer,
                    self.player.is_dead
                );
            }
        }
    }

    //? Frame times in play, for the same log: each slow frame and where she was, and a
    //? line every ten seconds.
    fn note_frame(&mut self, dt: f32) {
        let ms = dt * 1000.0;
        let f = &mut self.frame_log;
        f.count += 1;
        f.total += ms;
        f.worst = f.worst.max(ms);
        if ms > 25.0 {
            f.slow += 1;
            log::debug!("FRAME {ms:.1} ms at {}", self.player.position());
        }
        if f.total >= 10_000.0 {
            log::debug!(
                "FRAMES {} in 10 s, mean {:.2} ms, worst {:.1} ms, slow {}",
                f.count,
                f.total / f.count as f32,
                f.worst,
                f.slow
            );
            *f = FrameLog::default();
        }
    }

    fn note_death(&self, by: &str) {
        let combat = &self.player.entity.combat;
        log::debug!(
            "PLAY {} died by={by} doing={:?}/{:?}/{} at {}",
            self.clock.beat.tick(),
            combat.current_move,
            combat.phase,
            combat.frame_timer,
            self.player.position()
        );
    }

    //? Splash, title and what is opened from them: the overture plays.
    fn before_play(&self) -> bool {
        matches!(
            self.state,
            GameState::Splash
                | GameState::Title { leave: None }
                | GameState::Workshop
                | GameState::Pages {
                    from: pages::Opened::Title
                }
        )
    }

    //? The title's tune is the tower's, whichever floor is waiting behind it.
    fn drone_wanted(&self) -> usize {
        if self.before_play() {
            0
        } else {
            self.audio_assets.piece
        }
    }

    //? The floors have the score's drone under them; old ASCII levels keep their loop.
    fn floor_music(&mut self) -> Option<&engine::StaticSoundData> {
        if self.level.materials.is_some() {
            let piece = self.drone_wanted();
            self.audio_assets.drones[piece].get()
        } else {
            self.audio_assets.bg_music.get()
        }
    }

    //? The pages of the Listener's book that open here: what she stands close to, and whoever
    //? is beaten. Returns whether one did.
    fn read_on(&mut self) -> bool {
        use book::Leaf;
        //* A few times a second is often enough.
        let due = self.clock.beat.tick().is_multiple_of(10) && !self.player.is_dead;
        let Some(floor) = self.level.floor.filter(|_| due) else {
            return false;
        };
        let her = self.player.position();
        let near = |at: engine::Vec2, x: f32, y: f32| {
            let d = (at - her).abs();
            d.x < x && d.y < y
        };
        let mut seen: Vec<Leaf> = book::place(floor).into_iter().collect();
        for e in self
            .enemies
            .iter()
            .filter(|e| near(e.entity.position, 130.0, 70.0))
        {
            if e.enemy_type != enemy::EnemyType::Warden {
                seen.extend(book::worker(e.enemy_type));
            } else if e.is_kneeling() || !e.is_alive() {
                seen.extend(book::boss(floor));
                if e.duel.is_some() {
                    seen.push(Leaf::Tuner);
                }
            }
        }
        if let Some(animals) = &self.animals {
            let lift = engine::Vec2::new(0.0, self.level.top);
            let close = animals
                .shown()
                .into_iter()
                .filter(|a| near(a.at + lift, 110.0, 80.0));
            seen.extend(close.map(|a| book::creature(a.species)));
        }
        if !self.rung.is_empty() {
            seen.push(Leaf::Shrines);
        }
        if self.hammers.iter().any(|h| near(h.foot, 90.0, 60.0)) {
            seen.push(Leaf::Hammers);
        }
        if self.level.pours.iter().any(|p| near(p.1, 150.0, 160.0)) {
            seen.push(Leaf::Ladles);
        }
        //* Out on its face, and not only in sight of it.
        let wide = self.level.materials.as_ref().map_or(1, |m| m.cols) as f32 * 16.0;
        let across = her.x / wide;
        if floor == 4 && (0.25..0.75).contains(&across) {
            seen.push(Leaf::GreatBell);
        }
        seen.into_iter().fold(false, |any, leaf| {
            let new = self.menus.book.open(leaf);
            if new {
                log::debug!("PLAY {} page {leaf:?}", self.clock.beat.tick());
            }
            any | new
        })
    }

    //? They go on through entrances and all the rest: nothing there is about them.
    fn step_animals(&mut self) {
        let lift = engine::Vec2::new(0.0, self.level.top);
        let mut noises = std::mem::take(&mut self.noises);
        noises.iter_mut().for_each(|n| n.0 -= lift);
        let Some(animals) = &mut self.animals else {
            return;
        };
        let her = self.player.position() - lift;
        let around = animals::Around {
            her,
            noises: &noises,
            fight: self.enemies.iter().any(|e| e.is_alive() && e.in_fight()),
        };
        let mut heard = Vec::new();
        animals.step(&around, &mut heard);
        for (sound, at) in heard {
            let off = (at - her).abs();
            if off.x < 380.0 && off.y < 260.0 {
                self.pending_game_audio.push(match sound {
                    animals::Sound::Wings => AudioEvent::Wings,
                    animals::Sound::Leather => AudioEvent::Leather,
                    animals::Sound::Squeak => AudioEvent::Squeak,
                });
            }
        }
    }

    //? What the animals hear of this frame's sounds. Hammers are put in where they fall.
    fn note_noises(&mut self) {
        let her = self.player.position();
        let far = |e: &AudioEvent| match e {
            AudioEvent::GreatBell => 100_000.0,
            AudioEvent::Boom => 420.0,
            AudioEvent::Toll => 320.0,
            AudioEvent::ParryNote(_) | AudioEvent::Turned => 190.0,
            _ => 0.0,
        };
        let reach = self.pending_game_audio.iter().map(far).fold(0.0, f32::max);
        if reach > 0.0 && self.state == GameState::InGame {
            self.noises.push((her, reach));
        }
    }

    //? One tick of the score: who is fighting, and the notes that brings.
    fn tick_score(&mut self) {
        if self.level.materials.is_none() {
            return;
        }
        let mut scene = score::Scene {
            she_is_down: self.player.is_dead,
            ..Default::default()
        };
        let up = |e: &&Enemy| e.is_alive() && !e.is_kneeling();
        for e in self.enemies.iter().filter(up) {
            scene.standing += 1;
            if e.in_fight() && !scene.she_is_down {
                scene.workers = scene.workers.saturating_add(1);
                scene.warden |= e.enemy_type == enemy::EnemyType::Warden;
            }
        }
        self.score
            .tick(&self.clock.beat, scene, &mut self.score_notes);
    }

    fn play_score(&mut self, ctx: &mut Context<JourneyAction>) {
        //* Nothing plays over the great bell's one note, nor while the last two come in.
        let quiet = self
            .entrance
            .as_ref()
            .is_some_and(|e| matches!(e.who, entrance::Who::Listener | entrance::Who::Founder));
        if self.ending.is_some() || quiet {
            self.score_notes.clear();
        }
        for note in self.score_notes.drain(..) {
            log::debug!("score {:?} {:.2}", note.voice, note.gain);
            self.audio_assets.play_note(note, &mut ctx.audio);
        }
        if self.audio_music_state != AudioMusicState::InGame || self.level.materials.is_none() {
            self.drone_level = -1.0;
            return;
        }
        let wanted = Some(self.drone_wanted());
        if self.drone_of != wanted {
            //* The first one was started by `update_music_state`.
            if self.drone_of.is_some()
                && let Some(data) = self.floor_music()
            {
                ctx.audio.play_music(data, 3.0);
                self.drone_level = -1.0;
            }
            self.drone_of = wanted;
        }
        //? The drone rises for a fight and sinks behind the menus.
        let quiet = self
            .entrance
            .as_ref()
            .is_some_and(|e| matches!(e.who, entrance::Who::Listener | entrance::Who::Founder));
        let part = if self.ending.is_some() || quiet {
            0.0
        } else if self.state == GameState::InGame {
            self.score.drone()
        } else if self.tower.as_ref().is_some_and(|t| t.is_empty()) {
            //* Nobody came up: not a sound.
            0.0
        } else {
            0.3
        };
        let level = ctx.audio.effective_volume(engine::AudioTrack::Music) * f64::from(part);
        if ctx.audio.has_active_music() && (level - self.drone_level).abs() > 1e-4 {
            ctx.audio.set_music_live_volume(level, 1.2);
            self.drone_level = level;
        }
    }

    fn dispatch_pending_audio(&mut self, ctx: &mut Context<JourneyAction>) {
        self.note_noises();
        //? Dedup and dispatch game-specific audio events
        self.pending_game_audio.sort_unstable();
        self.pending_game_audio.dedup();
        for event in self.pending_game_audio.drain(..) {
            self.audio_assets.dispatch(event, &mut ctx.audio);
        }

        //? Dispatch engine UI audio events (hover, click, checkbox, etc.)
        for ui_event in ctx.pending_ui_audio.drain(..) {
            self.audio_assets.dispatch_ui(ui_event, &mut ctx.audio);
        }
    }
}

impl GameApp for JourneyGame {
    type Action = JourneyAction;

    fn window_title() -> &'static str {
        "Strike A Note"
    }

    fn window_icon() -> Option<&'static [u8]> {
        Some(include_bytes!("../../web/public/favicon.png"))
    }

    fn app_id() -> Option<&'static str> {
        Some("strike-a-note")
    }

    fn wasm_ready_event() -> Option<&'static str> {
        Some("journey:first-frame")
    }

    fn init(ctx: &mut Context<JourneyAction>) -> Self {
        input::setup_default_bindings(&mut ctx.input);

        //? Create level with infinite generation
        //? The floor a saved descent is on, so CONTINUE is there at once. Scripts start at the top.
        let saved = save::load();
        let floor = saved.run.as_ref().map_or(0, |r| r.floor);
        let floor = if Self::autoplay_requested() && std::env::var_os("JOURNEY_TITLE").is_none() {
            0
        } else {
            floor
        };
        let level = Level::load(ctx.screen_width, ctx.screen_height, floor);
        #[cfg(not(target_arch = "wasm32"))]
        let world_art = Self::build_world_art(&level, ctx);
        //* The web build paints it between frames while the splash plays (`between_frames`).
        #[cfg(target_arch = "wasm32")]
        let world_art = None;
        let great_bells = Self::build_great_bells(&level);
        let great_swing = Self::build_great_swing(&level);
        let hangings = Self::build_hangings(&level);
        Self::apply_settings(&saved.settings, ctx);

        //? Initialize player with animations

        //? Spawn player at the ASCII-defined @ tile.
        let start_pos = level.player_spawn;
        let mut player = Player::new(start_pos);
        player.abilities = Self::start_abilities(&level, Self::dev_requested());

        //? Spawn enemies from level data and bind each to its platform.
        let enemies = Self::build_enemies(&level, &met::Met::default());

        //? Derive initial camera position directly from spawn so there is no lerp on frame 1.
        let init_camera_x = (start_pos.x - ctx.screen_width / 2.0).max(0.0);
        let init_camera_y =
            level.clamp_camera_y(start_pos.y - ctx.screen_height / 2.0, ctx.screen_height);

        #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
        let mut game = Self {
            player,
            enemies,
            projectiles: ProjectilePool::new(),
            level,
            camera_x: init_camera_x,
            camera_y: init_camera_y,
            prev_camera_x: init_camera_x,
            prev_camera_y: init_camera_y,
            scene: GameScene {
                show_collision_box: false,
                ..Default::default()
            },
            physics_config: PhysicsConfig::default(),
            enemy_move_db: MoveDatabase::enemies(),
            warden_move_db: MoveDatabase::warden(),
            molten: molten::Molten::default(),
            initial_screen_height: ctx.screen_height,
            screen_initialized: false,
            init_frame_count: 0,
            clock: beat::GameClock::new(config::DEFAULT_BPM),
            world_art,
            stored_art: HashMap::new(),
            painting: None,
            #[cfg(target_arch = "wasm32")]
            last_frame: None,
            run: saved.run.clone(),
            met: met::Met::default(),
            returning: Vec::new(),
            tower: None,
            hatch_t: art::shaft::HATCH_SECONDS,
            falling_in: false,
            ember_depth: 0.0,
            tuner: art::tuner::Tuner::new(),
            listener: art::tuner::Tuner::new(),
            was_parrying: false,
            hush: 0.0,
            animals: None,
            noises: Vec::new(),
            spark: 0.0,
            art_time: 0.0,
            menu_time: 0.0,
            was_playing: false,
            was_sliding: false,
            dev_ui: Self::dev_requested(),
            workshop: None,
            workshop_from: 0,
            frames: workshop::Frames::new(600),
            tuning: Default::default(),
            getting_ready: None,
            bench_floors: Default::default(),
            bench: None,
            kept_fps: 60,
            #[cfg(not(target_arch = "wasm32"))]
            bench_asked: false,
            menus: {
                let mut m = screens::Menus::new(Self::dev_requested());
                m.settings = saved.settings;
                m.finished = saved.finished;
                m.book = saved.book;
                m.can_continue = saved.run.is_some();
                m.load_pages(ctx);
                m.title_style = art::title::TitleStyle::from_env();
                m
            },
            font: art::font::Font::new(ctx),
            title_art: art::title::TitleArt::new(ctx, art::title::TitleStyle::from_env()),
            splash_art: art::splash::Splash::new(ctx),
            splash_held: true,
            overture: if Self::starts_with_splash() {
                overture::Overture::default()
            } else {
                overture::Overture::struck()
            },
            great_bells,
            great_swing,
            great_art: None,
            riding: false,
            over_swing: false,
            off_swing: 0,
            bell_struck: false,
            entrance: None,
            ending: None,
            hangings,
            rigging: rigging::Rigging::default(),
            hammers: Vec::new(),
            pours: Vec::new(),
            surges: Vec::new(),
            ripple: None,
            note_due: false,
            boom: None,
            near: 1.0,
            whirl: None,
            cut_line: None,
            offering: None,
            floor_title_t: None,
            out_of_dark: 0.0,
            collected: Vec::new(),
            rung: Vec::new(),
            checkpoint: None,
            unlock_stamp: None,
            fresh: false,
            point_popup: None,
            points: None,
            point_came: None,
            pages_held: None,
            #[cfg(not(target_arch = "wasm32"))]
            autoplay: autoplay::Autoplay::from_env(),
            death_respawn_timer: 0,
            vfx_bursts: Vec::new(),
            using_gamepad: false,
            menu_index: 0,
            //? Scripted play skips the title unless JOURNEY_TITLE is set, and the splash unless
            //? JOURNEY_SPLASH is.
            state: if Self::starts_with_splash() {
                GameState::Splash
            } else if Self::autoplay_requested() && std::env::var_os("JOURNEY_TITLE").is_none() {
                GameState::InGame
            } else {
                GameState::Title { leave: None }
            },
            #[cfg(not(target_arch = "wasm32"))]
            audio_assets: AudioAssets::load(),
            #[cfg(target_arch = "wasm32")]
            audio_assets: AudioAssets::boot(Some(floor)),
            score: score::Score::default(),
            score_notes: Vec::new(),
            drone_level: -1.0,
            drone_of: None,
            frame_log: FrameLog::default(),
            tally: save::Tally::default(),
            death_counted: false,
            audio_music_state: AudioMusicState::None,
            pending_game_audio: Vec::new(),
            test_start: None,
            #[cfg(feature = "bot")]
            bot: bot::Bot::default(),
        };
        //? JOURNEY_CHECKPOINT=n starts at shrine n as if rung (for testing a floor's later parts).
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(n) = std::env::var("JOURNEY_CHECKPOINT")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|n| *n < game.level.bells.len())
        {
            game.rung.push(n);
            game.checkpoint = Some(n);
            //? She would have picked up the floor's moves on the way here.
            for (i, (_, mv)) in game.level.unlocks.iter().enumerate() {
                game.player.abilities.grant(*mv);
                game.collected.push(i);
            }
            let at = game.respawn_point();
            game.player.respawn(at);
            game.camera_x = game
                .level
                .clamp_camera_x(at.x - ctx.screen_width / 2.0, ctx.screen_width);
            game.camera_y = game
                .level
                .clamp_camera_y(at.y - ctx.screen_height / 2.0, ctx.screen_height);
            game.prev_camera_x = game.camera_x;
            game.prev_camera_y = game.camera_y;
        }
        //? JOURNEY_AT=x,y starts her standing in cell (x, y) of the level, all moves given
        //? (for looking at a part of a floor).
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((x, y)) = std::env::var("JOURNEY_AT").ok().and_then(|v| {
            let (x, y) = v.split_once(',')?;
            Some((x.trim().parse::<f32>().ok()?, y.trim().parse::<f32>().ok()?))
        }) {
            let at = engine::Vec2::new(
                x * 16.0 + 8.0,
                game.level.top + (y + 1.0) * 16.0 - config::PLAYER_HEIGHT / 2.0 - 1.0,
            );
            game.test_start = Some(at);
            game.player.abilities = player::Abilities::ALL;
            game.player.respawn(at);
            game.camera_x = game
                .level
                .clamp_camera_x(at.x - ctx.screen_width / 2.0, ctx.screen_width);
            game.camera_y = game
                .level
                .clamp_camera_y(at.y - ctx.screen_height / 2.0, ctx.screen_height);
            game.prev_camera_x = game.camera_x;
            game.prev_camera_y = game.camera_y;
        }
        game.tune_in();
        game.hang_bells();
        game.face_onward();
        game
    }

    fn fixed_update(&mut self, ctx: &mut Context<JourneyAction>, fixed_time: &FixedTime) {
        //? Scripted play counts engine ticks from launch, in every state (menus included).
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(script) = &mut self.autoplay {
            script.apply(fixed_time.tick, ctx);
        }
        if self.state == GameState::InGame {
            self.play_bench(ctx);
        }
        #[cfg(feature = "bot")]
        if self.state == GameState::InGame {
            bot::step(self, ctx, fixed_time.tick);
        }
        //? The title's clock; leaving, the clapper swings on but nothing more is played.
        if self.before_play() {
            self.overture.tick(&mut self.score_notes);
        } else if matches!(self.state, GameState::Title { .. }) {
            self.overture.tick(&mut Vec::new());
        }

        //? State Machine Handling
        match self.state {
            GameState::Splash
            | GameState::StartMenu { .. }
            | GameState::Paused
            | GameState::Title { .. }
            | GameState::Pages { .. }
            | GameState::Workshop
            | GameState::Results
            | GameState::End => return,
            GameState::InGame => {}
        }

        //? The beat advances every tick; hitstop holds gameplay but not the beat.
        let running = self.clock.tick();
        self.tick_score();
        if !running {
            return;
        }
        self.step_animals();

        if self.ending.is_some() {
            self.play_ending(ctx);
            return;
        }
        self.begin_entrance();
        if self.entrance.is_some() {
            self.play_entrance(ctx, fixed_time.tick_rate());
            return;
        }

        //? Without the hook, or with no throw left, there is nothing to grapple.
        let can_throw = self.player.abilities.hook && self.player.grapple_charges.ready > 0;
        let on_the_hook = matches!(
            self.player.state,
            crate::player::PlayerState::GrapplePull
                | crate::player::PlayerState::GrappleSlingshot
                | crate::player::PlayerState::ChainHang
                | crate::player::PlayerState::Swing
        );
        if !can_throw && !on_the_hook {
            self.player.grapple_target = None;
            self.player.grapple_chain = None;
            self.player.grapple_is_enemy_target = false;
        }
        //? Update grapple target: nearest node OR staggered enemy.
        //? Staggered enemies in reach take priority over static nodes.
        //? Skip during GrapplePull/Slingshot, the target is locked when the pull begins.
        if can_throw && !on_the_hook {
            let player_pos = self.player.position();
            let range = config::GRAPPLE_DETECT_RANGE;

            let last = self.player.last_anchor;
            let dynamic_target = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, e)| e.is_staggered() && e.wade.is_none())
                .filter(|(i, _)| self.player.last_worker != Some(*i))
                .map(|(i, e)| (i, e.hook_point()))
                .filter(|(_, at)| (*at - player_pos).length() <= range * 1.5)
                .filter(|(_, at)| last.is_none_or(|a| (a - *at).length() > 24.0))
                .min_by(|a, b| {
                    let far = |at: engine::Vec2| (at - player_pos).length();
                    far(a.1).total_cmp(&far(b.1))
                });

            if let Some((i, at)) = dynamic_target {
                self.player.grapple_target = Some(at);
                self.player.grapple_worker = Some(i);
                self.player.worker_hangs = self.enemies[i].hang.is_some();
                self.player.grapple_is_enemy_target = true;
                self.player.grapple_bell = None;
                self.player.grapple_chain = None;
            } else {
                //? Fixed anchors, and the chains of great bells still hanging.
                let walls = self.level.wall_aabbs();
                let chains = self.great_bells.iter().enumerate().flat_map(|(b, bell)| {
                    (0..2).filter_map(move |i| bell.hold(i).map(|a| (a, Some((b, i)))))
                });
                let near = |a: engine::Vec2| (a - player_pos).length();
                let bell = self
                    .rigging
                    .bells
                    .iter()
                    .enumerate()
                    .filter(|(i, b)| Some(*i) != self.player.last_bell && near(b.centre()) <= range)
                    .min_by(|a, b| near(a.1.centre()).total_cmp(&near(b.1.centre())));
                let node = bell.map(|(_, b)| (b.centre(), None));
                let target = chains
                    .filter(|&(a, _)| {
                        near(a) <= config::GRAPPLE_CHAIN_RANGE
                            && enemy::check_line_of_sight(player_pos, a, walls)
                    })
                    .chain(node)
                    .min_by(|a, b| near(a.0).total_cmp(&near(b.0)));
                self.player.grapple_chain = target.and_then(|(_, c)| c);
                self.player.grapple_bell = bell
                    .map(|(i, _)| i)
                    .filter(|_| target.is_some() && self.player.grapple_chain.is_none());
                //* The hook goes for the bell's lip.
                self.player.grapple_target = match self.player.grapple_bell {
                    Some(i) => Some(self.rigging.bells[i].hold()),
                    None => target.map(|(a, _)| a),
                };
                self.player.grapple_is_enemy_target = false;
                self.player.grapple_worker = None;
                self.player.worker_hangs = false;
            }
            //? The bell over the pit, if it is nearer.
            self.player.grapple_great = None;
            if let Some(bell) = self
                .great_swing
                .as_ref()
                .filter(|_| dynamic_target.is_none())
            {
                let far = |at: engine::Vec2| (at - player_pos).length();
                let nearest = (0..3)
                    .filter(|i| self.player.last_great != Some(*i))
                    .filter(|i| !(self.riding && *i == great_swing::CROWN))
                    .map(|i| (i, bell.hook(i)))
                    .filter(|(i, at)| {
                        //* The crown from as far as a great bell's chain, and from further
                        //* on the way up from the lip.
                        let climbing = self.player.last_great.is_some();
                        far(*at)
                            <= match (*i == great_swing::CROWN, climbing) {
                                (true, true) => great_swing::CLIMB,
                                (true, false) => config::GRAPPLE_CHAIN_RANGE,
                                _ => range,
                            }
                    })
                    .filter(|(_, at)| self.player.grapple_target.is_none_or(|t| far(*at) < far(t)))
                    .min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
                if let Some((i, at)) = nearest {
                    self.player.grapple_target = Some(at);
                    self.player.grapple_great = Some(i);
                    self.player.grapple_bell = None;
                    self.player.grapple_chain = None;
                }
            }
        }
        //* Nothing shines but her while the long note gathers.
        if self.player.state == player::PlayerState::Note {
            self.player.grapple_target = None;
            self.player.grapple_chain = None;
        }
        //? Flung metal nearer than anything else the hook could take.
        self.player.sling_target = None;
        if can_throw
            && !on_the_hook
            && self.player.abilities.sling
            && self.whirl.is_none()
            && self.player.state != player::PlayerState::Note
            && !self.player.grapple_is_enemy_target
        {
            let her = self.player.position();
            let other = self.player.grapple_target;
            let near = other.map_or(f32::INFINITY, |t| (t - her).length());
            self.player.sling_target = self
                .molten
                .nearest(her, config::SLING_RANGE)
                .filter(|at| (*at - her).length() < near);
            if self.player.sling_target.is_some() {
                self.player.grapple_target = None;
                self.player.grapple_chain = None;
                self.player.grapple_bell = None;
                self.player.grapple_great = None;
            }
        }
        if on_the_hook
            && let (Some(bell), Some(i)) = (self.great_swing.as_mut(), self.player.grapple_great)
        {
            let at = bell.hook(i);
            self.player.follow_hook(at);
        }
        //? A stunned worker moves too: thrown back a step, or swinging on its chain.
        if on_the_hook && self.player.grapple_is_enemy_target {
            let worker = self.player.grapple_worker.and_then(|i| self.enemies.get(i));
            match worker.filter(|e| e.is_staggered()) {
                Some(e) => self.player.follow_hook(e.hook_point()),
                None if self.player.state == player::PlayerState::Swing => {
                    self.player.grapple_target = None;
                }
                None => {}
            }
        }

        //? A bell moves with the hook in it; the hook stays in its lip.
        if on_the_hook
            && let Some(bell) = self
                .player
                .grapple_bell
                .and_then(|i| self.rigging.bells.get(i))
        {
            self.player.follow_hook(bell.hold());
        }

        //? Drop hammers: what is under one when it falls is crushed; who stands on one goes up
        //? with it.
        let (view_l, view_r) = (self.camera_x, self.camera_x + ctx.screen_width);
        let mut under_hammer = false;
        for h in &mut self.hammers {
            let struck = h.step(&self.clock.beat);
            let feet = self.player.position() + engine::Vec2::new(0.0, config::PLAYER_HEIGHT / 2.0);
            if let Some(dy) = h.carries(feet).filter(|_| !self.player.is_dead) {
                self.player.entity.position.y += dy;
            }
            under_hammer |= !self.player.is_dead && h.crushes(&self.player.entity.hurtbox());
            for enemy in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                if h.crushes(&enemy.entity.hurtbox()) {
                    enemy.crushed = true;
                    enemy.kill();
                    log::debug!("hammer crushes {:?}", enemy.enemy_type);
                    let burst = config::scale_ticks(18, fixed_time.tick_rate());
                    self.vfx_bursts.push(VfxBurst {
                        position: enemy.entity.position,
                        timer: burst,
                        max_timer: burst,
                    });
                }
            }
            let near = h.foot.x > view_l - 40.0
                && h.foot.x < view_r + 40.0
                && (h.foot.y - self.player.position().y).abs() < 260.0;
            if struck && near {
                self.noises.push((h.foot, 210.0));
                self.pending_game_audio.push(AudioEvent::Hammer);
                if self.menus.settings.shake {
                    ctx.trigger_shake(2.5, 0.16);
                }
            }
        }
        //? The ladles pour, whatever she does.
        for p in &mut self.pours {
            let begins = p.step(&self.clock.beat);
            if begins && p.lip.x > view_l - 80.0 && p.lip.x < view_r + 80.0 {
                self.pending_game_audio.push(AudioEvent::Splash);
            }
            for enemy in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                if enemy.wade.is_none() && p.burns(&enemy.entity.hurtbox()) {
                    enemy.kill();
                    self.molten.splash(enemy.entity.position);
                    log::debug!("metal takes {:?}", enemy.enemy_type);
                }
            }
        }
        self.fill_pits();
        if under_hammer {
            self.note_death("hammer");
            self.player.enter_death();
            self.death_respawn_timer = config::scale_ticks(60, fixed_time.tick_rate()) as u32;
            self.clock.hitstop(8);
            if self.menus.settings.shake {
                ctx.trigger_shake(7.0, 0.25);
            }
        }

        let came_from = self.player.position();
        let bell_top = self.swing_bell(ctx.delta_time);
        {
            //? Movement stays on merged AABB slices for now. The resolver is
            //? order-sensitive, so broadphase is only used on low-risk query paths.
            //* A hammer that is not falling is as solid as the floor.
            let heads: Vec<engine::AABB> = self.hammers.iter().filter_map(|h| h.solid()).collect();
            let with_heads;
            let solid_aabbs = if heads.is_empty() {
                self.level.solid_aabbs()
            } else {
                with_heads = [self.level.solid_aabbs(), &heads].concat();
                &with_heads
            };
            let with_bell;
            let one_way_aabbs = match bell_top {
                Some(top) => {
                    with_bell = [self.level.one_way_aabbs(), &[top]].concat();
                    &with_bell
                }
                None => self.level.one_way_aabbs(),
            };
            let wall_aabbs = self.level.wall_aabbs();
            self.player.fixed_update(
                ctx.delta_time,
                self.clock.play_tick(),
                fixed_time.tick_rate(),
                solid_aabbs,
                one_way_aabbs,
                wall_aabbs,
                &self.physics_config,
            );
        }
        self.ride_bell(came_from);

        //? Steam takes her up, unless metal stands over the vent.
        let feet = self.player.position() + engine::Vec2::new(0.0, config::PLAYER_HEIGHT / 2.0);
        if !self.player.is_dead
            && !self.player.on_steam()
            && !matches!(
                self.player.state,
                player::PlayerState::GrapplePull
                    | player::PlayerState::Swing
                    | player::PlayerState::Dash
                    | player::PlayerState::AirDash
            )
            && let Some(vent) = self.level.vents.iter().find(|v| pour::lifts(**v, feet))
            && !self
                .pours
                .iter()
                .filter_map(|p| p.body())
                .any(|m| m.min().y < vent.y - 4.0 && m.min().x < vent.x && m.max().x > vent.x)
        {
            log::debug!("PLAY steam at {feet}");
            self.player.lift();
            self.pending_game_audio.push(AudioEvent::Fling);
        }

        //? Workers' bodies block her, except while staggered (so the grapple can pass her
        //? through one) and while the grapple is carrying her. A dash goes through them.
        if !self.player.is_dead
            && !matches!(
                self.player.state,
                player::PlayerState::GrapplePull | player::PlayerState::GrappleSlingshot
            )
        {
            let prev_x = self.player.prev_position().x;
            let dashing = matches!(
                self.player.state,
                player::PlayerState::Dash
                    | player::PlayerState::AirDash
                    | player::PlayerState::Through
                    | player::PlayerState::Cut
            );
            let phasing = self.player.phase_timer > 0;
            let mut inside = false;
            for enemy in self.enemies.iter().filter(|e| {
                e.in_fight()
                    && e.is_alive()
                    && e.hang.is_none()
                    && e.wade.is_none()
                    && !matches!(e.state, enemy::EnemyState::Staggered { .. })
            }) {
                //? As wide as the drawn body, not the narrower box they walk the level with.
                let body = enemy.entity.position;
                let size = engine::Vec2::new(enemy.body_width(), enemy.entity.pushbox_size.y);
                if dashing {
                    continue;
                } else if phasing {
                    inside |= entity::slide_out_of_body(
                        &mut self.player.entity,
                        body,
                        size,
                        self.player.dash_direction,
                        config::PHASE_SLIDE,
                        self.level.solid_aabbs(),
                    );
                } else {
                    entity::push_out_of_body(&mut self.player.entity, prev_x, body, size);
                }
            }
            if !dashing {
                self.player.phase_timer = if inside {
                    self.player.phase_timer.saturating_sub(1)
                } else {
                    0
                };
            }
        }

        //? A strike near a staggered enemy carries her to it, so the opening a parry earns
        //? is never lost to walking back into reach.
        if !self.player.is_dead
            && self.player.state == player::PlayerState::AttackHorizontal
            && !self.player.entity.hit_landed
            && matches!(
                self.player.entity.combat.phase,
                combat::fsm::CombatPhase::Startup | combat::fsm::CombatPhase::Active
            )
        {
            let her = self.player.position();
            let walls = self.level.wall_aabbs();
            let target = self
                .enemies
                .iter()
                .filter(|e| e.is_open_to(her.x))
                .map(|e| (e.entity.position, e.hang.is_some()))
                .filter(|(p, hangs)| {
                    //* One hanging stunned over her is worth a leap.
                    let height = if *hangs { SNAP_LEAP } else { 20.0 };
                    (p.x - her.x).abs() < SNAP_RANGE && (p.y - her.y).abs() < height
                })
                .filter(|(p, _)| enemy::check_line_of_sight(her, *p, walls))
                .min_by(|a, b| (a.0.x - her.x).abs().total_cmp(&(b.0.x - her.x).abs()));
            if let Some((p, hangs)) = target {
                let dir = if p.x >= her.x { 1.0 } else { -1.0 };
                let goal = p.x - dir * SNAP_DISTANCE;
                log::debug!("snap {her} to {p}");
                let combat = &self.player.entity.combat;
                let left = if combat.phase == combat::fsm::CombatPhase::Active {
                    1
                } else {
                    let startup = self
                        .player
                        .move_db
                        .get(combat::moves::MoveId::AttackHorizontal)
                        .startup_frames;
                    startup.saturating_sub(combat.frame_timer).max(1)
                };
                self.player.entity.facing_right = dir > 0.0;
                //? Only ever forward: already in reach, she stays where she is.
                if (goal - her.x) * dir > 0.0 {
                    self.player.entity.position.x += (goal - her.x) / left as f32;
                    self.player.entity.velocity.x = 0.0;
                }
                if hangs {
                    self.player.entity.position.y += (p.y - her.y) / left as f32;
                    self.player.entity.velocity.y = 0.0;
                }
            }
        }

        let hurt = self.player.entity.hurtbox();
        let burnt = self.level.burns(&hurt) || self.pours.iter().any(|p| p.burns(&hurt));
        if !self.player.is_dead && burnt {
            //* On the casting floor there are rods down there, and nothing to splash.
            if self.level.floor == Some(4) {
                self.note_death("rods");
                self.pending_game_audio.push(AudioEvent::Hit);
            } else {
                self.note_death("molten metal");
                let feet = self.player.position() + engine::Vec2::new(0.0, 10.0);
                self.molten.splash(feet);
                self.pending_game_audio.push(AudioEvent::Splash);
            }
            self.player.enter_death();
            self.death_respawn_timer = config::scale_ticks(60, fixed_time.tick_rate()) as u32;
            if self.menus.settings.shake {
                ctx.trigger_shake(4.0, 0.2);
            }
        }

        //? Past the lip of the great bell there is only the pit.
        if !self.player.is_dead
            && let Some(bell) = &self.great_swing
            && self.player.position().y > bell.lost_below()
        {
            self.note_death("the pit");
            self.player.enter_death();
            self.death_respawn_timer = config::scale_ticks(50, fixed_time.tick_rate()) as u32;
        }

        //? An enter_death() here starts the normal death -> respawn timer pipeline.
        if !self.player.is_dead
            && self.level.hatch.is_none()
            && self.player.position().y > self.level.death_y_threshold
        {
            self.player.enter_death();
            self.death_respawn_timer = config::scale_ticks(60, fixed_time.tick_rate()) as u32;
        }

        //? Respawn player and reset all enemies + projectiles
        if self.player.is_dead {
            self.molten.cool();
            if !self.death_counted {
                self.death_counted = true;
                self.tally.deaths += 1;
                //* Not before a new descent's first shrine: it must not replace the saved one yet.
                if self.level.floor.is_some_and(|f| f > 0) || !self.rung.is_empty() {
                    self.record_run();
                }
            }
            if self.death_respawn_timer > 0 {
                self.death_respawn_timer -= 1;
            } else {
                self.player.respawn(self.respawn_point());
                self.face_onward();
                self.death_counted = false;
                let beaten = self
                    .enemies
                    .iter()
                    .any(|e| e.founder.is_some_and(|f| f.stage == founder::Stage::Rope));
                self.enemies = Self::build_enemies(&self.level, &self.met);
                //* Once he is beaten he stays beaten; only the rope is left to do.
                for e in self.enemies.iter_mut().filter(|_| beaten) {
                    if let Some(f) = &mut e.founder {
                        f.stage = founder::Stage::Rope;
                        f.awake = true;
                        e.cracks = founder::BLOWS;
                        e.state = enemy::EnemyState::Kneeling;
                    }
                }
                self.returning.clear();
                self.great_bells = Self::build_great_bells(&self.level);
                self.great_swing = Self::build_great_swing(&self.level);
                self.projectiles = ProjectilePool::new();
                self.molten = molten::Molten::default();
                self.surges.clear();
            }

            //? Collapse prev/cur gap so interpolation_alpha can't jitter the camera while dead.
            self.prev_camera_x = self.camera_x;
            self.prev_camera_y = self.camera_y;
            return;
        }

        //? Grapple arrival at enemy: execute or bounce
        if self.player.grapple_arrived_at_enemy {
            self.player.grapple_arrived_at_enemy = false;
            let player_pos = self.player.position();

            //? Find the staggered enemy at the arrival position
            let enemy_idx = self
                .enemies
                .iter()
                .position(|e| e.is_staggered() && (e.entity.position - player_pos).length() < 24.0);

            //? Check if attack was buffered during the grapple pull
            //? An attack pressed shortly before or during the pull counts (a quarter second).
            let attack_buffered = self
                .player
                .last_attack_press
                .is_some_and(|t| self.clock.play_tick().saturating_sub(t) <= EXECUTE_WINDOW_TICKS);

            log::debug!(
                "grapple arrived at tick {}: enemy {:?}, attack pressed at {:?}",
                self.clock.play_tick(),
                enemy_idx,
                self.player.last_attack_press
            );
            if let Some(idx) = enemy_idx {
                if attack_buffered && self.enemies[idx].can_be_struck() {
                    self.player.input_buffer.clear();
                    //? EXECUTE: attack anim → enemy dies → neon burst → Fall
                    let kill_pos = self.enemies[idx].entity.position;
                    self.enemies[idx].take_strike();
                    self.player.entity.combat = crate::combat::CombatState::default();
                    entity::despawn_hitbox(&mut self.player.entity);
                    self.player.grapple_target = None;
                    self.player.grapple_is_enemy_target = false;
                    self.player.entity.velocity = self.player.grapple_launch_dir * 80.0;
                    self.player.state = crate::player::PlayerState::Fall;
                    if self.enemies[idx].hang.is_some() {
                        let back = -self.player.grapple_launch_dir.x.signum();
                        self.player.kick_off(back);
                    }
                    self.player.enter_hitstop(config::scale_ticks(
                        config::HITSTOP_KILL_TICKS,
                        fixed_time.tick_rate(),
                    ));
                    self.clock.hitstop(8);
                    if self.menus.settings.shake {
                        ctx.trigger_shake(6.0, 0.2);
                    }
                    //? Larger neon burst for grapple execute
                    let burst_ticks = config::scale_ticks(18, fixed_time.tick_rate());
                    self.vfx_bursts.push(VfxBurst {
                        position: kill_pos,
                        timer: burst_ticks,
                        max_timer: burst_ticks,
                    });
                } else {
                    //? USE: the staggered enemy carries her on: slung past it, forward and up
                    //? (CAST.md: a Ringer pulls you level and slingshots you forward).
                    self.player.entity.combat = crate::combat::CombatState::default();
                    entity::despawn_hitbox(&mut self.player.entity);
                    self.player.grapple_target = None;
                    self.player.grapple_is_enemy_target = false;
                    self.player.last_anchor = Some(self.enemies[idx].entity.position);
                    self.player.last_worker = Some(idx);
                    let bounce_dir = if self.player.slingshot_dir().x >= 0.0 {
                        1.0
                    } else {
                        -1.0
                    };
                    //? A Bearer is too heavy to be swung past: she goes straight up off it.
                    let heavy = self.enemies[idx].enemy_type == enemy::EnemyType::Bearer;
                    if heavy {
                        self.player.launch(config::BEARER_LAUNCH);
                    } else {
                        self.player.entity.velocity = engine::Vec2::new(
                            bounce_dir * self.physics_config.grapple_bounce_velocity_x,
                            self.physics_config.grapple_bounce_velocity_y,
                        );
                    }
                    self.player.state = crate::player::PlayerState::Fall;
                }
            } else {
                //? Enemy recovered or died,then just fall
                self.player.entity.combat = crate::combat::CombatState::default();
                entity::despawn_hitbox(&mut self.player.entity);
                self.player.grapple_target = None;
                self.player.grapple_is_enemy_target = false;
                self.player.state = crate::player::PlayerState::Fall;
            }
        }

        self.show_flinch();
        self.seat_founder(ctx);

        //? Freeze stagger timer for the enemy the player is grappling toward
        {
            let (all_aabbs, wall_aabbs, wall_grid) = self.level.enemy_collision_parts();
            for (idx, enemy) in self.enemies.iter_mut().enumerate() {
                if !enemy.is_alive() {
                    //* An empty chain swings on.
                    if let Some(h) = &mut enemy.hang {
                        h.dangle(ctx.delta_time, &[]);
                    }
                    enemy.death_flash_timer = enemy.death_flash_timer.saturating_sub(1);
                    continue;
                }
                //? If player is grapple-pulling to this enemy, freeze its stagger
                let is_grapple_target = self.player.grapple_is_enemy_target
                    && matches!(
                        self.player.state,
                        player::PlayerState::GrapplePull | player::PlayerState::Swing
                    )
                    && self.player.grapple_worker == Some(idx);
                if is_grapple_target {
                    enemy.freeze_stagger();
                    if let Some(h) = &mut enemy.hang {
                        h.tug(self.player.tug);
                    }
                }

                enemy.beat = Some(self.clock.beat);
                if let Some(shoot) = enemy.fixed_update_broadphase_los(
                    ctx.delta_time,
                    self.player.position(),
                    all_aabbs,
                    wall_aabbs,
                    &mut *wall_grid,
                    self.physics_config.gravity,
                    self.physics_config.max_fall_speed,
                    if enemy.enemy_type == enemy::EnemyType::Warden {
                        &self.warden_move_db
                    } else {
                        &self.enemy_move_db
                    },
                    fixed_time.tick_rate(),
                ) {
                    self.projectiles.spawn(
                        shoot.origin,
                        shoot.target,
                        enemy.handle(idx),
                        shoot.speed,
                        shoot.color,
                    );
                    self.pending_game_audio.push(AudioEvent::Projectile);
                }
                if let Some(throw) = enemy.threw {
                    self.molten.throw(throw, enemy.handle(idx));
                    self.pending_game_audio.push(AudioEvent::Fling);
                }
                for (kind, at, side) in enemy.loosed.drain(..) {
                    let (lo, hi) = match (enemy.wade, enemy.spawn_platform) {
                        (Some(w), _) => (w.lo, w.hi),
                        (_, Some(p)) => (p.min().x, p.max().x),
                        _ => (f32::MIN, f32::MAX),
                    };
                    self.surges.push(surge::Surge::new(kind, at, side, lo, hi));
                    self.pending_game_audio.push(match kind {
                        surge::Kind::Fire => AudioEvent::Fling,
                        surge::Kind::Wave | surge::Kind::Shock => AudioEvent::Hammer,
                    });
                }
                if enemy.struck_this_tick {
                    log::debug!(
                        "PLAY {} blow {:?}#{idx} left={} gap={:.0}",
                        self.clock.beat.tick(),
                        enemy.enemy_type,
                        enemy.phrase_left,
                        (self.player.position() - enemy.entity.position).length()
                    );
                    self.pending_game_audio.push(AudioEvent::Strike);
                }
                //? A Warden's bell rings a beat before each phrase.
                if enemy.rang_this_tick {
                    self.pending_game_audio.push(AudioEvent::ParryNote(0));
                }
            }
        }

        self.burst_moulds(ctx, fixed_time.tick_rate());

        let tolled = self
            .enemies
            .iter()
            .find_map(|e| e.founder.filter(|f| f.tolled));
        if let (Some(f), Some(bell)) = (tolled, self.great_swing.as_mut()) {
            bell.toll(f.along);
            self.pending_game_audio.push(AudioEvent::Toll);
            if self.menus.settings.shake {
                ctx.trigger_shake(5.0, 0.25);
            }
        }

        //? The Listener needs no light. Twice cracked, they fight in none.
        let dark = self
            .enemies
            .iter()
            .any(|e| e.duel.is_some() && e.cracks == 2 && e.in_fight());
        let to = if dark && !self.player.is_dead {
            1.0
        } else {
            0.0
        };
        self.hush += (to - self.hush) * 0.05;
        self.spark *= 0.90;
        //? The room goes dark round her as the long note gathers.
        if let Some(t) = self.player.note_held().filter(|t| *t <= 1.0) {
            self.hush = self.hush.max(0.88 * t);
            self.spark = self.spark.max(0.30 + 0.25 * t);
        }

        self.strike_down(ctx);

        //? Great bells: her strike cuts a chain; both cut, the bell falls and crushes what
        //? is under it.
        let strike = self
            .player
            .entity
            .hitbox_volume
            .as_ref()
            .filter(|v| {
                v.active
                    && self.player.entity.combat.phase == crate::combat::fsm::CombatPhase::Active
            })
            .map(|v| v.world_aabb(self.player.entity.position, self.player.facing_right()));
        let mut bell_events = Vec::new();
        //? On the way to a chain, and holding one, she follows it as the bell swings; a
        //? strike cuts the one she holds.
        if let Some((b, i)) = self.player.grapple_chain
            && matches!(
                self.player.state,
                player::PlayerState::GrapplePull | player::PlayerState::ChainHang
            )
        {
            if let Some(hold) = self.great_bells.get(b).and_then(|bell| bell.hold(i)) {
                self.player.grapple_target = Some(hold);
                if self.player.state == player::PlayerState::GrapplePull {
                    self.player.grapple_launch_dir =
                        (hold - self.player.position()).normalize_or_zero();
                } else {
                    self.player.set_position(hold);
                    let now = self.clock.play_tick();
                    if self
                        .player
                        .last_attack_press
                        .is_some_and(|t| now.saturating_sub(t) <= EXECUTE_WINDOW_TICKS)
                    {
                        bell_events.extend(self.great_bells[b].cut_held(i));
                        self.player.strike_from_chain();
                    }
                }
            } else {
                self.player.leave_chain();
            }
        }
        //? Beaten, the founder is holding on to the rope, and it is the rope she strikes. On the
        //? side of the bell a blow only rings, and it gives a hair.
        let beaten = self
            .enemies
            .iter()
            .any(|e| e.founder.is_some_and(|f| f.stage == founder::Stage::Rope));
        if strike.is_none() {
            self.bell_struck = false;
        } else if beaten
            && !self.bell_struck
            && let (Some(hit), Some(bell)) = (&strike, self.great_swing.as_mut())
            && bell.cut(hit)
        {
            self.bell_struck = true;
            log::debug!("PLAY rope cut {}", bell.cuts);
            self.clock.hitstop(if bell.parted() { 16 } else { 7 });
            self.pending_game_audio.push(AudioEvent::Hit);
            self.pending_game_audio
                .push(AudioEvent::ParryNote(great_swing::STRANDS - bell.cuts));
            if self.menus.settings.shake {
                ctx.trigger_shake(4.0, 0.2);
            }
            if bell.parted() {
                self.ending = Some(Ending::default());
                self.pending_game_audio.push(AudioEvent::Crack);
                self.surges.clear();
            }
        } else if let (Some(hit), Some(bell)) = (&strike, self.great_swing.as_mut())
            && !self.riding
            && !self.bell_struck
            && self.player.state != player::PlayerState::AttackDown
            && bell.struck(hit, self.player.position())
        {
            self.bell_struck = true;
            self.clock.hitstop(3);
            self.pending_game_audio.push(AudioEvent::ParryNote(0));
            log::debug!("PLAY struck the bell, speed {:.2}", bell.speed);
        }
        for bell in &mut self.great_bells {
            if let Some(hit) = strike
                && let Some(e) = bell.strike(&hit)
            {
                bell_events.push(e);
            }
            let floor = self
                .level
                .materials
                .as_ref()
                .map(|m| {
                    let c = bell.centre();
                    art::world::floor_below(m, engine::Vec2::new(c.x, c.y - self.level.top))
                        + self.level.top
                })
                .unwrap_or(f32::MAX);
            if let Some(e) = bell.fixed_update(ctx.delta_time, config::GRAVITY, floor) {
                bell_events.push(e);
            }
        }
        //? The tower's chains move in the draught.
        let breeze = self.breeze();
        if let Some(h) = &mut self.hangings {
            h.step(ctx.delta_time, config::GRAVITY, breeze);
        }
        //? What she hooks swings on its chain: in the draught, as she goes by, and under her
        //? weight.
        let her = self.player.position();
        let held = self.player.grapple_bell.filter(|_| {
            matches!(
                self.player.state,
                player::PlayerState::GrapplePull | player::PlayerState::Swing
            )
        });
        let hands = her - engine::Vec2::new(0.0, 8.0);
        self.rigging.step(
            &self.level,
            ctx.delta_time,
            breeze,
            held.map(|i| (i, self.player.tug, hands)),
            Some((her, self.player.entity.velocity)),
        );

        for e in bell_events {
            match e {
                hanging_bell::BellEvent::Cut { at } => {
                    log::debug!("bell chain cut at {at:?}");
                    self.pending_game_audio.push(AudioEvent::Strike);
                    self.pending_game_audio.push(AudioEvent::ParryNote(4));
                    self.clock.hitstop(4);
                    if self.menus.settings.shake {
                        ctx.trigger_shake(3.0, 0.15);
                    }
                }
                hanging_bell::BellEvent::Landed { x, y } => {
                    log::debug!("bell landed at {x}, {y}");
                    self.pending_game_audio.push(AudioEvent::ParryNote(0));
                    self.pending_game_audio.push(AudioEvent::Strike);
                    if self.menus.settings.shake {
                        ctx.trigger_shake(10.0, 0.45);
                    }
                    self.clock.hitstop(10);
                    for enemy in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                        let under = (enemy.entity.position.x - x).abs()
                            < hanging_bell::CRUSH_HALF_W + 6.0
                            && (enemy.entity.position.y - y).abs() < 48.0;
                        if under {
                            enemy.crushed = true;
                            enemy.kill();
                            let burst_ticks = config::scale_ticks(18, fixed_time.tick_rate());
                            self.vfx_bursts.push(VfxBurst {
                                position: enemy.entity.position,
                                timer: burst_ticks,
                                max_timer: burst_ticks,
                            });
                        }
                    }
                }
            }
        }

        //? Hit detection: player → enemies
        for enemy in &mut self.enemies {
            if !enemy.is_alive() || enemy.is_kneeling() {
                continue;
            }
            if let Some(event) =
                entity::check_hit(&self.player.entity, &enemy.entity, &self.player.move_db)
            {
                self.player.entity.hit_landed = true;
                log::debug!(
                    "hit {:?} (can be struck: {})",
                    enemy.enemy_type,
                    enemy.can_be_struck_from(self.player.entity.position.x)
                );
                //? A Warden's armour turns the blade unless it is staggered; so does a
                //? Bearer's bell, from the front.
                if !enemy.can_be_struck_from(self.player.entity.position.x) {
                    enemy.rung_for = 0;
                    //? Nothing where the burnt one stood.
                    if enemy.enemy_type == enemy::EnemyType::Moulder && !enemy.mould {
                        if enemy.emerging == 0 {
                            enemy.slip();
                            self.pending_game_audio.push(AudioEvent::Fling);
                        }
                        break;
                    }
                    //? The Listener's rod meets hers, and theirs is on its way.
                    if enemy.duel.is_some() {
                        let answered = enemy.catch();
                        let away = if self.player.facing_right() {
                            -1.0
                        } else {
                            1.0
                        };
                        entity::apply_knockback(
                            &mut self.player.entity,
                            engine::Vec2::new(70.0, 0.0),
                            away,
                        );
                        log::debug!(
                            "PLAY {} caught: answer {answered}, chain {}",
                            self.clock.beat.tick(),
                            enemy.duel.map_or(0, |d| d.chain)
                        );
                        self.spark = 1.0;
                        self.clock.hitstop(3);
                        self.pending_game_audio
                            .push(AudioEvent::ParryNote(enemy.strike_note.min(7)));
                        self.pending_game_audio.push(AudioEvent::Turned);
                        break;
                    }
                    let away = if self.player.facing_right() {
                        -1.0
                    } else {
                        1.0
                    };
                    entity::apply_knockback(
                        &mut self.player.entity,
                        engine::Vec2::new(120.0, -40.0),
                        away,
                    );
                    let dull = matches!(
                        enemy.enemy_type,
                        enemy::EnemyType::Bearer
                            | enemy::EnemyType::Stoker
                            | enemy::EnemyType::Moulder
                    );
                    let sound = if dull {
                        AudioEvent::Turned
                    } else {
                        AudioEvent::Strike
                    };
                    self.pending_game_audio.push(sound);
                    break;
                }
                //? A Warden that lives through it: its bell cracks, loud.
                if !enemy.take_strike() || enemy.is_kneeling() {
                    self.pending_game_audio.push(AudioEvent::ParryNote(0));
                    self.pending_game_audio.push(AudioEvent::Strike);
                }
                let recoil_dir = if self.player.facing_right() {
                    1.0
                } else {
                    -1.0
                };
                let on_rope = self.player.state == player::PlayerState::Swing;
                if on_rope {
                    //* She swings on.
                } else if enemy.hang.is_some() {
                    self.player.kick_off(-recoil_dir);
                } else {
                    entity::apply_knockback(&mut self.player.entity, event.recoil, recoil_dir);
                }
                self.clock.hitstop(event.freeze_frames);
                if self.menus.settings.shake {
                    ctx.trigger_shake(event.shake_intensity, 0.15);
                }
                self.player.enter_hitstop(config::scale_ticks(
                    config::HITSTOP_KILL_TICKS,
                    fixed_time.tick_rate(),
                ));
                self.pending_game_audio.push(AudioEvent::Hit);
                break;
            }
        }

        //? Melee parry: an active parry that meets an enemy's active swing staggers that enemy,
        //? and the swing is spent so it cannot also kill the player this tick.
        if self.player.entity.combat.current_move == Some(combat::moves::MoveId::Parry)
            && self.player.entity.combat.phase == combat::fsm::CombatPhase::Active
        {
            let parry_box = projectile::parry_aabb(&self.player.entity);
            let mut note = None;
            for enemy in &mut self.enemies {
                if enemy.is_alive() && entity::swing_meets_parry(&enemy.entity, &parry_box) {
                    enemy.entity.hit_landed = true;
                    let result = enemy.on_parried();
                    self.tally.parries += 1;
                    //? She turns to meet a blow from behind, ready to answer it.
                    self.player.entity.facing_right =
                        enemy.entity.position.x >= self.player.entity.position.x;
                    log::debug!(
                        "PLAY {} parried {:?}: {:?}, cracks {}",
                        self.clock.beat.tick(),
                        enemy.enemy_type,
                        result,
                        enemy.cracks
                    );
                    note = Some(enemy.strike_note);
                    self.spark = 1.0;
                    //? A Warden laid open: the deepest note under the parry's.
                    if result == enemy::Parried::Opened {
                        self.pending_game_audio.push(AudioEvent::ParryNote(0));
                        self.pending_game_audio.push(AudioEvent::Strike);
                    }
                }
            }
            //? The answer: a parried strike rings its note on the beat.
            if let Some(note) = note {
                self.clock.hitstop(5);
                if self.menus.settings.shake {
                    ctx.trigger_shake(3.0, 0.1);
                }
                self.pending_game_audio.push(AudioEvent::ParryNote(note));
                self.score.parried(&self.clock.beat, note);
            }
        }

        //? Hit detection: enemies → player (1-hit kill, respects i-frames)
        let untouchable = self.player.entity.combat.invincible || self.player.phase_timer > 0;
        let mut killer = None;
        //? Through: a blow that lands while she dashes past it gives the dash back.
        if self.player.abilities.through
            && self.player.dash_charge.ready == 0
            && matches!(
                self.player.state,
                player::PlayerState::Dash | player::PlayerState::AirDash
            )
        {
            let hurt = self.player.entity.hurtbox();
            //* One that comes down close by counts: mostly she is past him before it lands.
            let her = self.player.position();
            let blow = self.enemies.iter().position(|e| {
                let d = (e.entity.position - her).abs();
                let falls = e.entity.combat.phase == combat::fsm::CombatPhase::Active
                    && e.entity.hitbox_volume.as_ref().is_some_and(|v| v.active);
                e.is_alive()
                    && (falls && d.x < 72.0 && d.y < 48.0
                        || entity::check_hit(&e.entity, &self.player.entity, &self.enemy_move_db)
                            .is_some())
            });
            let by = blow.map(|i| (i, self.enemies[i].entity.position.x));
            if by.is_some()
                || self.molten.touches(&hurt)
                || self.surges.iter().any(|s| s.hits(&hurt))
            {
                if let Some(i) = blow {
                    self.enemies[i].entity.hit_landed = true;
                }
                self.player.go_through(by);
                log::debug!("PLAY {} through", self.clock.beat.tick());
                //* Time catches, and there is nothing in the room but the two of them.
                self.hush = 0.75;
                self.spark = 1.0;
                self.clock.hitstop(9);
                self.pending_game_audio.push(AudioEvent::ParryNote(6));
                self.pending_game_audio.push(AudioEvent::Turned);
            }
        }
        self.cut_through(ctx);
        self.swing_metal(ctx);
        self.ring_note(ctx);
        if !untouchable {
            for enemy in &mut self.enemies {
                if !enemy.is_alive() {
                    continue;
                }
                if let Some(event) =
                    entity::check_hit(&enemy.entity, &self.player.entity, &self.enemy_move_db)
                {
                    enemy.entity.hit_landed = true;
                    killer = Some(enemy.enemy_type);
                    self.player.enter_death();
                    self.death_respawn_timer =
                        config::scale_ticks(60, fixed_time.tick_rate()) as u32;
                    let dir = if enemy.entity.facing_right { 1.0 } else { -1.0 };
                    entity::apply_knockback(&mut self.player.entity, event.knockback, dir);
                    entity::apply_knockback(&mut enemy.entity, event.recoil, dir);
                    self.clock.hitstop(event.freeze_frames);
                    if self.menus.settings.shake {
                        ctx.trigger_shake(event.shake_intensity, 0.15);
                    }
                    break;
                }
            }
        }

        if let Some(kind) = killer {
            self.note_death(&format!("{kind:?}"));
        }

        //? Molten drops: answered, they go back to the Caster that flung them.
        let channels: Vec<engine::AABB> = self.pours.iter().filter_map(|p| p.body()).collect();
        let stops;
        let stops = if channels.is_empty() {
            self.level.solid_aabbs()
        } else {
            stops = [self.level.solid_aabbs(), &channels].concat();
            &stops
        };
        if !self.molten.update(stops).is_empty() {
            self.pending_game_audio.push(AudioEvent::Splash);
        }
        if self.player.entity.combat.current_move == Some(combat::moves::MoveId::Parry)
            && self.player.entity.combat.phase == combat::fsm::CombatPhase::Active
            && let Some((note, from)) = self
                .molten
                .parried(&projectile::parry_aabb(&self.player.entity))
        {
            self.player.entity.facing_right = from.x >= 0.0;
            self.tally.parries += 1;
            log::debug!("PLAY {} parried drop", self.clock.beat.tick());
            self.clock.hitstop(5);
            if self.menus.settings.shake {
                ctx.trigger_shake(3.0, 0.1);
            }
            self.pending_game_audio.push(AudioEvent::ParryNote(note));
            self.score.parried(&self.clock.beat, note);
        }
        let home = self.molten.home(|h| {
            h.resolve(&self.enemies)
                .filter(|e| e.is_alive())
                .map(|e| e.entity.position)
        });
        for source in home {
            if let Some(enemy) = source.resolve_mut(&mut self.enemies) {
                let result = enemy.on_returned();
                log::debug!(
                    "PLAY {} drop back at {:?}: {:?}",
                    self.clock.beat.tick(),
                    enemy.enemy_type,
                    result
                );
                self.pending_game_audio.push(AudioEvent::Strike);
                self.pending_game_audio
                    .push(AudioEvent::ParryNote(enemy.strike_note.saturating_sub(3)));
            }
        }
        //? Fire along the floor and waves in the metal: over them, or dead.
        {
            let solids = self.level.solid_aabbs();
            self.surges.retain_mut(|s| s.step(solids));
            let warden = self.enemies.iter().find_map(|e| e.wade.as_ref());
            for s in &mut self.surges {
                if let (surge::Kind::Wave, Some(w)) = (s.kind, warden) {
                    s.base = w.surface;
                }
            }
            let hurt = self.player.entity.hurtbox();
            let by = self.surges.iter().find(|s| s.hits(&hurt)).map(|s| s.kind);
            if let (Some(kind), false, false) = (by, untouchable, self.player.is_dead) {
                self.note_death(match kind {
                    surge::Kind::Fire => "fire",
                    surge::Kind::Wave => "wave",
                    surge::Kind::Shock => "slam",
                });
                self.player.enter_death();
                self.death_respawn_timer = config::scale_ticks(60, fixed_time.tick_rate()) as u32;
                self.clock.hitstop(5);
                if self.menus.settings.shake {
                    ctx.trigger_shake(5.0, 0.15);
                }
            }
        }
        if let Some(o) = &mut self.offering {
            match o.step(self.player.position(), ctx.delta_time) {
                Some(offering::Event::Touches) => {
                    self.molten.splash(o.at);
                    self.pending_game_audio.push(AudioEvent::Splash);
                    self.pending_game_audio.push(AudioEvent::ParryNote(6));
                }
                Some(offering::Event::Gone) => {
                    self.pending_game_audio.push(AudioEvent::ParryNote(0));
                }
                None => {}
            }
        }
        if !untouchable && !self.player.is_dead && self.molten.hits(&self.player.entity.hurtbox()) {
            self.note_death("drop");
            self.player.enter_death();
            self.death_respawn_timer = config::scale_ticks(60, fixed_time.tick_rate()) as u32;
            self.clock.hitstop(5);
            if self.menus.settings.shake {
                ctx.trigger_shake(5.0, 0.15);
            }
        }

        self.projectiles.update_all(ctx.delta_time);
        let bounce_count = {
            let (solid_aabbs, solid_grid) = self.level.solid_broadphase_parts();
            self.projectiles
                .collide_walls_broadphase(solid_aabbs, solid_grid, ctx.delta_time)
        };
        for _ in 0..bounce_count {
            self.pending_game_audio.push(AudioEvent::ProjectileBounce);
        }
        if let Some(source_handle) = self.projectiles.check_parry_deflect(&self.player.entity) {
            if let Some(enemy) = source_handle.resolve_mut(&mut self.enemies) {
                enemy.enter_stagger();
            }
            self.clock.hitstop(5);
            if self.menus.settings.shake {
                ctx.trigger_shake(3.0, 0.1);
            }
            self.pending_game_audio.push(AudioEvent::Parry);
            self.pending_game_audio.push(AudioEvent::Stagger);
        }

        if self.projectiles.check_player_hit(&self.player.entity) && !untouchable {
            self.player.enter_death();
            self.death_respawn_timer = config::scale_ticks(60, fixed_time.tick_rate()) as u32;
        }

        //? Tick down VFX burst timers and remove expired ones
        for burst in &mut self.vfx_bursts {
            burst.timer = burst.timer.saturating_sub(1);
        }
        self.vfx_bursts.retain(|b| b.timer > 0);

        //? Single drain point: collect all player-produced audio events at end of tick.
        for ev in self.player.pending_audio.drain(..) {
            self.pending_game_audio.push(ev);
        }

        let mut progress = false;
        //? Shrines: walking past one rings it; it is where she comes back from now on.
        for (i, (bell, floor)) in self
            .level
            .bells
            .iter()
            .zip(&self.level.bell_floors)
            .enumerate()
        {
            let pos = self.player.position();
            if !self.rung.contains(&i)
                && (bell.x - pos.x).abs() < 16.0
                && pos.y < *floor
                && *floor - pos.y < 48.0
            {
                self.rung.push(i);
                self.checkpoint = Some(i);
                progress = true;
                let fallen = self.enemies.iter().enumerate();
                self.returning = fallen
                    .filter(|(_, e)| !e.is_alive() && e.enemy_type != enemy::EnemyType::Warden)
                    .map(|(i, _)| i)
                    .collect();
                self.pending_game_audio.push(AudioEvent::ParryNote(5));
                self.pending_game_audio.push(AudioEvent::MenuNote(2));
            }
        }

        //? Any shrine gives the long note back, but not in the middle of a fight.
        if self.player.note_charge.ready == 0
            && self.at_a_shrine()
            && !self.enemies.iter().any(|e| e.in_fight())
        {
            self.player.note_charge.refill();
            self.pending_game_audio.push(AudioEvent::ParryNote(5));
        }

        //? A move lying in the level: walk into it.
        let feet = self.player.position();
        let mut found = None;
        for (i, (at, mv)) in self.level.unlocks.iter().enumerate() {
            if !self.collected.contains(&i) && (*at - feet).length() < 14.0 {
                self.collected.push(i);
                progress = true;
                found = Some(*mv);
            }
        }

        //? How each worker was left. Saved at once, except before the first shrine of a new
        //? descent, which must not replace the saved one yet.
        if let Some(floor) = self.level.floor
            && self.met.look(floor, &self.enemies)
        {
            progress |= floor > 0 || !self.rung.is_empty();
        }
        self.bring_back(ctx);
        let read = self.read_on();
        if read && !progress {
            self.save();
        }

        if progress {
            self.record_run();
        }
        //? A move's own point. A bot has nobody to choose for it.
        if let Some(mv) = found {
            if cfg!(feature = "bot") && std::env::var_os("JOURNEY_BOT").is_some() {
                self.tune(mv);
            } else {
                self.fresh = true;
                self.point_popup = Some(0.0);
                self.floor_title_t = None;
                self.unlock_stamp = None;
            }
        }
        //? Found or won, a point shows beside her moves.
        let points = self.tree(false).purse.points;
        if self.points.replace(points).is_some_and(|p| p < points) {
            self.point_came = Some(0.0);
            self.pending_game_audio.push(AudioEvent::MenuNote(4));
            self.pending_game_audio.push(AudioEvent::MenuNote(7));
        }

        //? The way down opens once the floor's Warden is beaten.
        let warden_standing = self
            .enemies
            .iter()
            .any(|e| e.enemy_type == enemy::EnemyType::Warden && e.is_alive() && !e.is_kneeling());
        self.descend(warden_standing, ctx);
        //? The last floor built has no shaft yet: reaching its exit ends the descent. The
        //? workshop's levels are no floors, so their exits end nothing.
        if self.workshop.is_none()
            && self.level.materials.is_some()
            && self.level.hatch.is_none()
            && !self.player.is_dead
            && !warden_standing
            && (self.player.position() - self.level.exit_spawn).length() < 16.0
        {
            self.finish(ctx);
            return;
        }

        //? Deterministic camera follow (runs at fixed tick rate)
        self.prev_camera_x = self.camera_x;
        self.prev_camera_y = self.camera_y;

        let player_pos = self.player.position();
        let camera = self.scene.camera;
        let blend = (camera.catchup_speed / fixed_time.tick_rate() as f32).clamp(0.01, 1.0);
        let lookahead_dir = if self.player.entity.velocity.x.abs() > 2.0 {
            self.player.entity.velocity.x.signum()
        } else if self.player.facing_right() {
            1.0
        } else {
            -1.0
        };
        //? On a swing the view holds on the middle of the arc instead of chasing her to and fro.
        let swing = self
            .player
            .grapple_target
            .filter(|_| self.player.state == player::PlayerState::Swing);
        //* On the great bell the view holds on the whole top of it, as far as she is up there.
        let crown = self
            .great_swing
            .as_ref()
            .map(|b| b.at(engine::Vec2::ZERO))
            .filter(|c| {
                let d = player_pos - *c;
                let up = self
                    .enemies
                    .iter()
                    .any(|e| e.founder.is_some_and(|f| f.on_bell()));
                up && d.x.abs() < 320.0 && d.y < 80.0
            });
        let tracked_x = match swing {
            _ if crown.is_some() => crown.map_or(0.0, |c| c.x + (player_pos.x - c.x) * 0.35),
            Some(anchor) => anchor.x + (player_pos.x - anchor.x) * 0.5,
            None => player_pos.x + lookahead_dir * camera.lookahead_x,
        };
        let mut target_camera_x = self.camera_x;
        let center_x = self.camera_x + ctx.screen_width * 0.5;
        let half_dead_x = camera.dead_zone_x * 0.5;
        if camera.dead_zone_x <= 0.0 {
            target_camera_x = tracked_x - ctx.screen_width * 0.5;
        } else if tracked_x < center_x - half_dead_x {
            target_camera_x = tracked_x - ctx.screen_width * 0.5 + half_dead_x;
        } else if tracked_x > center_x + half_dead_x {
            target_camera_x = tracked_x - ctx.screen_width * 0.5 - half_dead_x;
        }
        self.camera_x += (target_camera_x - self.camera_x) * blend;

        let tracked_y = match swing {
            _ if crown.is_some() => crown.map_or(0.0, |c| c.y - 24.0),
            Some(anchor) => anchor.y + self.player.rope,
            None => player_pos.y + camera.vertical_bias,
        };
        let center_y = self.camera_y + ctx.screen_height * 0.5;
        let half_dead_y = camera.dead_zone_y * 0.5;
        let mut target_camera_y = self.camera_y;
        if camera.dead_zone_y <= 0.0 {
            target_camera_y = tracked_y - ctx.screen_height * 0.5;
        } else if tracked_y < center_y - half_dead_y {
            target_camera_y = tracked_y - ctx.screen_height * 0.5 + half_dead_y;
        } else if tracked_y > center_y + half_dead_y {
            target_camera_y = tracked_y - ctx.screen_height * 0.5 - half_dead_y;
        }
        self.camera_y += (target_camera_y - self.camera_y) * blend;

        if (target_camera_x - self.camera_x).abs() < 0.5 {
            self.camera_x = target_camera_x;
        }
        if (target_camera_y - self.camera_y).abs() < 0.5 {
            self.camera_y = target_camera_y;
        }

        self.camera_x = self.level.clamp_camera_x(self.camera_x, ctx.screen_width);
        //? In a shaft the view follows her past the floor's last row, and in from above.
        let below = self
            .level
            .hatch
            .is_some_and(|h| player_pos.y > h.aabb.max().y);
        let above = self.level.mouth.is_some() && self.camera_y < self.level.top;
        if !below && !above {
            self.camera_y = self.level.clamp_camera_y(self.camera_y, ctx.screen_height);
        }
    }

    fn update(&mut self, ctx: &mut Context<JourneyAction>) {
        #[cfg(target_arch = "wasm32")]
        self.between_frames(ctx);
        if ctx.input.is_key_just_pressed(engine::Key::F1) {
            self.dev_ui = !self.dev_ui;
            self.menus.set_dev(self.dev_ui);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !self.bench_asked {
            self.bench_asked = true;
            let asked = |name| std::env::var_os(name).is_some();
            let place = if asked("JOURNEY_BENCH") {
                Some(workshop::Place::Benchmark)
            } else {
                asked("JOURNEY_TUNING").then_some(workshop::Place::Playground)
            };
            if let Some(place) = place {
                self.state = GameState::Workshop;
                self.get_ready(place);
            }
        }
        self.when_ready(ctx);
        if self.state == GameState::InGame
            && let Some(bench) = &mut self.bench
        {
            bench.record(ctx.delta_time, ctx.perf());
        }
        ctx.show_perf_hud = false;
        //? Which device was used last: prompts show its buttons.
        if ctx.input.any_gamepad() {
            self.using_gamepad = true;
        } else if ctx.input.any_keyboard_or_mouse() {
            self.using_gamepad = false;
        }
        self.menus.gamepad = self.using_gamepad;
        if self.state == GameState::InGame {
            self.art_time += ctx.delta_time;
            self.out_of_dark = (self.out_of_dark - ctx.delta_time / TITLE_FADE_SECONDS).max(0.0);
            self.hatch_t = (self.hatch_t + ctx.delta_time).min(art::shaft::HATCH_SECONDS);
            let rows = (self.level.bottom() - self.level.top).max(1.0);
            let depth = ((self.camera_y - self.level.top) / rows).clamp(0.0, 1.0);
            self.ember_depth += (depth - self.ember_depth) * (ctx.delta_time * 0.8).min(1.0);
            #[cfg(not(target_arch = "wasm32"))]
            self.paint_next(ctx);
            if let Some(t) = &mut self.floor_title_t {
                *t += ctx.delta_time;
                if *t > FLOOR_TITLE_SECONDS {
                    self.floor_title_t = None;
                }
            }
            if let Some(t) = &mut self.point_popup {
                *t += ctx.delta_time;
            }
            if let Some(t) = &mut self.point_came {
                *t += ctx.delta_time;
                if *t > screens::POINT_SECONDS {
                    self.point_came = None;
                }
            }
            if let Some((_, t)) = &mut self.unlock_stamp {
                *t += ctx.delta_time;
                if *t > FLOOR_TITLE_SECONDS {
                    self.unlock_stamp = None;
                }
            }
        }
        //? Leaving play for any screen (pause, the end) freezes her mid-step: her running
        //? falls silent, and picks up again if she is still running on the way back.
        let playing = self.state == GameState::InGame;
        if playing != self.was_playing {
            self.was_playing = playing;
            if !playing {
                self.pending_game_audio.push(AudioEvent::RunStop);
            } else if self.player.state == player::PlayerState::Run {
                self.pending_game_audio.push(AudioEvent::Run);
            }
        }
        self.update_music_state(ctx); //* Manage music/ambience transitions based on game state
        self.play_score(ctx);
        self.dispatch_pending_audio(ctx); //* Dispatch any pending SFX events from this frame

        //? The scrape lasts as long as the slide. Running has taken the loop over if she
        //? landed on the move, and keeps it.
        let sliding = playing && self.player.state == player::PlayerState::WallSlide;
        if sliding != self.was_sliding {
            self.was_sliding = sliding;
            if sliding || self.player.state != player::PlayerState::Run {
                self.audio_assets.wall_slide(sliding, &mut ctx.audio);
            }
        }

        self.menus.tune = self.overture.seconds(ctx.interpolation_alpha);
        if self.state == GameState::Splash {
            ctx.camera_zoom = 1.0;
            ctx.camera_offset_x = self.camera_x.round();
            ctx.camera_offset_y = self.camera_y.round();
            let down = ctx.input.any_keyboard_or_mouse()
                || ctx.input.any_gamepad()
                || ctx.input.is_key_pressed(engine::Key::Enter);
            let skip = down && !self.splash_held;
            self.splash_held = down;
            if skip {
                self.overture = overture::Overture::struck();
            }
            if skip || self.menus.tune >= 0.0 {
                #[cfg(target_arch = "wasm32")]
                self.paint_here_now(ctx);
                self.state = GameState::Title { leave: None };
                self.menus.ignore_held_stick();
            }
            return;
        }

        //? Title, pause and settings: the plates take the input; the world waits behind them.
        if let Some(screen) = self.current_screen() {
            ctx.camera_zoom = 1.0;
            ctx.camera_offset_x = self.camera_x.round();
            ctx.camera_offset_y = self.camera_y.round();
            //? Menus keep their own clock: behind a pause the world and everyone in it hold still.
            self.menu_time += ctx.delta_time;
            if let (GameState::End, Some(tower)) = (&self.state, &mut self.tower)
                && let Some(note) = tower.update(ctx.delta_time)
            {
                self.pending_game_audio.push(AudioEvent::MenuNote(note));
            }
            if let GameState::Title { leave: Some(t) } = &mut self.state {
                *t += ctx.delta_time;
                if *t >= TITLE_FADE_SECONDS {
                    self.state = GameState::InGame;
                    self.floor_title_t = Some(0.0);
                }
                return;
            }
            let size = engine::Vec2::new(ctx.screen_width, ctx.screen_height);
            if let Some(choice) = self
                .menus
                .input(screen, ctx, size, &mut self.pending_game_audio)
            {
                self.apply_choice(choice, screen, ctx);
            }
            return;
        }

        //? Global Input Handling (Escape, Gamepad Start)
        if self.state == GameState::InGame {
            self.note_presses(ctx);
            self.note_frame(ctx.delta_time);
        }
        //? Not while a boss comes on or the great bell falls: those are for watching.
        //? A tap opens the page she left; held down, the skills.
        let watching = self.entrance.is_some() || self.ending.is_some();
        if self.state != GameState::InGame || watching {
            self.pages_held = None;
        } else if ctx.input.is_action_just_pressed(JourneyAction::Pages) {
            self.pages_held = Some(0.0);
        } else if let Some(t) = self.pages_held {
            let t = t + ctx.delta_time;
            let down = ctx.input.is_action_pressed(JourneyAction::Pages);
            self.pages_held = Some(t);
            if !down || t >= HOLD_SECONDS {
                let page = (t >= HOLD_SECONDS).then_some(pages::Page::Tree);
                self.pending_game_audio.push(AudioEvent::MenuNote(7));
                self.open_pages(pages::Opened::Play, page);
                return;
            }
        }
        let pause_pressed = ctx.input.is_key_just_pressed(engine::Key::Escape)
            || ctx
                .input
                .is_button_just_pressed(engine::GamepadButton::Start);

        if pause_pressed {
            match self.state {
                GameState::InGame => {
                    self.menu_index = 0;
                    self.menus.index = 0;
                    self.menus.ignore_held_stick();
                    self.menus.let_down = self.menu_time;
                    self.state = GameState::Paused;
                    return;
                }
                GameState::Paused => {
                    self.state = GameState::InGame;
                    return;
                }
                _ => {}
            }
        }

        //? State Machine Handling
        match self.state {
            GameState::Splash => return,
            GameState::StartMenu {
                ref mut animation_progress,
            } => {
                if *animation_progress < 1.0 {
                    *animation_progress += ctx.delta_time * 1.5;
                    if *animation_progress > 1.0 {
                        *animation_progress = 1.0;
                    }
                }
                return;
            }
            GameState::Paused
            | GameState::Title { .. }
            | GameState::Pages { .. }
            | GameState::Workshop
            | GameState::Results
            | GameState::End => return,
            GameState::InGame => {}
        }

        //? track whether last input came from gamepad or keyboard/mouse
        if ctx.input.any_gamepad() {
            self.using_gamepad = true;
        } else if ctx.input.any_keyboard_or_mouse() {
            self.using_gamepad = false;
        }

        //? Sync the tick rate back to the engine; keep frame times for the tuning panel.
        ctx.fixed_tick_rate = config::SIM_HZ;
        self.frames.push(ctx.delta_time * 1000.0);

        //? On WASM, canvas dimensions may be incorrect during initialization.
        //? Detect when screen height stabilizes and reposition player if needed.
        if !self.screen_initialized {
            self.init_frame_count += 1;

            if (ctx.screen_height - self.initial_screen_height).abs() > 10.0 {
                //? Re-anchor the level geometry to the new screen height before reading spawn.
                self.level.update(
                    self.player.position().x,
                    ctx.screen_width,
                    ctx.screen_height,
                );
                let correct_spawn = self.respawn_point();
                self.player.set_position(correct_spawn);
                self.camera_x = (correct_spawn.x - ctx.screen_width / 2.0).max(0.0);
                self.camera_y = self
                    .level
                    .clamp_camera_y(correct_spawn.y - ctx.screen_height / 2.0, ctx.screen_height);
                self.prev_camera_x = self.camera_x;
                self.prev_camera_y = self.camera_y;
                self.initial_screen_height = ctx.screen_height;
                self.screen_initialized = true;
            } else if self.init_frame_count > 10 {
                self.screen_initialized = true;
            }
        }

        //? Update level (handles screen resize) and shift entities by the same delta
        let dy = self.level.update(
            self.player.position().x,
            ctx.screen_width,
            ctx.screen_height,
        );
        if dy.abs() > 0.001 {
            self.player.entity.position.y += dy;
            self.player.shift_prev_position_y(dy);
            for enemy in &mut self.enemies {
                enemy.entity.position.y += dy;
                enemy.spawn_position.y += dy;
                if let Some(h) = &mut enemy.hang {
                    h.bolt.y += dy;
                }
                if let Some(ref mut plat) = enemy.spawn_platform {
                    plat.center.y += dy;
                }
                if let Some(w) = &mut enemy.wade {
                    w.still += dy;
                    w.surface += dy;
                }
            }
            self.camera_y += dy;
            self.prev_camera_y += dy;
        }

        //? Update player (input gathering, visual state, animation, no physics)
        if let Some(scene) = &mut self.entrance {
            use JourneyAction::{Attack, Back, Block, Dash, Grapple, Jump};
            let any = [Attack, Back, Block, Dash, Grapple, Jump]
                .into_iter()
                .any(|a| ctx.input.is_action_just_pressed(a));
            if scene.t > entrance::DEAF {
                scene.skipped |= scene.back.is_none()
                    && (any || ctx.input.is_key_just_pressed(engine::Key::Enter));
            }
        } else {
            self.player.update(ctx);
        }

        if !self.player.is_dead
            && self.level.hatch.is_none()
            && self.player.position().y > self.level.death_y_threshold
        {
            self.player.respawn(self.respawn_point());
        }

        self.player.clamp_to_bounds(0.0, f32::INFINITY);

        //? Interpolate camera between fixed ticks for smooth rendering
        let alpha = ctx.interpolation_alpha;
        let cam_x = self.prev_camera_x + (self.camera_x - self.prev_camera_x) * alpha;
        let cam_y = self.prev_camera_y + (self.camera_y - self.prev_camera_y) * alpha;

        //? Pixel-snap camera offsets to prevent sub-pixel jitter in the renderer
        ctx.camera_offset_x = cam_x.round();
        ctx.camera_offset_y = cam_y.round();
        //? Closing in on her while the long note gathers, and flung back as it goes off.
        let close = match self.player.note_held().filter(|t| *t <= 1.0) {
            Some(t) => 1.0 + 0.42 * t * t,
            None if self.note_due => self.near,
            None => 1.0,
        };
        self.near += (close - self.near) * (ctx.delta_time * 16.0).min(1.0);
        if (self.near - 1.0).abs() < 0.004 {
            self.near = 1.0;
        }
        if let Some(t) = &mut self.boom {
            *t += ctx.delta_time;
            if *t > 1.0 {
                self.boom = None;
            }
        }
        ctx.camera_zoom = self.entrance.as_ref().map_or(self.near, |e| e.zoom);
        if self.entrance.is_none() && self.near > 1.0 {
            //* In on her, not on the middle of the view: she stays where she is on the screen.
            let half = engine::Vec2::new(ctx.screen_width, ctx.screen_height) / 2.0;
            let off = self.player.interp_position(alpha) - engine::Vec2::new(cam_x, cam_y) - half;
            let k = 1.0 - 1.0 / self.near;
            ctx.camera_offset_x = (cam_x + off.x * k).round();
            ctx.camera_offset_y = (cam_y + off.y * k).round();
        }
    }

    fn render(&mut self, ctx: &mut Context<JourneyAction>) {
        self.render_frame(ctx);
        if self.menus.settings.fps && self.state != GameState::Splash {
            let corner = engine::Vec2::new(
                ctx.camera_offset_x + ctx.screen_width - 6.0,
                ctx.camera_offset_y + 5.0,
            );
            screens::draw_fps(ctx, &self.font, corner, ctx.average_fps());
        }
    }

    fn ui(
        &mut self,
        ctx: &egui::Context,
        engine_ctx: &mut Context<JourneyAction>,
        _params: &mut engine::SceneParams,
    ) {
        match self.state {
            GameState::StartMenu { animation_progress } => {
                self.show_start_menu(ctx, engine_ctx, animation_progress);
            }
            //? The game's own menus are drawn in render(), not in egui.
            GameState::Splash
            | GameState::Paused
            | GameState::Title { .. }
            | GameState::Pages { .. }
            | GameState::Workshop
            | GameState::Results
            | GameState::End => {}
            GameState::InGame if self.workshop != Some(workshop::Place::Playground) => {}
            GameState::InGame => {
                let p = &self.player;
                let readout = panel::Readout {
                    state: format!("{:?}", p.state),
                    combat_move: format!("{:?}", p.entity.combat.current_move),
                    wall: if p.entity.touching_wall_left {
                        Some("LEFT")
                    } else if p.entity.touching_wall_right {
                        Some("RIGHT")
                    } else {
                        None
                    },
                    dash_ready: p.dash_charge.ready,
                    grapple: p.grapple_target.is_some(),
                };
                let across = p.position().x - engine_ctx.camera_offset_x;
                let perf = engine_ctx.perf();
                self.tuning.show(
                    ctx,
                    panel::Panel {
                        physics: &mut self.physics_config,
                        scene: &mut self.scene,
                        audio: &mut engine_ctx.audio,
                        perf,
                        frames: &self.frames,
                        readout,
                        she_is_at: across / engine_ctx.screen_width,
                        pending_audio: &mut engine_ctx.pending_ui_audio,
                    },
                );
                self.player.mouse_is_taken = self.tuning.under_pointer;
            }
        }
    }
}

//? WASM entry point
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn wasm_main() {
    log::info!("Target: WASM. Launching Journey Engine...");
    engine::run_wasm::<JourneyGame>();
}

impl JourneyGame {
    //? The tuning panel's overlays: the camera's dead zone and what she is doing, over her.
    fn draw_tuning_overlays(&self, ctx: &mut Context<JourneyAction>) {
        if self.scene.show_dead_zone {
            let cam = self.scene.camera;
            let centre = engine::Vec2::new(
                ctx.camera_offset_x + ctx.screen_width / 2.0,
                ctx.camera_offset_y + ctx.screen_height / 2.0,
            );
            let size = engine::Vec2::new(cam.dead_zone_x.max(1.0), cam.dead_zone_y.max(1.0));
            let at = centre - size / 2.0;
            let colour = [0.4, 0.85, 1.0, 0.7];
            let edges = [
                (at, engine::Vec2::new(size.x, 1.0)),
                (
                    at + engine::Vec2::new(0.0, size.y - 1.0),
                    engine::Vec2::new(size.x, 1.0),
                ),
                (at, engine::Vec2::new(1.0, size.y)),
                (
                    at + engine::Vec2::new(size.x - 1.0, 0.0),
                    engine::Vec2::new(1.0, size.y),
                ),
            ];
            for (pos, extent) in edges {
                ctx.draw_rect_layer(engine::RenderLayer::Debug, pos, extent, colour);
            }
        }
        if self.scene.show_combat {
            let c = &self.player.entity.combat;
            let mut lines = vec![format!("{:?}", self.player.state).to_ascii_uppercase()];
            if let Some(mv) = c.current_move {
                lines
                    .push(format!("{:?} {:?} {}", mv, c.phase, c.frame_timer).to_ascii_uppercase());
            }
            let head = self.player.position() - engine::Vec2::new(0.0, config::PLAYER_HEIGHT / 2.0);
            for (i, line) in lines.iter().rev().enumerate() {
                let at = engine::Vec2::new(
                    head.x - art::font::Font::width(line, 1.0) / 2.0,
                    head.y - 12.0 - i as f32 * 9.0,
                );
                self.font
                    .draw(ctx, line, at, 1.0, screens::TITLE_COLOUR, 0.9);
            }
        }
    }

    //? Render the level and player
    fn render_frame(&mut self, ctx: &mut Context<JourneyAction>) {
        if matches!(self.state, GameState::StartMenu { .. }) {
            return;
        }
        if self.state == GameState::Splash {
            let camera = engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
            let t = self.menus.tune + overture::LEAD as f32;
            self.splash_art.draw(ctx, &self.font, camera, t);
            return;
        }

        //? The game's menus over the world (Debug layer: drawn on top of everything).
        if let Some(screen) = self.current_screen() {
            let alpha = match self.state {
                GameState::Title { leave: Some(t) } => (1.0 - t / TITLE_FADE_SECONDS).max(0.0),
                _ => 1.0,
            };
            //? The title scene stands behind the title and the screens reached from it.
            let behind_title = matches!(self.state, GameState::Title { .. } | GameState::Workshop);
            let camera = engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
            if behind_title {
                self.title_art.draw(ctx, camera, self.menu_time, alpha);
            }
            let tower = self.tower.as_ref().filter(|_| self.state == GameState::End);
            if let Some(tower) = tower {
                tower.draw(ctx, camera);
            }
            //? A board full of lit numbers: at the usual glow they run into each other.
            if self.state == GameState::Results {
                ctx.override_bloom(engine::BloomSettings {
                    intensity: ctx.bloom.intensity * 0.3,
                    radius: 1.0,
                    ..ctx.bloom
                });
            }
            let covered = behind_title && alpha >= 1.0
                || tower.is_some()
                || matches!(self.state, GameState::Pages { .. });
            self.menus.draw(
                ctx,
                &self.font,
                screen,
                engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y),
                engine::Vec2::new(ctx.screen_width, ctx.screen_height),
                alpha,
                self.menu_time,
            );
            //? While the scene covers the screen, the world behind it is not drawn.
            if covered {
                return;
            }
        }

        if self.out_of_dark > 0.0 && self.state == GameState::InGame {
            ctx.draw_rect_layer(
                engine::RenderLayer::Debug,
                engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y),
                engine::Vec2::new(ctx.screen_width, ctx.screen_height),
                [0.0, 0.0, 0.0, self.out_of_dark],
            );
        }

        //? A great bell's chain in reach glows like any other anchor. No button is shown:
        //? working out that the bell can be cut down is the player's find.
        if self.state == GameState::InGame
            && self.player.grapple_chain.is_some()
            && self.player.state != player::PlayerState::ChainHang
            && let (Some(at), Some(art)) = (self.player.grapple_target, &self.world_art)
        {
            let [r, g, b] = art::world::TUNER_BLUE;
            let pulse = 0.5 + 0.2 * (self.art_time * 6.0).sin();
            art.glow(ctx, at, 22.0, [r, g, b, pulse]);
        }

        //? Her moves with a recharge, bottom left: only the ones she has.
        let plain = self.entrance.is_none() && self.near < 1.01 && !bare();
        if self.state == GameState::InGame && !self.player.is_dead && plain {
            let has = self.player.abilities;
            let held = [
                (has.dash, player::Move::Dash, self.player.dash_charge),
                (has.hook, player::Move::Hook, self.player.grapple_charges),
                (has.note, player::Move::Note, self.player.note_charge),
            ];
            let mut x = 10.0;
            for (_, mv, charges) in held.into_iter().filter(|h| h.0) {
                let at = engine::Vec2::new(
                    ctx.camera_offset_x + x,
                    ctx.camera_offset_y + ctx.screen_height - 10.0,
                );
                x += screens::draw_move_icon(ctx, at, mv, &charges) + 4.0;
            }
            let free = self.tree(false).purse.free(has);
            if free > 0 {
                let at = engine::Vec2::new(
                    ctx.camera_offset_x + x,
                    ctx.camera_offset_y + ctx.screen_height - 10.0,
                );
                screens::draw_points(ctx, &self.font, at, free, self.point_came);
            }
        }

        if self.state == GameState::InGame && self.menus.settings.counter && plain {
            let corner = engine::Vec2::new(
                ctx.camera_offset_x + ctx.screen_width - 10.0,
                ctx.camera_offset_y + ctx.screen_height - 12.0,
            );
            screens::draw_tally(ctx, &self.font, corner, &self.tally);
        }

        //? The Warden's bar, once it is fighting: a plate for each blow it can still take.
        if self.state == GameState::InGame
            && plain
            && let Some(w) = self.enemies.iter().find(|e| {
                e.enemy_type == enemy::EnemyType::Warden
                    && e.is_alive()
                    && !matches!(
                        e.state,
                        enemy::EnemyState::Idle
                            | enemy::EnemyState::Patrol { .. }
                            | enemy::EnemyState::Kneeling
                    )
            })
        {
            screens::draw_boss_bar(
                ctx,
                &self.font,
                engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y),
                engine::Vec2::new(ctx.screen_width, ctx.screen_height),
                w.who().map_or("", entrance::Who::name),
                w.blows().saturating_sub(w.cracks),
                w.blows(),
                1.0,
            );
        }

        //? Entering a floor: its name stamped in bronze, fading in and out.
        if let (Some(t), Some(name), true) = (
            self.floor_title_t,
            self.level
                .materials
                .as_ref()
                .and_then(|m| floor_name(&m.identifier)),
            self.state == GameState::InGame,
        ) {
            let a = (t / 0.4).min(1.0) * ((FLOOR_TITLE_SECONDS - t) / 0.8).clamp(0.0, 1.0);
            let w = art::font::Font::width(name, 2.0);
            self.font.draw(
                ctx,
                name,
                engine::Vec2::new(
                    ctx.camera_offset_x + ((ctx.screen_width - w) / 2.0).round(),
                    ctx.camera_offset_y + 64.0,
                ),
                2.0,
                art::canvas::rgb(226, 176, 102),
                a,
            );
        }

        //? Unlocks not taken yet: the kit floating over the floor, humming.
        for (i, (at, _)) in self.level.unlocks.iter().enumerate() {
            if let (false, Some(world)) = (self.collected.contains(&i), &self.world_art) {
                world.draw_point(ctx, *at, self.art_time);
            }
        }
        //? A point just picked up: what it is, and what to hold. It stays until she has looked.
        if let (Some(t), true) = (self.point_popup, self.state == GameState::InGame)
            && self.entrance.is_none()
        {
            let a = (t / 0.4).min(1.0);
            let cam = engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
            let name = "SKILL POINT";
            let x = ((ctx.screen_width - art::font::Font::width(name, 2.0)) / 2.0).round();
            let at = cam + engine::Vec2::new(x, 64.0);
            let colour = art::canvas::rgb(226, 176, 102);
            self.font.draw(ctx, name, at, 2.0, colour, a);
            let middle = cam + engine::Vec2::new(ctx.screen_width / 2.0, 88.0);
            let held = self.pages_held.unwrap_or(0.0) / HOLD_SECONDS;
            let pad = self.using_gamepad;
            screens::draw_hold(ctx, &self.font, middle, pad, held.min(1.0), a);
        }
        //? A move just gained: its kit's name stamped, with the button that does it.
        if let (Some((mv, t)), true) = (self.unlock_stamp, self.state == GameState::InGame) {
            let a = (t / 0.4).min(1.0) * ((FLOOR_TITLE_SECONDS - t) / 0.8).clamp(0.0, 1.0);
            let (name, button, verb) = unlock_words(mv);
            let cam = engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
            let w = art::font::Font::width(name, 2.0);
            self.font.draw(
                ctx,
                name,
                cam + engine::Vec2::new(((ctx.screen_width - w) / 2.0).round(), 64.0),
                2.0,
                art::canvas::rgb(226, 176, 102),
                a,
            );
            let row = screens::button_width(button, self.using_gamepad)
                + 4.0
                + art::font::Font::width(verb, 1.0);
            let x = cam.x + ((ctx.screen_width - row) / 2.0).round();
            let y = cam.y + 88.0;
            let bw = screens::draw_button(
                ctx,
                &self.font,
                engine::Vec2::new(x, y),
                button,
                self.using_gamepad,
                a,
            );
            self.font.draw(
                ctx,
                verb,
                engine::Vec2::new(x + bw + 4.0, y + 2.0),
                1.0,
                art::canvas::rgb(198, 154, 94),
                a,
            );
        }

        //? Accessibility: a visual pulse on every beat while a fight is on.
        if self.menus.settings.beat_cue
            && self.state == GameState::InGame
            && self.enemies.iter().any(|e| e.in_fight())
        {
            let tpb = self.clock.beat.ticks_per_beat() as f32;
            let phase = (self.clock.beat.tick() as f32 % tpb) / tpb;
            let a = (1.0 - phase * 3.0).max(0.0) * 0.8;
            ctx.draw_rect_layer(
                engine::RenderLayer::Debug,
                engine::Vec2::new(
                    ctx.camera_offset_x,
                    ctx.camera_offset_y + ctx.screen_height - 3.0,
                ),
                engine::Vec2::new(ctx.screen_width, 2.0),
                art::canvas::linear(art::canvas::rgb(226, 176, 102), a),
            );
        }

        //? Frustum culling for platforms: skip if outside the camera view rect
        let cam_left = ctx.camera_offset_x;
        let cam_top = ctx.camera_offset_y;
        let cam_right = cam_left + ctx.screen_width;
        let cam_bottom = cam_top + ctx.screen_height;
        let solid_cells: HashSet<(i32, i32)> = self
            .level
            .platforms
            .iter()
            .filter(|p| p.platform_type != PlatformType::OneWay)
            .map(tile_cell)
            .collect();

        let art_active = self.level.materials.is_some() && self.world_art.is_some();
        if let Some(art) = self.world_art.as_ref().filter(|_| art_active) {
            art.draw(
                ctx,
                &art::world::DrawState {
                    camera: engine::Vec2::new(cam_left, cam_top),
                    screen: engine::Vec2::new(ctx.screen_width, ctx.screen_height),
                    top: self.level.top,
                    bells: &self.rigging.bells,
                    target: self
                        .player
                        .grapple_bell
                        .filter(|_| self.player.grapple_target.is_some())
                        .filter(|_| {
                            !matches!(
                                self.player.state,
                                player::PlayerState::GrapplePull | player::PlayerState::Swing
                            )
                        }),
                    rung: &self.rung,
                    channels: &self.channels(),
                    waves: &self.surges,
                    wader: self
                        .enemies
                        .iter()
                        .find_map(|e| e.wade.as_ref().map(|w| (e, w))),
                    offering: self.offering.as_ref(),
                    dented: self.level.floor == Some(0),
                    //* Down in the shaft, if there is one.
                    exit: self.level.hatch.map_or(self.level.exit_spawn, |h| {
                        h.aabb.center + engine::Vec2::new(0.0, 22.0)
                    }),
                    time: self.art_time,
                    embers: self.ember_depth,
                    hush: self.hush,
                },
            );
            for pair in &self.rigging.pairs {
                let (x, y) = (pair.middle.x, pair.axle);
                if (x - cam_left - ctx.screen_width / 2.0).abs() < ctx.screen_width
                    && y > cam_top - 60.0
                    && y < cam_bottom + 60.0
                {
                    art::wheels::draw(ctx, pair, y - rigging::WHEEL - 10.0);
                }
            }
            for h in &self.hammers {
                let gap = 60.0;
                if h.foot.x > cam_left - gap
                    && h.foot.x < cam_right + gap
                    && h.ceiling < cam_bottom
                    && h.foot.y > cam_top - gap
                {
                    art::hammer::draw(ctx, h, self.art_time);
                }
            }
            for p in &self.pours {
                art::pour::draw(ctx, p, self.art_time, art);
            }
            for v in &self.level.vents {
                art::pour::draw_vent(ctx, *v, self.art_time);
            }
            for s in &self.surges {
                art::surge::draw(ctx, s, self.art_time, art);
            }
            if let Some(note) = &self.ripple {
                note.draw(ctx, Some(art));
            }
            if let Some(t) = self.player.note_held().filter(|t| *t <= 1.0) {
                let side = if self.player.facing_right() {
                    1.0
                } else {
                    -1.0
                };
                let foot = self.player.position()
                    + engine::Vec2::new(9.0 * side, config::PLAYER_HEIGHT / 2.0);
                ripple::draw_gathering(ctx, foot, t, self.art_time, Some(art));
            }
            //? What the sling would take, and the hook out to what it took.
            if let Some(at) = self.player.sling_target {
                let [r, g, b] = art::world::TUNER_BLUE;
                art.glow(ctx, at, 20.0, [r, g, b, 0.9]);
            }
            if let Some((from, to, age)) = self.cut_line {
                draw_cut(ctx, from, to, age);
            }
            art::shaft::draw(
                ctx,
                &self.level,
                engine::Vec2::new(cam_left, cam_top),
                engine::Vec2::new(ctx.screen_width, ctx.screen_height),
            );
            if let Some(hatch) = &self.level.hatch {
                let open = if hatch.open {
                    self.hatch_t / art::shaft::HATCH_SECONDS
                } else {
                    0.0
                };
                art::shaft::draw_hatch(ctx, hatch, open);
            }
        } else {
            for platform in &self.level.platforms {
                let pos = platform.aabb.top_left();
                let right = pos.x + platform.aabb.size.x;
                let bottom = pos.y + platform.aabb.size.y;
                if right < cam_left || pos.x > cam_right || bottom < cam_top || pos.y > cam_bottom {
                    continue;
                }
                render_platform_tile(ctx, platform, &solid_cells);
            }
        }

        //? Render grapple nodes with a glow
        let pulse = {
            let t = instant::SystemTime::now()
                .duration_since(instant::SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f32();
            (t * 3.0).sin() * 0.5 + 0.5
        };
        for node in self.level.grapple_nodes.iter().filter(|_| !art_active) {
            let node_size = node.radius * 2.0;
            let base_alpha = 0.5 + pulse * 0.4;
            let in_range =
                (node.position - self.player.position()).length() <= config::GRAPPLE_DETECT_RANGE;
            let color = if in_range {
                [0.2, 0.9, 1.0, base_alpha]
            } else {
                [0.3, 0.5, 0.6, base_alpha * 0.5]
            };
            let top_left = node.position - engine::Vec2::new(node.radius, node.radius);
            ctx.draw_rect(top_left, engine::Vec2::new(node_size, node_size), color);
            ctx.draw_rect_additive(
                top_left,
                engine::Vec2::new(node_size, node_size),
                [color[0], color[1], color[2], color[3] * 0.35],
            );
        }

        if let (Some(animals), Some(world)) = (&self.animals, &self.world_art) {
            let view = engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
            let screen = engine::Vec2::new(ctx.screen_width, ctx.screen_height);
            let light = if self.level.floor == Some(4) {
                0.8
            } else {
                1.0
            };
            let view = (view, screen, self.level.top);
            art::animals::draw(ctx, animals, view, (self.art_time, light), world);
        }
        self.draw_stage(ctx);
        //? The bell over the pit, under her feet.
        if let Some(bell) = &self.great_swing {
            let rod = bell.rod();
            let sheet = *self
                .great_art
                .get_or_insert_with(|| art::great_bell::upload(ctx, rod));
            bell.draw(ctx, sheet);
        }
        {
            //? The tuner, drawn in code (step 4).
            let pos = self.player.interp_position(ctx.interpolation_alpha);
            let mut look = art::tuner::Look::from_player(&self.player, pos);
            //* The hook itself sits in the lip, which rocks.
            if let Some(bell) = self
                .player
                .grapple_bell
                .and_then(|i| self.rigging.bells.get(i))
                .filter(|_| look.grapple_target.is_some())
            {
                look.grapple_target = Some(bell.lip());
            }
            if let Some(w) = &self.whirl {
                let at = self.molten.held().unwrap_or(w.caught);
                look.sling = Some((at, w.t));
            }
            //* What the note draws up out of the floor lifts her coat and hair.
            if let Some(t) = self.player.note_held().filter(|t| *t <= 1.0) {
                look.velocity.y = 330.0 * t;
            }
            self.tuner.draw(ctx, &look, self.art_time);

            //? Debug overlay: color-coded boxes for player
            if self.scene.show_collision_box {
                enemy::render_debug_boxes(ctx, &self.player.entity);

                //? Wall contact indicators: small markers on touching side
                let p = self.player.position();
                let half_w = config::PLAYER_WIDTH / 2.0;
                if self.player.entity.touching_wall_left {
                    ctx.draw_rect_layer(
                        engine::RenderLayer::Debug,
                        engine::Vec2::new(p.x - half_w - 3.0, p.y - 4.0),
                        engine::Vec2::new(3.0, 8.0),
                        [1.0, 0.5, 0.0, 0.8],
                    );
                }
                if self.player.entity.touching_wall_right {
                    ctx.draw_rect_layer(
                        engine::RenderLayer::Debug,
                        engine::Vec2::new(p.x + half_w, p.y - 4.0),
                        engine::Vec2::new(3.0, 8.0),
                        [1.0, 0.5, 0.0, 0.8],
                    );
                }
            }
        }

        //? Chains in the depth of the tower, hidden behind walls and floors.
        if let (Some(h), Some(m)) = (&self.hangings, &self.level.materials) {
            let top = self.level.top;
            let solid = |p: engine::Vec2| {
                let (cx, cy) = ((p.x / 16.0).floor(), ((p.y - top) / 16.0).floor());
                let wall =
                    cx >= 0.0 && cy >= 0.0 && m.material_at(cx as usize, cy as usize).is_some();
                wall || self.level.dark(p.y) > 0.3
            };
            h.draw(
                ctx,
                engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y),
                top,
                &solid,
            );
        }

        //? Great bells hang behind the workers.
        for bell in &self.great_bells {
            bell.draw(ctx);
        }

        //? Render enemies: Ringers drawn in code, the old types as before.
        for enemy in &self.enemies {
            if enemy.wade.is_some() && art_active {
                //* Drawn with the metal he stands in.
            } else if let Some(f) = &enemy.founder {
                art::founder::draw(ctx, enemy, f, self.art_time);
            } else if enemy.duel.is_some() {
                let look = art::tuner::Look::from_listener(enemy);
                self.listener.draw(ctx, &look, self.art_time);
            } else if enemy.is_worker() {
                let targeted = self
                    .player
                    .grapple_target
                    .is_some_and(|t| (t - enemy.hook_point()).length() < 4.0);
                let look = art::ringer::Look::from_enemy(enemy, &self.enemy_move_db, targeted);
                art::ringer::draw(ctx, &look, self.art_time);
                if let Some(world) = &self.world_art {
                    for (at, r, a) in art::ringer::lights(&look, self.art_time) {
                        world.glow(ctx, at, r, [1.0, 0.40, 0.10, a]);
                    }
                }
            } else {
                enemy::render_enemy(ctx, enemy);
            }
        }

        self.draw_hush(ctx);
        //? The long note going off.
        if let Some(t) = self.boom {
            let side = if self.player.facing_right() {
                12.0
            } else {
                -12.0
            };
            ripple::draw_burst(
                ctx,
                engine::Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y),
                engine::Vec2::new(ctx.screen_width, ctx.screen_height),
                self.player.position() + engine::Vec2::new(side, 2.0),
                t,
                if self.menus.settings.shake { 1.0 } else { 0.35 },
            );
        }
        self.draw_ending(ctx);
        self.draw_entrance(ctx);

        //? Render projectiles
        projectile::render_projectiles(ctx, &self.projectiles);
        self.molten
            .draw(ctx, self.art_time, self.world_art.as_ref());

        //? Render VFX bursts (expanding neon squares on kill)
        //? Kill bursts: the armour shatters. A bronze ring and shards flung out and falling.
        for (n, burst) in self.vfx_bursts.iter().enumerate() {
            let t = 1.0 - (burst.timer as f32 / burst.max_timer as f32);
            let fade = 1.0 - t;
            let radius = 3.0 + t * 22.0;
            let ring = (radius * 5.0) as i32;
            for i in 0..ring {
                let a = i as f32 / ring as f32 * std::f32::consts::TAU;
                let p = burst.position + engine::Vec2::new(a.cos(), a.sin()) * radius;
                ctx.draw_rect_additive(
                    engine::Vec2::new(p.x.round(), p.y.round()),
                    engine::Vec2::ONE,
                    [1.0, 0.74, 0.40, 0.7 * fade],
                );
            }
            for k in 0..14 {
                let seed = (n * 31 + k) as f32;
                let a = seed * 2.399;
                let speed = 30.0 + (seed * 7.13).sin().abs() * 50.0;
                let time = t * burst.max_timer as f32 / 60.0;
                let p = burst.position
                    + engine::Vec2::new(
                        a.cos() * speed * time,
                        a.sin() * speed * time - 20.0 * time,
                    )
                    + engine::Vec2::new(0.0, 220.0 * time * time);
                let lit = if k % 3 == 0 {
                    [0.95, 0.75, 0.42, fade]
                } else {
                    [0.55, 0.36, 0.18, fade]
                };
                ctx.draw_rect(
                    engine::Vec2::new(p.x.round(), p.y.round()),
                    engine::Vec2::new(if k % 2 == 0 { 2.0 } else { 1.0 }, 1.0),
                    lit,
                );
            }
        }

        //? Debug overlay: color-coded boxes for enemies
        if self.scene.show_collision_box && self.state == GameState::InGame {
            for enemy in &self.enemies {
                if enemy.is_alive() {
                    enemy::render_debug_boxes(ctx, &enemy.entity);
                }
            }
        }
        if self.state == GameState::InGame {
            self.draw_tuning_overlays(ctx);
        }
    }
}
