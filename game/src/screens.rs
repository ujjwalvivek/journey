/**--------------------------------------------------------------------------------
 *!  The game's menus (step 6, UI.md): title, pause, settings, floors, the end,
 *!  and the Workshop.
 *?  Drawn over the live world in the game's own pixel font, as bronze plates on
 *?  an iron board hanging on chains. Gamepad first: up and down to move, jump
 *?  (A) or Enter to choose, Esc or B to go back, left and right to change a
 *?  value; the mouse hovers and clicks the plates too, right-click goes back.
 *?  Every plate is a bell: moving plays a step of the scale, choosing rings
 *?  higher, going back rings lower. The Workshop (dev mode) is the home of the
 *?  developer tools that still use egui: level editor, benchmark, engine options.
 *--------------------------------------------------------------------------------**/
use crate::art::canvas::{Rgb, linear, mix, rgb};
use crate::art::font::Font;
use crate::art::title::{
    BELL_CX, BELL_MENU_Y, BELL_TITLE_Y, TitleStyle, bell_half_width, bell_lit, bell_ring_y,
};
use crate::audio::AudioEvent;
use crate::input::JourneyAction;
use engine::{Context, GamepadButton, Key, MouseBinding, RenderLayer, Vec2};
use std::cell::Cell;

const TITLE: &str = "STRIKE A NOTE";
const PLATE_H: f32 = 15.0;
const PLATE_GAP: f32 = 6.0;
const PLATE_PAD: f32 = 10.0;
const BOARD_PAD: f32 = 12.0;
const LINE_H: f32 = 13.0;

pub(crate) const TEXT: Rgb = rgb(198, 154, 94);
pub(crate) const TEXT_DIM: Rgb = rgb(110, 84, 54);
pub(crate) const TEXT_LIT: Rgb = rgb(252, 228, 162);
pub(crate) const TITLE_COLOUR: Rgb = rgb(226, 176, 102);
const PLATE: Rgb = rgb(66, 45, 27);
const PLATE_LIT: Rgb = rgb(96, 66, 37);
pub(crate) const PLATE_TOP: Rgb = rgb(168, 118, 62);
pub(crate) const PLATE_BOTTOM: Rgb = rgb(30, 20, 13);
const RIVET: Rgb = rgb(226, 176, 102);
const CHAIN: Rgb = rgb(120, 120, 132);
const CHAIN_DARK: Rgb = rgb(58, 58, 66);
pub(crate) const TUNER_BLUE: Rgb = rgb(158, 204, 255);
pub(crate) const BOARD: Rgb = rgb(20, 18, 22);
pub(crate) const FRAME: Rgb = rgb(110, 76, 42);

//? The floors in order (LEVELS.md).
pub const FLOOR_NAMES: [&str; 6] = [
    "THE BELL TOWER",
    "THE TUNING HALL",
    "THE CHAIN SHAFTS",
    "THE FURNACES",
    "THE CASTING FLOOR",
    "THE PIT",
];

//? The well title: the name low on the left, the menu as plain words under it.
const WELL_TITLE_AT: Vec2 = Vec2::new(36.0, 192.0);
const WELL_TITLE_SCALE: f32 = 4.0;
const WELL_MENU_X: f32 = 40.0;
const WELL_MENU_Y: f32 = 240.0;
const WELL_MENU_STEP: f32 = 15.0;
//? The bell title: the angle between words cast round the sound bow.
const BELL_STEP: f32 = 0.62;
const BELL_MENU_SCALE: f32 = 2.0;
//? Where JOURNEY_BELL_SAYS casts its lines: between the rings under the name, then the bow.
const BELL_SAYS_Y: [f32; 2] = [187.0, BELL_MENU_Y];
//? How far the stick is pushed to count, and how it repeats while held (seconds).
const STICK_PUSH: f32 = 0.5;
const STICK_FIRST_REPEAT: f32 = 0.4;
const STICK_REPEAT: f32 = 0.13;
const CAST_SHADOW: Rgb = rgb(34, 20, 10);

const CREDITS: [&str; 2] = ["A GAME BY UJJWAL VIVEK", "BUILT ON THE JOURNEY ENGINE"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Pause,
    //? The full screen: the tree, the book and the settings (pages.rs).
    Pages { from: crate::pages::Opened },
    //? After the last floor there is: credits over the tower.
    End,
    //? Developer tools (dev mode only).
    Workshop,
    //? What the benchmark found, on the same board.
    Results,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Item {
    Continue,
    Begin,
    Floors,
    Resume,
    Settings,
    ToTitle,
    Quit,
    //? The same from the pause plates.
    ToDesktop,
    Workshop,
    Tuning,
    Benchmark,
    //? From the pause plates in one of the workshop's levels.
    ToWorkshop,
    Master,
    Music,
    Effects,
    Fullscreen,
    Shake,
    Fps,
    BeatCue,
    Counter,
    //? A gamepad's X and Y buttons, when the engine's guess is wrong.
    GamepadXy,
}

//? What the player chose; the game acts on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Continue,
    Begin,
    OpenFloors,
    StartFloor(u8),
    //? Tune a move, or undo it.
    Tune(crate::player::Move),
    Resume,
    OpenSettings,
    ToTitle,
    Quit,
    Workshop,
    Tuning,
    Benchmark,
    ToWorkshop,
    Back,
    //? A setting changed; apply and save them.
    Changed,
}

//? Swap a gamepad's X and Y buttons, or let the engine guess from the pad and what runs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GamepadSwap {
    #[default]
    Auto,
    On,
    Off,
}

impl GamepadSwap {
    pub fn forced(self) -> Option<bool> {
        match self {
            Self::Auto => None,
            Self::On => Some(true),
            Self::Off => Some(false),
        }
    }

    pub fn to_text(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::On => "on",
            Self::Off => "off",
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Auto),
            "on" => Some(Self::On),
            "off" => Some(Self::Off),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "AUTO",
            Self::On => "SWAPPED",
            Self::Off => "NORMAL",
        }
    }

    //? Auto, then swapped, then normal, and round again.
    pub fn step(self, delta: i32) -> Self {
        let order = [Self::Auto, Self::On, Self::Off];
        let i = order.iter().position(|&v| v == self).unwrap_or(0) as i32;
        order[((i + delta).rem_euclid(3)) as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    //* 0..=10
    pub master: u8,
    pub music: u8,
    pub effects: u8,
    pub fullscreen: bool,
    pub shake: bool,
    //* Frames per second, top right on every screen.
    pub fps: bool,
    //* Accessibility: a visual pulse on every beat during a fight.
    pub beat_cue: bool,
    //* Parries and deaths, bottom right in play.
    pub counter: bool,
    pub gamepad_xy: GamepadSwap,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master: 8,
            music: 8,
            effects: 10,
            fullscreen: true,
            shake: true,
            fps: false,
            beat_cue: false,
            counter: true,
            gamepad_xy: GamepadSwap::Auto,
        }
    }
}

//? Where everything on a screen goes, in screen pixels. Drawing and the mouse share it.
struct Layout {
    title_band: Option<f32>,
    board: (Vec2, Vec2),
    header: Option<(&'static str, Vec2)>,
    lines: Vec<(&'static str, Vec2)>,
    plates: Vec<(Vec2, Vec2)>,
    plate_w: f32,
}

pub struct Menus {
    pub index: usize,
    pub settings: Settings,
    dev: bool,
    //? How many floors are finished (saved); unlocks the floors list.
    pub finished: u8,
    //? The pages of the Listener's book that are open (saved).
    pub book: crate::book::Open,
    //? A descent is under way: the title offers CONTINUE first.
    pub can_continue: bool,
    //? Play is in one of the workshop's levels: pause leads back to the workshop.
    pub in_workshop: bool,
    //? The workshop's choice that is being painted, and how far it is.
    pub(crate) readying: Option<(Item, String)>,
    //? The benchmark's figures, shown on the results board.
    pub results: Vec<(&'static str, String)>,
    //? And each floor's frame rate, beside them.
    pub by_floor: Vec<(&'static str, String)>,
    //? The last device used was a gamepad: prompts show its buttons.
    pub gamepad: bool,
    pub title_style: TitleStyle,
    //? Seconds since the first blow of the title's tune (overture.rs).
    pub tune: f32,
    //? The bell title turns toward the chosen word: where it is now, and when it was last drawn.
    spin: Cell<f32>,
    logo: crate::art::logo::Logo,
    last_draw: Cell<f32>,
    //? The stick as a menu control: the way it is pushed, and seconds until it repeats.
    stick: (i32, i32),
    stick_repeat: f32,
    pub(crate) pages: crate::pages::Pages,
    //? When the pause board was let down, on the menus' clock.
    pub let_down: f32,
}

impl Menus {
    pub fn new(dev: bool) -> Self {
        Self {
            index: 0,
            settings: Settings::default(),
            dev,
            finished: 0,
            book: crate::book::Open::default(),
            can_continue: false,
            in_workshop: false,
            readying: None,
            results: Vec::new(),
            by_floor: Vec::new(),
            gamepad: false,
            title_style: TitleStyle::Bell,
            tune: 0.0,
            spin: Cell::new(0.0),
            logo: crate::art::logo::Logo::new(),
            last_draw: Cell::new(0.0),
            stick: (0, 0),
            stick_repeat: 0.0,
            pages: crate::pages::Pages::default(),
            let_down: 0.0,
        }
    }

    pub fn set_dev(&mut self, dev: bool) {
        self.dev = dev;
    }

    //? Floors she has finished, and the one after them, can be started from the list.
    pub(crate) fn reached(&self, floor: u8) -> bool {
        floor <= self.finished && usize::from(floor) < crate::level::FLOORS.len()
    }

    //? Back on the title from another screen: the word that opened it is chosen.
    pub fn back_to_title_from(&mut self, screen: Screen) {
        let word = match screen {
            Screen::Pages { .. } if self.pages.on_floors() => Item::Floors,
            Screen::Pages { .. } => Item::Settings,
            Screen::Workshop => Item::Workshop,
            _ => Item::Begin,
        };
        let items = self.items(Screen::Title);
        self.index = items.iter().position(|i| *i == word).unwrap_or(0);
    }

    pub(crate) fn items(&self, screen: Screen) -> Vec<Item> {
        let native = cfg!(not(target_arch = "wasm32"));
        let mut items = match screen {
            Screen::Title => {
                let mut v = Vec::new();
                if self.can_continue {
                    v.push(Item::Continue);
                }
                v.push(Item::Begin);
                if self.finished > 0 {
                    v.push(Item::Floors);
                }
                v.push(Item::Settings);
                v
            }
            Screen::Pause if self.in_workshop => {
                vec![Item::Resume, Item::Settings, Item::ToWorkshop]
            }
            Screen::Pause => vec![Item::Resume, Item::Settings, Item::ToTitle],
            Screen::End => return vec![Item::ToTitle],
            Screen::Workshop => return vec![Item::Tuning, Item::Benchmark, Item::Fps],
            Screen::Results => return vec![Item::ToWorkshop],
            Screen::Pages { .. } => {
                let mut v = vec![Item::Master, Item::Music, Item::Effects];
                if native {
                    v.push(Item::Fullscreen);
                }
                v.extend([Item::Shake, Item::Fps, Item::BeatCue, Item::Counter]);
                v.push(Item::GamepadXy);
                return v;
            }
        };
        if native {
            items.push(if screen == Screen::Pause {
                Item::ToDesktop
            } else {
                Item::Quit
            });
        }
        if self.dev && screen == Screen::Title {
            items.push(Item::Workshop);
        }
        items
    }

    pub(crate) fn label(&self, item: Item) -> (&'static str, Option<String>) {
        let on = |b: bool| Some(if b { "ON" } else { "OFF" }.to_string());
        match item {
            Item::Continue => ("CONTINUE", None),
            Item::Begin => ("BEGIN", None),
            Item::Floors => ("FLOORS", None),
            Item::Resume => ("RESUME", None),
            Item::Settings => ("SETTINGS", None),
            Item::ToTitle => ("RETURN TO TITLE SCREEN", None),
            Item::Quit => ("QUIT", None),
            Item::ToDesktop => ("RETURN TO DESKTOP", None),
            Item::Workshop => ("WORKSHOP", None),
            Item::Tuning => ("TUNING", self.getting_ready(Item::Tuning)),
            Item::Benchmark => ("BENCHMARK", self.getting_ready(Item::Benchmark)),
            Item::ToWorkshop => ("BACK TO THE WORKSHOP", None),
            Item::Master => ("VOLUME", Some(self.settings.master.to_string())),
            Item::Music => ("MUSIC", Some(self.settings.music.to_string())),
            Item::Effects => ("EFFECTS", Some(self.settings.effects.to_string())),
            Item::Fullscreen => ("FULLSCREEN", on(self.settings.fullscreen)),
            Item::Shake => ("SCREEN SHAKE", on(self.settings.shake)),
            Item::Fps => ("FPS COUNTER", on(self.settings.fps)),
            Item::BeatCue => ("BEAT CUE", on(self.settings.beat_cue)),
            Item::Counter => ("COUNTER", on(self.settings.counter)),
            Item::GamepadXy => (
                "GAMEPAD X/Y",
                Some(self.settings.gamepad_xy.label().to_string()),
            ),
        }
    }

    fn getting_ready(&self, item: Item) -> Option<String> {
        let (which, how_far) = self.readying.as_ref()?;
        (*which == item).then(|| how_far.clone())
    }

    fn header(screen: Screen) -> Option<&'static str> {
        match screen {
            Screen::Title | Screen::End | Screen::Pages { .. } | Screen::Pause => None,
            Screen::Workshop | Screen::Results => Some("WORKSHOP"),
        }
    }

    //? Where a word on the bell's sound bow sits: angle `theta` from the front.
    fn bell_glyphs(text: &str, theta: f32, scale: f32, band_y: f32) -> Vec<(char, Vec2, f32)> {
        //? A little extra room, so letters turned away still do not touch.
        let advance = 6.0 * scale + 2.0;
        let r = bell_half_width(band_y);
        let n = text.chars().count() as f32;
        text.chars()
            .enumerate()
            .map(|(j, ch)| {
                let phi = theta + (j as f32 - (n - 1.0) / 2.0) * advance / r;
                let x = BELL_CX + r * phi.sin() - 2.5 * scale;
                let y = bell_ring_y(band_y - Font::height(scale) / 2.0, phi.sin());
                (ch, Vec2::new(x, y).round(), phi)
            })
            .collect()
    }

    //? The title's hit areas, one per word, for the mouse.
    fn title_layout(&self, size: Vec2) -> Layout {
        let items = self.items(Screen::Title);
        let plates = items
            .iter()
            .enumerate()
            .map(|(i, &item)| {
                let label = self.label(item).0;
                match self.title_style {
                    TitleStyle::Well => (
                        Vec2::new(
                            WELL_MENU_X - 10.0,
                            WELL_MENU_Y + i as f32 * WELL_MENU_STEP - 3.0,
                        ),
                        Vec2::new(Font::width(label, 1.0) + 16.0, WELL_MENU_STEP - 1.0),
                    ),
                    TitleStyle::Bell => {
                        let theta = (i as f32 - self.index as f32) * BELL_STEP;
                        let g = Self::bell_glyphs(label, theta, BELL_MENU_SCALE, BELL_MENU_Y);
                        let visible = theta.cos() > 0.3;
                        let (x0, x1) = (g[0].1.x, g.last().map_or(0.0, |l| l.1.x) + 10.0);
                        let y = g[g.len() / 2].1.y;
                        if visible {
                            (Vec2::new(x0 - 4.0, y - 4.0), Vec2::new(x1 - x0 + 8.0, 22.0))
                        } else {
                            (Vec2::splat(-100.0), Vec2::ZERO)
                        }
                    }
                }
            })
            .collect();
        let _ = size;
        Layout {
            title_band: None,
            board: (Vec2::ZERO, Vec2::ZERO),
            header: None,
            lines: Vec::new(),
            plates,
            plate_w: 0.0,
        }
    }

    fn layout(&self, screen: Screen, size: Vec2) -> Layout {
        if screen == Screen::Title {
            return self.title_layout(size);
        }
        let items = self.items(screen);
        //? The workshop hangs on the same board as the pause menu.
        if screen == Screen::Results {
            let (slab, plates) = crate::pages::results_spots();
            return Layout {
                title_band: None,
                board: (slab, crate::art::pages::PAUSE),
                header: None,
                lines: Vec::new(),
                plates,
                plate_w: 0.0,
            };
        }
        if matches!(screen, Screen::Pause | Screen::Workshop) {
            let (slab, plates) = crate::pages::pause_spots(items.len());
            return Layout {
                title_band: None,
                board: (slab, crate::art::pages::PAUSE),
                header: None,
                lines: Vec::new(),
                plates,
                plate_w: 0.0,
            };
        }
        let lines: &[&'static str] = if screen == Screen::End { &CREDITS } else { &[] };
        let widest = items
            .iter()
            .map(|&i| {
                let (l, v) = self.label(i);
                Font::width(l, 1.0) + v.as_ref().map_or(0.0, |v| Font::width(v, 1.0) + 34.0)
            })
            .chain(lines.iter().map(|l| Font::width(l, 1.0)))
            .fold(0.0f32, f32::max);
        let header = Self::header(screen);
        let header_w = header.map_or(0.0, |h| Font::width(h, 2.0));
        let plate_w = (widest.max(header_w) + PLATE_PAD * 2.0).round();
        let header_h = if header.is_some() {
            Font::height(2.0) + 14.0
        } else {
            0.0
        };
        let lines_h = if lines.is_empty() {
            0.0
        } else {
            lines.len() as f32 * LINE_H + 8.0
        };
        let plates_h = items.len() as f32 * (PLATE_H + PLATE_GAP) - PLATE_GAP;
        let board_w = plate_w + BOARD_PAD * 2.0;
        let board_h = header_h + lines_h + plates_h + BOARD_PAD * 2.0;

        let banded = screen == Screen::End;
        let board_top = if banded {
            //* High, clear of the bells in the tower.
            80.0
        } else {
            ((size.y - board_h) / 2.0).round()
        };
        let board_x = ((size.x - board_w) / 2.0).round();
        let mut top = board_top + BOARD_PAD;
        let header = header.map(|h| {
            let at = Vec2::new(((size.x - header_w) / 2.0).round(), top + 2.0);
            top += header_h;
            (h, at)
        });
        let lines = lines
            .iter()
            .map(|l| {
                let at = Vec2::new(((size.x - Font::width(l, 1.0)) / 2.0).round(), top);
                top += LINE_H;
                (*l, at)
            })
            .collect::<Vec<_>>();
        if !lines.is_empty() {
            top += 8.0;
        }
        let plates = items
            .iter()
            .map(|_| {
                let at = Vec2::new(board_x + BOARD_PAD, top);
                top += PLATE_H + PLATE_GAP;
                (at, Vec2::new(plate_w, PLATE_H))
            })
            .collect();
        Layout {
            title_band: banded.then_some(34.0),
            board: (Vec2::new(board_x, board_top), Vec2::new(board_w, board_h)),
            header,
            lines,
            plates,
            plate_w,
        }
    }

    //? A menu opening over play: a stick still pushed from running does nothing until it
    //? has been let go.
    pub fn ignore_held_stick(&mut self) {
        self.stick_repeat = f32::INFINITY;
        self.stick = (2, 2);
    }

    //? The stick as presses of left/right (x) and up/down (y): one as it is pushed, then
    //? repeating while it is held. The stronger axis wins, so a push is never diagonal.
    pub(crate) fn stick_step(&mut self, x: f32, y: f32, dt: f32) -> (i32, i32) {
        let now = if x.abs().max(y.abs()) < STICK_PUSH {
            (0, 0)
        } else if x.abs() > y.abs() {
            (x.signum() as i32, 0)
        } else {
            (0, y.signum() as i32)
        };
        if now == (0, 0) {
            self.stick = now;
            return now;
        }
        //? Held since before the menu opened.
        if self.stick == (2, 2) {
            return (0, 0);
        }
        if now != self.stick {
            self.stick = now;
            self.stick_repeat = STICK_FIRST_REPEAT;
            return now;
        }
        self.stick_repeat -= dt;
        if self.stick_repeat > 0.0 {
            return (0, 0);
        }
        self.stick_repeat += STICK_REPEAT;
        now
    }

    //? Read menu input for this frame. Sounds go to `audio`.
    pub fn input(
        &mut self,
        screen: Screen,
        ctx: &Context<JourneyAction>,
        size: Vec2,
        audio: &mut Vec<AudioEvent>,
    ) -> Option<Choice> {
        if let Screen::Pages { from } = screen {
            return self.pages_input(from, ctx, audio);
        }
        let items = self.items(screen);
        if self.index >= items.len() {
            self.index = 0;
        }
        let input = &ctx.input;
        //? The d-pad and keys are presses already; only the stick needs turning into them.
        let held = [
            JourneyAction::MoveLeft,
            JourneyAction::MoveRight,
            JourneyAction::MoveUp,
            JourneyAction::MoveDown,
        ]
        .iter()
        .any(|&a| input.is_action_pressed(a));
        let stick = if held {
            (0, 0)
        } else {
            self.stick_step(input.get_move_x(), input.get_move_y(), ctx.delta_time)
        };
        let pressed = |a: JourneyAction| {
            input.is_action_just_pressed(a)
                || match a {
                    JourneyAction::MoveLeft => stick.0 < 0,
                    JourneyAction::MoveRight => stick.0 > 0,
                    JourneyAction::MoveUp => stick.1 < 0,
                    JourneyAction::MoveDown => stick.1 > 0,
                    _ => false,
                }
        };
        let n = items.len();

        //? The mouse: hovering picks a plate, clicking chooses it.
        let layout = self.layout(screen, size);
        let hovered = input.cursor().and_then(|c| {
            layout.plates.iter().position(|(at, sz)| {
                c.x >= at.x && c.x < at.x + sz.x && c.y >= at.y && c.y < at.y + sz.y
            })
        });
        //? On the bell the words move under the cursor, so there a click turns the bell
        //? to a word and a second click chooses it; hovering does nothing.
        let bell = screen == Screen::Title && self.title_style == TitleStyle::Bell;
        if !bell
            && input.cursor_moved()
            && let Some(h) = hovered
            && h != self.index
        {
            self.index = h;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
        }
        let mut clicked = hovered.is_some() && input.is_mouse_just_pressed(MouseBinding::Left);
        if bell
            && clicked
            && let Some(h) = hovered
            && h != self.index
        {
            self.index = h;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
            clicked = false;
        }

        if pressed(JourneyAction::MoveUp) {
            self.index = (self.index + n - 1) % n;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
        }
        if pressed(JourneyAction::MoveDown) {
            self.index = (self.index + 1) % n;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
        }
        let item = items[self.index];

        //? Left and right turn the bell too.
        let delta = if pressed(JourneyAction::MoveLeft) {
            -1
        } else if pressed(JourneyAction::MoveRight) {
            1
        } else {
            0
        };
        if bell && delta != 0 {
            self.index = (self.index as i32 + delta).rem_euclid(n as i32) as usize;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
            return None;
        }
        //? The board's FPS switch turns with left and right, as on the settings page.
        if screen == Screen::Workshop && item == Item::Fps && delta != 0 {
            self.adjust(item, delta);
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
            return Some(Choice::Changed);
        }
        let back = input.is_key_just_pressed(Key::Escape)
            || pressed(JourneyAction::Back)
            || pressed(JourneyAction::Block)
            || input.is_button_just_pressed(GamepadButton::Start) && screen == Screen::Pause;
        if back && !matches!(screen, Screen::Title | Screen::End) {
            audio.push(AudioEvent::MenuNote(0));
            return Some(Choice::Back);
        }

        let confirm =
            pressed(JourneyAction::Jump) || input.is_key_just_pressed(Key::Enter) || clicked;
        if !confirm {
            return None;
        }
        audio.push(AudioEvent::MenuNote(7));
        Some(match item {
            Item::Continue => Choice::Continue,
            Item::Begin => Choice::Begin,
            Item::Floors => {
                self.index = 0;
                Choice::OpenFloors
            }
            Item::Resume => Choice::Resume,
            Item::Settings => {
                self.index = 0;
                Choice::OpenSettings
            }
            Item::ToTitle => {
                self.index = 0;
                Choice::ToTitle
            }
            Item::Quit | Item::ToDesktop => Choice::Quit,
            Item::Workshop => {
                self.index = 0;
                Choice::Workshop
            }
            Item::Tuning => Choice::Tuning,
            Item::Benchmark => Choice::Benchmark,
            Item::ToWorkshop => {
                self.index = 0;
                Choice::ToWorkshop
            }
            Item::Fps if screen == Screen::Workshop => {
                self.adjust(item, 1);
                Choice::Changed
            }
            //? The settings are on the full screen (pages.rs).
            Item::Fullscreen
            | Item::Shake
            | Item::Fps
            | Item::BeatCue
            | Item::Counter
            | Item::Master
            | Item::Music
            | Item::Effects => return None,
            Item::GamepadXy => return None,
        })
    }

    //? Change a setting; false if the item has no value.
    pub(crate) fn adjust(&mut self, item: Item, delta: i32) -> bool {
        let step = |v: u8| (v as i32 + delta).clamp(0, 10) as u8;
        let s = &mut self.settings;
        match item {
            Item::Master => s.master = step(s.master),
            Item::Music => s.music = step(s.music),
            Item::Effects => s.effects = step(s.effects),
            Item::Fullscreen => s.fullscreen = !s.fullscreen,
            Item::Shake => s.shake = !s.shake,
            Item::Fps => s.fps = !s.fps,
            Item::BeatCue => s.beat_cue = !s.beat_cue,
            Item::Counter => s.counter = !s.counter,
            Item::GamepadXy => s.gamepad_xy = s.gamepad_xy.step(delta),
            _ => return false,
        }
        true
    }

    //? Draw a screen over the world. `camera` is the world position of the screen's top-left.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        screen: Screen,
        camera: Vec2,
        size: Vec2,
        alpha: f32,
        time: f32,
    ) {
        if screen == Screen::Title {
            match self.title_style {
                TitleStyle::Well => self.draw_title_well(ctx, font, camera, alpha, time),
                TitleStyle::Bell => self.draw_title_bell(ctx, font, camera, alpha, time),
            }
            return;
        }
        if let Screen::Pages { from } = screen {
            self.draw_pages(ctx, font, from, camera, time);
            return;
        }
        let dim = match screen {
            Screen::Title => 0.30,
            //* The tower stands behind the credits (art/tower.rs).
            Screen::End => 0.0,
            _ => 0.50,
        };
        ctx.draw_rect_layer(
            RenderLayer::Overlay,
            camera,
            size,
            [0.0, 0.0, 0.0, dim * alpha],
        );

        let l = self.layout(screen, size);
        //? The pause board comes down on its chains, runs a little past, and settles.
        if matches!(screen, Screen::Pause | Screen::Workshop | Screen::Results) {
            let t = time - self.let_down;
            let off = camera + Vec2::new(0.0, drop_at(t, l.board.0.y + l.board.1.y));
            let rows: Vec<_> = l.plates.iter().map(|(at, sz)| (off + *at, *sz)).collect();
            //? A switch on the board says how it stands, as on the settings page.
            let names: Vec<String> = self
                .items(screen)
                .iter()
                .map(|i| match self.label(*i) {
                    (name, Some(value)) => format!("{name} - {value}"),
                    (name, None) => name.to_string(),
                })
                .collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let slab = off + l.board.0;
            match screen {
                Screen::Pause => self.draw_pause(ctx, font, "PAUSED", slab, &rows, &names, time),
                Screen::Workshop => {
                    self.draw_pause(ctx, font, "WORKSHOP", slab, &rows, &names, time);
                }
                _ => self.draw_results(
                    ctx,
                    font,
                    slab,
                    &self.results,
                    &self.by_floor,
                    &rows,
                    &names,
                    time,
                ),
            }
            return;
        }
        if let Some(y) = l.title_band {
            let scale = 3.0;
            band(
                ctx,
                camera,
                size,
                y - 12.0,
                Font::height(scale) + 24.0,
                alpha,
            );
            self.logo.draw(
                ctx,
                camera + Vec2::new((size.x / 2.0).round(), y + Font::height(scale) / 2.0 - 4.0),
                (time, alpha),
                |_| 0.0,
                |_| 0.66,
            );
        }

        //? The board: an iron panel framed in bronze, hanging on two chains.
        let (board_at, board_size) = (camera + l.board.0, l.board.1);
        board(ctx, board_at, board_size, alpha);
        for cx in [10.0, board_size.x - 11.0] {
            let mut y = -l.board.0.y;
            while y < 0.0 {
                let c = if (y as i32).rem_euclid(3) == 0 {
                    CHAIN_DARK
                } else {
                    CHAIN
                };
                rect(ctx, board_at + Vec2::new(cx, y), Vec2::ONE, c, alpha);
                y += 1.0;
            }
        }
        if let Some((h, at)) = l.header {
            font.draw(ctx, h, camera + at, 2.0, TITLE_COLOUR, alpha);
        }
        for (line, at) in &l.lines {
            font.draw(ctx, line, camera + *at, 1.0, TEXT, alpha);
        }

        let items = self.items(screen);
        for (i, ((at, sz), item)) in l.plates.iter().zip(&items).enumerate() {
            let selected = i == self.index;
            let swing = if selected {
                ((time * 2.6).sin() * 1.2).round()
            } else {
                0.0
            };
            let at = camera + *at + Vec2::new(swing, 0.0);
            //? Each plate hangs from the one above on two short chains.
            if i > 0 {
                for cx in [6.0, l.plate_w - 7.0] {
                    for k in 0..(PLATE_GAP as i32) {
                        let c = if k % 2 == 0 { CHAIN } else { CHAIN_DARK };
                        rect(
                            ctx,
                            at + Vec2::new(cx, -PLATE_GAP + k as f32),
                            Vec2::ONE,
                            c,
                            alpha,
                        );
                    }
                }
            }
            plate(ctx, at, *sz, selected, alpha);
            let (label, value) = self.label(*item);
            let text_y = at.y + ((sz.y - Font::height(1.0)) / 2.0).round();
            let colour = if selected { TEXT_LIT } else { TEXT };
            font.draw(
                ctx,
                label,
                Vec2::new(at.x + PLATE_PAD, text_y),
                1.0,
                colour,
                alpha,
            );
            if let Some(v) = value {
                let vw = Font::width(&v, 1.0);
                font.draw(
                    ctx,
                    &v,
                    Vec2::new(at.x + sz.x - PLATE_PAD - vw, text_y),
                    1.0,
                    colour,
                    alpha,
                );
            }
            if selected {
                //? The tuner's hum marks the chosen plate.
                let hum = 0.6 + 0.4 * (time * 3.1).sin();
                rect(
                    ctx,
                    Vec2::new(at.x + 4.0, text_y + 3.0),
                    Vec2::new(2.0, 2.0),
                    TUNER_BLUE,
                    alpha * hum,
                );
            }
        }

        //? Prompts under the board, for the device last used.
        let mut prompts: Vec<(Button, &str)> = vec![(Button::Confirm, "CHOOSE")];
        if !matches!(screen, Screen::Title | Screen::End) {
            prompts.push((Button::Back, "BACK"));
        }
        let widths: Vec<f32> = prompts
            .iter()
            .map(|(b, t)| button_width(*b, self.gamepad) + 4.0 + Font::width(t, 1.0))
            .collect();
        let total: f32 = widths.iter().sum::<f32>() + 14.0 * (prompts.len() as f32 - 1.0);
        let mut x = camera.x + ((size.x - total) / 2.0).round();
        let y = board_at.y + board_size.y + 8.0;
        //? A dark strip under them, so they read over the bright bell too.
        rect(
            ctx,
            Vec2::new(x - 6.0, y - 3.0),
            Vec2::new(total + 12.0, 17.0),
            BOARD,
            alpha * 0.9,
        );
        for ((b, t), w) in prompts.iter().zip(widths) {
            let bw = draw_button(ctx, font, Vec2::new(x, y), *b, self.gamepad, alpha);
            font.draw(ctx, t, Vec2::new(x + bw + 4.0, y + 2.0), 1.0, TEXT, alpha);
            x += w + 14.0;
        }
    }
}

impl Menus {
    //? The prompt for choosing, at `at` (world pixels).
    fn choose_prompt(&self, ctx: &mut Context<JourneyAction>, font: &Font, at: Vec2, alpha: f32) {
        let bw = draw_button(ctx, font, at, Button::Confirm, self.gamepad, alpha);
        font.draw(
            ctx,
            "CHOOSE",
            at + Vec2::new(bw + 4.0, 2.0),
            1.0,
            TEXT,
            alpha,
        );
    }

    //? Text cast in bronze: a dark edge below and right, the face on top.
    fn cast(
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        text: &str,
        at: Vec2,
        scale: f32,
        colour: Rgb,
        alpha: f32,
    ) {
        let edge = (scale / 2.0).max(1.0).round();
        font.draw(ctx, text, at + Vec2::splat(edge), scale, CAST_SHADOW, alpha);
        font.draw(ctx, text, at, scale, colour, alpha);
    }

    fn draw_title_well(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        camera: Vec2,
        alpha: f32,
        time: f32,
    ) {
        Self::cast(
            ctx,
            font,
            TITLE,
            camera + WELL_TITLE_AT,
            WELL_TITLE_SCALE,
            TITLE_COLOUR,
            alpha,
        );
        let items = self.items(Screen::Title);
        for (i, &item) in items.iter().enumerate() {
            let at = camera + Vec2::new(WELL_MENU_X, WELL_MENU_Y + i as f32 * WELL_MENU_STEP);
            let selected = i == self.index;
            let (colour, a) = if selected {
                (TEXT_LIT, alpha)
            } else {
                (TEXT, alpha * 0.75)
            };
            font.draw(ctx, self.label(item).0, at, 1.0, colour, a);
            if selected {
                //? The tuner's hum marks the chosen word.
                let hum = 0.6 + 0.4 * (time * 3.1).sin();
                rect(
                    ctx,
                    at + Vec2::new(-8.0, 2.0),
                    Vec2::new(3.0, 3.0),
                    TUNER_BLUE,
                    alpha * hum,
                );
            }
        }
        self.choose_prompt(
            ctx,
            font,
            camera + Vec2::new(WELL_MENU_X - 2.0, 340.0),
            alpha * 0.8,
        );
    }

    fn draw_title_bell(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        camera: Vec2,
        alpha: f32,
        time: f32,
    ) {
        //? Turn toward the chosen word.
        let dt = (time - self.last_draw.get()).clamp(0.0, 0.1);
        self.last_draw.set(time);
        let mut spin = self.spin.get();
        spin += (self.index as f32 - spin) * (1.0 - (-dt * 8.0).exp());
        self.spin.set(spin);

        //? A letter cast into the bell: lit like the bronze around it, fading round the side.
        let letter = |ctx: &mut Context<JourneyAction>,
                      ch: char,
                      at: Vec2,
                      phi: f32,
                      scale: f32,
                      bright: f32| {
            let facing = phi.cos();
            if facing < 0.15 {
                return;
            }
            let a = alpha * ((facing - 0.15) / 0.35).min(1.0);
            //? Lit like the bronze around it, but never so dark it cannot be read.
            let l = (bell_lit(phi.sin(), at.y) * 1.6).max(0.42) * bright;
            let face = mix(rgb(96, 62, 30), rgb(252, 228, 162), l.min(1.0));
            let s = ch.to_string();
            let edge = (scale / 2.0).max(1.0).round();
            //? Letters narrow as the bell turns them away.
            //? Whole-pixel widths keep the letters crisp.
            let sx = (scale * facing).round().max(1.0);
            let sc = Vec2::new(sx, scale);
            let at = at + Vec2::new(2.5 * (scale - sx), 0.0);
            font.draw_stretched(ctx, &s, camera + at + Vec2::splat(edge), sc, CAST_SHADOW, a);
            font.draw_stretched(ctx, &s, camera + at, sc, face, a);
        };

        //? The name, cast round the waist.
        let r = bell_half_width(BELL_TITLE_Y);
        let front = bell_ring_y(BELL_TITLE_Y, 0.0);
        self.logo.draw(
            ctx,
            camera + Vec2::new(BELL_CX, front - 3.0),
            (self.tune, alpha),
            |dx| bell_ring_y(BELL_TITLE_Y, dx / r) - front,
            |dx| (bell_lit(dx / r, front) * 1.2).max(0.46),
        );
        if crate::bare() {
            //? JOURNEY_BELL_SAYS=a/b casts lines round the bell where the menu goes, for
            //? pictures (tools/teaser/og.sh): the first between the rings under the name,
            //? the second round the sound bow.
            if let Some(says) = bell_says() {
                for (line, band_y) in says.split('/').zip(BELL_SAYS_Y) {
                    for (ch, at, phi) in Self::bell_glyphs(line, 0.0, BELL_MENU_SCALE, band_y) {
                        letter(ctx, ch, at, phi, BELL_MENU_SCALE, 1.0);
                    }
                }
            }
            return;
        }
        let items = self.items(Screen::Title);
        for (i, &item) in items.iter().enumerate() {
            let theta = (i as f32 - spin) * BELL_STEP;
            let selected = i == self.index;
            let bright = if selected { 1.25 } else { 0.8 };
            for (ch, at, phi) in
                Self::bell_glyphs(self.label(item).0, theta, BELL_MENU_SCALE, BELL_MENU_Y)
            {
                letter(ctx, ch, at, phi, BELL_MENU_SCALE, bright);
            }
            //? A cast diamond between words.
            for (ch, at, phi) in Self::bell_glyphs("-", theta + BELL_STEP / 2.0, 1.0, BELL_MENU_Y) {
                letter(ctx, ch, at, phi, 1.0, 0.7);
            }
        }
        //? The tuner's hum under the front of the bow.
        let hum = 0.6 + 0.4 * (time * 3.1).sin();
        let y = bell_ring_y(BELL_MENU_Y + 11.0, 0.0);
        rect(
            ctx,
            camera + Vec2::new(BELL_CX - 1.0, y),
            Vec2::new(3.0, 3.0),
            TUNER_BLUE,
            alpha * hum,
        );
        let w = button_width(Button::Confirm, self.gamepad) + 4.0 + Font::width("CHOOSE", 1.0);
        self.choose_prompt(
            ctx,
            font,
            camera + Vec2::new((BELL_CX - w / 2.0).round(), 338.0),
            alpha * 0.8,
        );
    }
}

//? JOURNEY_BELL_SAYS, read once.
fn bell_says() -> Option<&'static str> {
    static SAYS: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    SAYS.get_or_init(|| std::env::var("JOURNEY_BELL_SAYS").ok())
        .as_deref()
}

//? A boss's bar along the bottom of the screen: its name, then one plate for each blow it
//? can still take (lit) and each it has taken (dark, cracked).
#[allow(clippy::too_many_arguments)]
pub fn draw_boss_bar(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    camera: Vec2,
    size: Vec2,
    name: &str,
    left: u8,
    total: u8,
    alpha: f32,
) {
    let (w, h, gap) = (240.0, 7.0, 3.0);
    let x0 = camera.x + ((size.x - w) / 2.0).round();
    let y0 = camera.y + size.y - 22.0;
    let nw = Font::width(name, 1.0);
    font.draw(
        ctx,
        name,
        Vec2::new(camera.x + ((size.x - nw) / 2.0).round(), y0 - 11.0),
        1.0,
        TITLE_COLOUR,
        alpha,
    );
    rect(
        ctx,
        Vec2::new(x0 - 2.0, y0 - 2.0),
        Vec2::new(w + 4.0, h + 4.0),
        BOARD,
        alpha * 0.85,
    );
    let seg = ((w - gap * (total as f32 - 1.0)) / total as f32).floor();
    for i in 0..total {
        let at = Vec2::new(x0 + i as f32 * (seg + gap), y0);
        if i < left {
            rect(ctx, at, Vec2::new(seg, h), PLATE_LIT, alpha);
            rect(ctx, at, Vec2::new(seg, 1.0), PLATE_TOP, alpha);
            rect(
                ctx,
                at + Vec2::new(0.0, h - 1.0),
                Vec2::new(seg, 1.0),
                PLATE_BOTTOM,
                alpha,
            );
        } else {
            rect(ctx, at, Vec2::new(seg, h), PLATE_BOTTOM, alpha);
            //? A crack across the spent plate.
            for k in 0..(h as i32) {
                let x =
                    (seg * 0.5 + (k as f32 - h / 2.0) * 1.5 + if k % 2 == 0 { 1.0 } else { -1.0 })
                        .round();
                rect(ctx, at + Vec2::new(x, k as f32), Vec2::ONE, FRAME, alpha);
            }
        }
    }
}

pub(crate) const GREAVE_ICON: [&[u8; 14]; 14] = [
    b"....BHH.......",
    b"...BBBHH......",
    b"...BBBBB......",
    b"....bbb.......",
    b"...SSSWW......",
    b"...SSSWW......",
    b"...SSSWW......",
    b"...SSSWW......",
    b"....SSWW......",
    b"....SSW.......",
    b"....BBH.......",
    b"....SSWW......",
    b"...SSSSSWW....",
    b"...SSSSSSSSS..",
];
pub(crate) const HOOK_ICON: [&[u8; 14]; 14] = [
    b".....WWW......",
    b"....S...W.....",
    b"....S...W.....",
    b".....SSW......",
    b"......SW......",
    b"......SW......",
    b"......SW......",
    b"......SW......",
    b"..W...SW......",
    b"..WW..SW......",
    b"..SW..SW......",
    b"..SSW.SW......",
    b"...SSSSW......",
    b"....SSS.......",
];

pub(crate) const NOTE_ICON: [&[u8; 14]; 14] = [
    b"..............",
    b"..T.......T...",
    b".T..SW.SW..T..",
    b"T...SW.SW...T.",
    b"T.T.SW.SW.T.T.",
    b"T.T.SW.SW.T.T.",
    b"T.T.SWWSW.T.T.",
    b"T....SWW....T.",
    b".T....SW...T..",
    b"..T...SW..T...",
    b"......SW......",
    b"......SW......",
    b"......SW......",
    b"..............",
];

//? A move on the HUD: its kit on a plate, `at` its bottom left corner. Out of uses, the kit
//? goes dark and fills with colour from the bottom as it comes back; a flash when it is.
//? A move with several uses shows a pip for each under the kit. Returns its width.
pub fn draw_move_icon(
    ctx: &mut Context<JourneyAction>,
    at: Vec2,
    mv: crate::player::Move,
    charges: &crate::player::Charges,
) -> f32 {
    const SIDE: f32 = 20.0;
    let art = match mv {
        crate::player::Move::Hook => &HOOK_ICON,
        crate::player::Move::Note => &NOTE_ICON,
        _ => &GREAVE_ICON,
    };
    let pips = charges.max > 1;
    let top = at - Vec2::new(0.0, SIDE + 5.0);
    let usable = charges.ready > 0;
    let edge = if usable { PLATE_TOP } else { FRAME };
    rect(
        ctx,
        top,
        Vec2::splat(SIDE),
        edge,
        if usable { 1.0 } else { 0.6 },
    );
    rect(ctx, top + Vec2::ONE, Vec2::splat(SIDE - 2.0), BOARD, 1.0);

    let flash = (1.0 - charges.since_ready as f32 / 14.0).max(0.0);
    let filled = if usable { 1.0 } else { charges.progress() };
    for (y, row) in art.iter().enumerate() {
        let lit = (art.len() - y) as f32 <= filled * art.len() as f32;
        for (x, cell) in row.iter().enumerate() {
            let col = match cell {
                b'H' => TEXT_LIT,
                b'B' => TITLE_COLOUR,
                b'b' => FRAME,
                b'W' => rgb(204, 216, 236),
                b'S' => rgb(120, 130, 156),
                b'T' => TUNER_BLUE,
                _ => continue,
            };
            let col = if usable {
                crate::art::canvas::mix(col, rgb(255, 255, 255), flash * 0.8)
            } else {
                crate::art::canvas::scale(col, if lit { 0.6 } else { 0.22 })
            };
            rect(
                ctx,
                top + Vec2::new(3.0 + x as f32, 3.0 + y as f32),
                Vec2::ONE,
                col,
                1.0,
            );
        }
    }
    if pips {
        let n = charges.max as f32;
        let w = ((SIDE - (n - 1.0) * 2.0) / n).floor();
        for i in 0..charges.max {
            let p = top + Vec2::new(i as f32 * (w + 2.0) + 0.0, SIDE + 2.0);
            rect(ctx, p, Vec2::new(w, 3.0), BOARD, 1.0);
            let fill = match i.cmp(&charges.ready) {
                std::cmp::Ordering::Less => 1.0,
                std::cmp::Ordering::Equal => charges.progress(),
                std::cmp::Ordering::Greater => 0.0,
            };
            let col = if i < charges.ready { TUNER_BLUE } else { CHAIN };
            rect(ctx, p, Vec2::new((w * fill).floor(), 3.0), col, 1.0);
        }
    }
    SIDE
}

//? The points she has to spend, beside the moves: a fork on a plate and how many. `since` is
//? how long ago the last one came: the plate flashes and a +1 rises off it.
pub fn draw_points(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    at: Vec2,
    points: u8,
    since: Option<f32>,
) {
    const SIDE: f32 = 20.0;
    let top = at - Vec2::new(0.0, SIDE + 5.0);
    rect(ctx, top, Vec2::splat(SIDE), PLATE_TOP, 1.0);
    rect(ctx, top + Vec2::ONE, Vec2::splat(SIDE - 2.0), BOARD, 1.0);
    if let Some(t) = since {
        let flash = (1.0 - t / 0.5).max(0.0);
        let inner = Vec2::splat(SIDE - 2.0);
        rect(ctx, top + Vec2::ONE, inner, TUNER_BLUE, flash * 0.8);
        let a = (t / 0.1).min(1.0) * ((POINT_SECONDS - t) / 0.5).clamp(0.0, 1.0);
        let rise = 14.0 * (1.0 - (1.0 - (t / 0.5).min(1.0)).powi(2));
        let p = top + Vec2::new(0.0, -6.0 - rise).round();
        font.draw(ctx, "+1", p, 2.0, TEXT_LIT, a);
    }
    crate::pages::draw_fork(ctx, top + Vec2::new(6.0, 1.0));
    let words = top + Vec2::new(SIDE + 4.0, 7.0);
    font.draw(ctx, &points.to_string(), words, 1.0, TEXT_LIT, 1.0);
}

//? How long the +1 is seen.
pub const POINT_SECONDS: f32 = 2.0;

//? What to do with a point, under its name: hold this. `held` fills the line under it.
pub fn draw_hold(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    middle: Vec2,
    gamepad: bool,
    held: f32,
    alpha: f32,
) {
    let (before, after) = ("HOLD", "TO OPEN THE SKILL PAGE");
    let key = button_width(Button::Pages, gamepad);
    let wide = Font::width(before, 1.0) + key + Font::width(after, 1.0) + 10.0;
    let at = (middle - Vec2::new(wide / 2.0, 0.0)).round();
    let ground = Vec2::new(wide + 12.0, 19.0);
    rect(ctx, at - Vec2::new(6.0, 4.0), ground, BOARD, alpha * 0.75);
    let down = Vec2::new(0.0, 2.0);
    font.draw(ctx, before, at + down, 1.0, TEXT, alpha);
    let x = at + Vec2::new(Font::width(before, 1.0) + 5.0, 0.0);
    draw_button(ctx, font, x, Button::Pages, gamepad, alpha);
    let line = x + Vec2::new(0.0, 12.0);
    rect(
        ctx,
        line,
        Vec2::new((key * held).round(), 2.0),
        TUNER_BLUE,
        alpha,
    );
    let x = x + Vec2::new(key + 5.0, 0.0);
    font.draw(ctx, after, x + down, 1.0, TEXT, alpha);
}

//? Blows answered and deaths on this descent, ending at `at` (bottom right): her fork
//? and a skull, each with its number. Quiet: it is there to look at, not to read in a fight.
//? Frames per second, its right edge at `top_right`, in the corner of every screen.
pub fn draw_fps(ctx: &mut Context<JourneyAction>, font: &Font, top_right: Vec2, fps: f32) {
    let text = format!("{:.0} FPS", fps);
    let at = Vec2::new(top_right.x - Font::width(&text, 1.0), top_right.y);
    font.draw(ctx, &text, at, 1.0, TITLE_COLOUR, 0.75);
}

pub fn draw_tally(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    at: Vec2,
    tally: &crate::save::Tally,
) {
    const FORK: [&[u8]; 7] = [
        b"#...#", b"#...#", b"#...#", b".###.", b"..#..", b"..#..", b"..#..",
    ];
    const SKULL: [&[u8]; 7] = [
        b".#####.", b"#######", b"#..#..#", b"#..#..#", b"###.###", b".#####.", b".#.#.#.",
    ];
    let mut x = at.x;
    for (icon, n, colour) in [
        (&SKULL, tally.deaths, TITLE_COLOUR),
        (&FORK, tally.parries, TUNER_BLUE),
    ] {
        let text = n.to_string();
        x -= Font::width(&text, 1.0);
        font.draw(ctx, &text, Vec2::new(x, at.y - 7.0), 1.0, colour, 0.75);
        x -= icon[0].len() as f32 + 4.0;
        for (dy, row) in icon.iter().enumerate() {
            for (dx, cell) in row.iter().enumerate() {
                if *cell == b'#' {
                    let p = Vec2::new(x + dx as f32, at.y - 7.0 + dy as f32);
                    rect(ctx, p, Vec2::ONE, colour, 0.75);
                }
            }
        }
        x -= 10.0;
    }
}

//? A control, shown as a keycap or a gamepad button depending on the last device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Confirm,
    Back,
    Change,
    //? The page before and the page after, on the full screen.
    PageBack,
    PageOn,
    Grapple,
    Dash,
    DownStrike,
    //? Opens the full screen.
    Pages,
    Note,
}

impl Button {
    //? Its key on the keyboard.
    fn key(self) -> &'static str {
        match self {
            Button::Confirm => "ENTER",
            Button::Back => "ESC",
            Button::Change => "< >",
            Button::PageBack => "Q",
            Button::PageOn => "E",
            Button::Grapple => "ALT",
            Button::Dash => "SHIFT",
            Button::DownStrike => "S + CLICK",
            Button::Pages => "TAB",
            Button::Note => "E",
        }
    }
}

//? One piece of a gamepad prompt.
#[derive(Clone, Copy)]
enum PadPart {
    //? A, B, X or Y in its colour.
    Face(&'static str),
    Trigger(&'static str),
    //? The d-pad with these arms lit: left, right, down.
    Pad(bool, bool, bool),
    Plus,
}

impl PadPart {
    fn width(self) -> f32 {
        match self {
            Self::Face(_) | Self::Pad(..) => 13.0,
            Self::Trigger(t) => Font::width(t, 1.0) + 6.0,
            Self::Plus => 9.0,
        }
    }
}

fn pad_parts(b: Button) -> &'static [PadPart] {
    match b {
        Button::Confirm => &[PadPart::Face("A")],
        Button::Back => &[PadPart::Face("B")],
        Button::Change => &[PadPart::Pad(true, true, false)],
        Button::PageBack => &[PadPart::Trigger("LB")],
        Button::PageOn | Button::Grapple => &[PadPart::Trigger("RB")],
        Button::Dash => &[PadPart::Trigger("RT")],
        Button::Pages => &[PadPart::Trigger("VIEW")],
        Button::Note => &[PadPart::Face("Y")],
        Button::DownStrike => &[
            PadPart::Pad(false, false, true),
            PadPart::Plus,
            PadPart::Face("X"),
        ],
    }
}

pub fn button_width(b: Button, gamepad: bool) -> f32 {
    if gamepad {
        pad_parts(b).iter().map(|p| p.width()).sum()
    } else {
        Font::width(b.key(), 1.0) + 6.0
    }
}

fn keycap(ctx: &mut Context<JourneyAction>, font: &Font, at: Vec2, label: &str, alpha: f32) {
    let w = Font::width(label, 1.0) + 6.0;
    rect(ctx, at, Vec2::new(w, 11.0), TEXT, alpha);
    let inner = Vec2::new(w - 2.0, 9.0);
    rect(ctx, at + Vec2::ONE, inner, BOARD, alpha);
    font.draw(ctx, label, at + Vec2::new(3.0, 2.0), 1.0, TEXT_LIT, alpha);
}

//? Draw a keycap (keyboard) or the pad's own buttons (gamepad). Returns its width. Text
//? beside it sits two pixels below `at`; round buttons stand a pixel proud above and below.
pub fn draw_button(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    at: Vec2,
    b: Button,
    gamepad: bool,
    alpha: f32,
) -> f32 {
    if !gamepad {
        keycap(ctx, font, at, b.key(), alpha);
        return button_width(b, false);
    }
    let mut x = at.x;
    for part in pad_parts(b) {
        let here = Vec2::new(x, at.y);
        let mid = here + Vec2::new(6.0, 5.0);
        match *part {
            //? A dark button ringed in its colour, the letter pale on it: the font's dark
            //? outline melts into the face, so the letter stays clean.
            PadPart::Face(letter) => {
                let colour = match letter {
                    "A" => rgb(112, 196, 92),
                    "B" => rgb(226, 88, 72),
                    "X" => rgb(92, 152, 236),
                    _ => rgb(236, 190, 72),
                };
                for y in -6..=6i32 {
                    for x in -6..=6i32 {
                        let d = ((x * x + y * y) as f32).sqrt();
                        if d <= 6.4 {
                            let col = if d > 5.2 { colour } else { rgb(16, 15, 20) };
                            rect(
                                ctx,
                                mid + Vec2::new(x as f32, y as f32),
                                Vec2::ONE,
                                col,
                                alpha,
                            );
                        }
                    }
                }
                let pale = mix(colour, rgb(255, 255, 255), 0.65);
                font.draw(ctx, letter, here + Vec2::new(4.0, 2.0), 1.0, pale, alpha);
            }
            PadPart::Trigger(t) => keycap(ctx, font, here, t, alpha),
            PadPart::Pad(left, right, down) => {
                //? A dark outline, the cross, then the arms to press.
                for (grow, col) in [(1.0, rgb(16, 15, 20)), (0.0, rgb(122, 116, 122))] {
                    let (long, wide) = (5.0 + grow, 1.0 + grow);
                    for half in [Vec2::new(long, wide), Vec2::new(wide, long)] {
                        rect(ctx, mid - half, half * 2.0 + Vec2::ONE, col, alpha);
                    }
                }
                let arm = Vec2::new(4.0, 3.0);
                if left {
                    rect(ctx, mid + Vec2::new(-5.0, -1.0), arm, TEXT_LIT, alpha);
                }
                if right {
                    rect(ctx, mid + Vec2::new(2.0, -1.0), arm, TEXT_LIT, alpha);
                }
                if down {
                    let arm = Vec2::new(3.0, 4.0);
                    rect(ctx, mid + Vec2::new(-1.0, 2.0), arm, TEXT_LIT, alpha);
                }
            }
            PadPart::Plus => {
                let c = here + Vec2::new(4.0, 5.0);
                rect(
                    ctx,
                    c - Vec2::new(2.0, 0.0),
                    Vec2::new(5.0, 1.0),
                    TEXT_LIT,
                    alpha,
                );
                rect(
                    ctx,
                    c - Vec2::new(0.0, 2.0),
                    Vec2::new(1.0, 5.0),
                    TEXT_LIT,
                    alpha,
                );
            }
        }
        x += part.width();
    }
    button_width(b, true)
}

const PAUSE_DROP: f32 = 0.5;

//? How far above its place the board still is, `t` seconds after it was let go: down fast,
//? a little too far, and back up against the chains.
fn drop_at(t: f32, far: f32) -> f32 {
    let k = (t / PAUSE_DROP).clamp(0.0, 1.0) - 1.0;
    const PAST: f32 = 1.1;
    let down = 1.0 + (PAST + 1.0) * k.powi(3) + PAST * k.powi(2);
    ((down - 1.0) * far).round()
}

//? Plates are bells: walking down the menu walks down the scale.
fn scale_step(index: usize) -> u8 {
    (5 - (index % 6)) as u8
}

pub(crate) fn rect(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, c: Rgb, alpha: f32) {
    ctx.draw_rect_layer(RenderLayer::Debug, at, size, linear(c, alpha));
}

//? A dark band across the screen, ruled in bronze, with a diamond at the middle of each rule.
fn band(ctx: &mut Context<JourneyAction>, camera: Vec2, size: Vec2, y: f32, h: f32, alpha: f32) {
    rect(
        ctx,
        camera + Vec2::new(0.0, y),
        Vec2::new(size.x, h),
        BOARD,
        alpha * 0.78,
    );
    for ry in [y, y + h - 1.0] {
        rect(
            ctx,
            camera + Vec2::new(0.0, ry),
            Vec2::new(size.x, 1.0),
            FRAME,
            alpha,
        );
        let mid = camera + Vec2::new((size.x / 2.0).round(), ry);
        for (dx, dy) in [(0.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)] {
            rect(ctx, mid + Vec2::new(dx, dy), Vec2::ONE, RIVET, alpha);
        }
    }
}

//? The iron board behind the plates: dark, framed in bronze, brackets at the corners.
fn board(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, alpha: f32) {
    rect(
        ctx,
        at + Vec2::new(3.0, 3.0),
        size,
        rgb(0, 0, 0),
        alpha * 0.45,
    );
    rect(ctx, at, size, BOARD, alpha * 0.92);
    rect(ctx, at, Vec2::new(size.x, 2.0), FRAME, alpha);
    rect(ctx, at, Vec2::new(size.x, 1.0), PLATE_TOP, alpha);
    rect(
        ctx,
        at + Vec2::new(0.0, size.y - 2.0),
        Vec2::new(size.x, 2.0),
        FRAME,
        alpha,
    );
    rect(ctx, at, Vec2::new(2.0, size.y), FRAME, alpha);
    rect(
        ctx,
        at + Vec2::new(size.x - 2.0, 0.0),
        Vec2::new(2.0, size.y),
        FRAME,
        alpha,
    );
    for (x, y, sx, sy) in [
        (0.0, 0.0, 1.0, 1.0),
        (size.x - 1.0, 0.0, -1.0, 1.0),
        (0.0, size.y - 1.0, 1.0, -1.0),
        (size.x - 1.0, size.y - 1.0, -1.0, -1.0),
    ] {
        for k in 0..6 {
            rect(
                ctx,
                at + Vec2::new(x + sx * k as f32, y),
                Vec2::ONE,
                RIVET,
                alpha,
            );
            rect(
                ctx,
                at + Vec2::new(x, y + sy * k as f32),
                Vec2::ONE,
                RIVET,
                alpha,
            );
        }
    }
}

//? A cast bronze plate: lit top edge, dark bottom, rivets in the corners.
pub(crate) fn plate(
    ctx: &mut Context<JourneyAction>,
    at: Vec2,
    size: Vec2,
    selected: bool,
    alpha: f32,
) {
    rect(
        ctx,
        at,
        size,
        if selected { PLATE_LIT } else { PLATE },
        alpha,
    );
    rect(ctx, at, Vec2::new(size.x, 1.0), PLATE_TOP, alpha);
    rect(
        ctx,
        at + Vec2::new(0.0, size.y - 1.0),
        Vec2::new(size.x, 1.0),
        PLATE_BOTTOM,
        alpha,
    );
    rect(ctx, at, Vec2::new(1.0, size.y), PLATE_BOTTOM, alpha);
    rect(
        ctx,
        at + Vec2::new(size.x - 1.0, 0.0),
        Vec2::new(1.0, size.y),
        PLATE_BOTTOM,
        alpha,
    );
    for (x, y) in [
        (3.0, 3.0),
        (size.x - 4.0, 3.0),
        (3.0, size.y - 4.0),
        (size.x - 4.0, size.y - 4.0),
    ] {
        rect(ctx, at + Vec2::new(x, y), Vec2::ONE, RIVET, alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_list_the_right_plates() {
        let mut menus = Menus::new(false);
        let title = menus.items(Screen::Title);
        assert_eq!(title[0], Item::Begin);
        assert!(!title.contains(&Item::Workshop));
        assert!(!title.contains(&Item::Floors));
        menus.finished = 1;
        assert!(menus.items(Screen::Title).contains(&Item::Floors));
        assert!(
            Menus::new(true)
                .items(Screen::Title)
                .contains(&Item::Workshop)
        );
        assert_eq!(menus.items(Screen::Pause)[0], Item::Resume);
        assert_eq!(
            menus.items(Screen::Workshop)[..2],
            [Item::Tuning, Item::Benchmark]
        );
        assert_eq!(menus.items(Screen::End), vec![Item::ToTitle]);
    }

    #[test]
    fn floors_open_one_past_the_last_finished() {
        let mut menus = Menus::new(false);
        menus.finished = 1;
        assert!(menus.reached(0) && menus.reached(1) && !menus.reached(2));
    }

    #[test]
    fn the_pause_board_starts_out_of_sight_and_ends_in_its_place() {
        let l = Menus::new(false).layout(Screen::Pause, Vec2::new(640.0, 360.0));
        let far = l.board.0.y + l.board.1.y;
        assert_eq!(drop_at(0.0, far), -far);
        assert_eq!(drop_at(PAUSE_DROP, far), 0.0);
        assert_eq!(drop_at(60.0, far), 0.0);
        let last = l.plates.last().unwrap();
        assert!(last.0.y + last.1.y < far);
    }

    #[test]
    fn boards_fit_the_screen_and_plates_do_not_overlap() {
        let mut menus = Menus::new(true);
        menus.finished = 1;
        let size = Vec2::new(640.0, 360.0);
        //? The title has no board: its words are checked to sit on the screen.
        for (at, sz) in menus.layout(Screen::Title, size).plates {
            if sz.x > 0.0 {
                assert!(
                    at.x >= 0.0 && at.y >= 0.0 && at.x + sz.x <= size.x && at.y + sz.y <= size.y
                );
            }
        }
        for screen in [Screen::Pause, Screen::End, Screen::Workshop] {
            let l = menus.layout(screen, size);
            for w in l.plates.windows(2) {
                assert!(w[1].0.y >= w[0].0.y + w[0].1.y, "{screen:?}");
            }
            let bottom = l.board.0.y + l.board.1.y;
            assert!(bottom + 20.0 <= size.y, "{screen:?} board bottom {bottom}");
        }
    }

    #[test]
    fn settings_stay_in_range() {
        let mut menus = Menus::new(false);
        for _ in 0..20 {
            menus.adjust(Item::Master, 1);
        }
        assert_eq!(menus.settings.master, 10);
        for _ in 0..20 {
            menus.adjust(Item::Effects, -1);
        }
        assert_eq!(menus.settings.effects, 0);
        assert!(!menus.adjust(Item::Begin, 1));
    }

    #[test]
    fn the_stick_steps_once_then_repeats_and_must_be_let_go_after_play() {
        let mut m = Menus::new(false);
        assert_eq!(m.stick_step(0.9, 0.3, 0.016), (1, 0));
        assert_eq!(m.stick_step(0.9, 0.3, 0.016), (0, 0));
        assert_eq!(m.stick_step(0.9, 0.3, STICK_FIRST_REPEAT), (1, 0));
        assert_eq!(m.stick_step(0.2, 0.0, 0.016), (0, 0));
        assert_eq!(m.stick_step(0.1, -0.8, 0.016), (0, -1));
        m.ignore_held_stick();
        assert_eq!(m.stick_step(1.0, 0.0, 5.0), (0, 0));
        assert_eq!(m.stick_step(0.0, 0.0, 0.016), (0, 0));
        assert_eq!(m.stick_step(1.0, 0.0, 0.016), (1, 0));
    }
}
