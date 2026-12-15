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
use crate::art::canvas::{Rgb, linear, rgb};
use crate::art::font::Font;
use crate::audio::AudioEvent;
use crate::input::JourneyAction;
use engine::{Context, Key, MouseBinding, RenderLayer, Vec2};

const TITLE: &str = "STRIKE NOTE";
const PLATE_H: f32 = 15.0;
const PLATE_GAP: f32 = 6.0;
const PLATE_PAD: f32 = 10.0;
const BOARD_PAD: f32 = 12.0;
const LINE_H: f32 = 13.0;

const TEXT: Rgb = rgb(198, 154, 94);
const TEXT_DIM: Rgb = rgb(110, 84, 54);
const TEXT_LIT: Rgb = rgb(252, 228, 162);
const TITLE_COLOUR: Rgb = rgb(226, 176, 102);
const PLATE: Rgb = rgb(66, 45, 27);
const PLATE_LIT: Rgb = rgb(96, 66, 37);
const PLATE_TOP: Rgb = rgb(168, 118, 62);
const PLATE_BOTTOM: Rgb = rgb(30, 20, 13);
const RIVET: Rgb = rgb(226, 176, 102);
const CHAIN: Rgb = rgb(120, 120, 132);
const CHAIN_DARK: Rgb = rgb(58, 58, 66);
const TUNER_BLUE: Rgb = rgb(158, 204, 255);
const BOARD: Rgb = rgb(20, 18, 22);
const FRAME: Rgb = rgb(110, 76, 42);

//? The floors in order (LEVELS.md). Only finished floors can be chosen.
pub const FLOOR_NAMES: [&str; 6] = [
    "THE BELL TOWER",
    "THE TUNING HALL",
    "THE CHAIN SHAFTS",
    "THE FURNACES",
    "THE CASTING FLOOR",
    "THE PIT",
];

const CREDITS: [&str; 2] = ["A GAME BY UJJWAL VIVEK", "BUILT ON THE JOURNEY ENGINE"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Pause,
    Settings { from_pause: bool },
    //? Finished floors, to play again.
    Floors,
    //? After the last floor there is: credits over the tower.
    End,
    //? Developer tools (dev mode only).
    Workshop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Begin,
    Floors,
    Floor(u8),
    Resume,
    Settings,
    ToTitle,
    Quit,
    Workshop,
    Editor,
    Benchmark,
    EngineOptions,
    Synth,
    DebugPanels,
    Master,
    Effects,
    Fullscreen,
    Shake,
    BeatCue,
    Back,
}

//? What the player chose; the game acts on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Begin,
    OpenFloors,
    StartFloor(u8),
    Resume,
    OpenSettings,
    ToTitle,
    Quit,
    Workshop,
    OpenEditor,
    Benchmark,
    EngineOptions,
    Synth,
    ToggleDebug,
    Back,
    //? A setting changed; apply and save them.
    Changed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    //* 0..=10
    pub master: u8,
    pub effects: u8,
    pub fullscreen: bool,
    pub shake: bool,
    //* Accessibility: a visual pulse on every beat during a fight.
    pub beat_cue: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master: 8,
            effects: 10,
            fullscreen: true,
            shake: true,
            beat_cue: false,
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
    //? Shown on the Workshop's toggle; the game owns the real flag.
    pub debug_panels: bool,
    //? How many floors are finished (saved); unlocks the floors list.
    pub finished: u8,
    //? The last device used was a gamepad: prompts show its buttons.
    pub gamepad: bool,
}

impl Menus {
    pub fn new(dev: bool) -> Self {
        Self {
            index: 0,
            settings: Settings::default(),
            dev,
            debug_panels: dev,
            finished: 0,
            gamepad: false,
        }
    }

    pub fn set_dev(&mut self, dev: bool) {
        self.dev = dev;
    }

    fn items(&self, screen: Screen) -> Vec<Item> {
        let native = cfg!(not(target_arch = "wasm32"));
        let mut items = match screen {
            Screen::Title => {
                let mut v = vec![Item::Begin];
                if self.finished > 0 {
                    v.push(Item::Floors);
                }
                v.push(Item::Settings);
                v
            }
            Screen::Pause => vec![Item::Resume, Item::Settings, Item::ToTitle],
            Screen::Floors => {
                let mut v: Vec<Item> = (0..FLOOR_NAMES.len() as u8).map(Item::Floor).collect();
                v.push(Item::Back);
                return v;
            }
            Screen::End => return vec![Item::ToTitle],
            Screen::Workshop => {
                let mut v = vec![Item::Editor, Item::Benchmark, Item::EngineOptions];
                if !native {
                    v.push(Item::Synth);
                }
                v.extend([Item::DebugPanels, Item::Back]);
                return v;
            }
            Screen::Settings { .. } => {
                let mut v = vec![Item::Master, Item::Effects];
                if native {
                    v.push(Item::Fullscreen);
                }
                v.extend([Item::Shake, Item::BeatCue, Item::Back]);
                return v;
            }
        };
        if native {
            items.push(Item::Quit);
        }
        if self.dev && screen == Screen::Title {
            items.push(Item::Workshop);
        }
        items
    }

    fn label(&self, item: Item) -> (&'static str, Option<String>) {
        let on = |b: bool| Some(if b { "ON" } else { "OFF" }.to_string());
        match item {
            Item::Begin => ("BEGIN", None),
            Item::Floors => ("FLOORS", None),
            Item::Floor(n) if n < self.finished => (FLOOR_NAMES[n as usize], None),
            Item::Floor(_) => ("- - - - -", None),
            Item::Resume => ("RESUME", None),
            Item::Settings => ("SETTINGS", None),
            Item::ToTitle => ("TO THE TITLE", None),
            Item::Quit => ("QUIT", None),
            Item::Workshop => ("WORKSHOP", None),
            Item::Editor => ("LEVEL EDITOR", None),
            Item::Benchmark => ("BENCHMARK", None),
            Item::EngineOptions => ("ENGINE OPTIONS", None),
            Item::Synth => ("SYNTHESIZER", None),
            Item::DebugPanels => ("DEBUG PANELS", on(self.debug_panels)),
            Item::Master => ("VOLUME", Some(self.settings.master.to_string())),
            Item::Effects => ("EFFECTS", Some(self.settings.effects.to_string())),
            Item::Fullscreen => ("FULLSCREEN", on(self.settings.fullscreen)),
            Item::Shake => ("SCREEN SHAKE", on(self.settings.shake)),
            Item::BeatCue => ("BEAT CUE", on(self.settings.beat_cue)),
            Item::Back => ("BACK", None),
        }
    }

    fn header(screen: Screen) -> Option<&'static str> {
        match screen {
            Screen::Title | Screen::End => None,
            Screen::Pause => Some("PAUSED"),
            Screen::Settings { .. } => Some("SETTINGS"),
            Screen::Floors => Some("FLOORS"),
            Screen::Workshop => Some("WORKSHOP"),
        }
    }

    fn layout(&self, screen: Screen, size: Vec2) -> Layout {
        let items = self.items(screen);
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

        let banded = matches!(screen, Screen::Title | Screen::End);
        let board_top = if banded {
            104.0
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

    //? Read menu input for this frame. Sounds go to `audio`.
    pub fn input(
        &mut self,
        screen: Screen,
        ctx: &Context<JourneyAction>,
        size: Vec2,
        audio: &mut Vec<AudioEvent>,
    ) -> Option<Choice> {
        let items = self.items(screen);
        if self.index >= items.len() {
            self.index = 0;
        }
        let input = &ctx.input;
        let pressed = |a: JourneyAction| input.is_action_just_pressed(a);
        let n = items.len();

        //? The mouse: hovering picks a plate, clicking chooses it.
        let layout = self.layout(screen, size);
        let hovered = input.cursor().and_then(|c| {
            layout.plates.iter().position(|(at, sz)| {
                c.x >= at.x && c.x < at.x + sz.x && c.y >= at.y && c.y < at.y + sz.y
            })
        });
        if input.cursor_moved()
            && let Some(h) = hovered
            && h != self.index
        {
            self.index = h;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
        }
        let clicked = hovered.is_some() && input.is_mouse_just_pressed(MouseBinding::Left);

        if pressed(JourneyAction::MoveUp) {
            self.index = (self.index + n - 1) % n;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
        }
        if pressed(JourneyAction::MoveDown) {
            self.index = (self.index + 1) % n;
            audio.push(AudioEvent::MenuNote(scale_step(self.index)));
        }
        let item = items[self.index];

        //? Left and right change a value; on a value plate a click on its left half lowers it.
        let mut delta = if pressed(JourneyAction::MoveLeft) {
            -1
        } else if pressed(JourneyAction::MoveRight) {
            1
        } else {
            0
        };
        if clicked && matches!(item, Item::Master | Item::Effects) {
            let (at, sz) = layout.plates[self.index];
            let left = input.cursor().is_some_and(|c| c.x < at.x + sz.x / 2.0);
            delta = if left { -1 } else { 1 };
        }
        if delta != 0 && self.adjust(item, delta) {
            let level = match item {
                Item::Master => self.settings.master,
                Item::Effects => self.settings.effects,
                _ => 5,
            };
            audio.push(AudioEvent::MenuNote((level as usize * 7 / 10) as u8));
            return Some(Choice::Changed);
        }

        let back = input.is_key_just_pressed(Key::Escape)
            || pressed(JourneyAction::Block)
            || input.is_gamepad_start_just_pressed() && screen == Screen::Pause;
        if back && !matches!(screen, Screen::Title | Screen::End) {
            audio.push(AudioEvent::MenuNote(0));
            return Some(Choice::Back);
        }

        let confirm =
            pressed(JourneyAction::Jump) || input.is_key_just_pressed(Key::Enter) || clicked;
        if !confirm {
            return None;
        }
        if let Item::Floor(n) = item
            && n >= self.finished
        {
            //? A floor not reached yet: a dull low note, nothing else.
            audio.push(AudioEvent::MenuNote(0));
            return None;
        }
        audio.push(AudioEvent::MenuNote(7));
        Some(match item {
            Item::Begin => Choice::Begin,
            Item::Floors => {
                self.index = 0;
                Choice::OpenFloors
            }
            Item::Floor(n) => Choice::StartFloor(n),
            Item::Resume => Choice::Resume,
            Item::Settings => {
                self.index = 0;
                Choice::OpenSettings
            }
            Item::ToTitle => {
                self.index = 0;
                Choice::ToTitle
            }
            Item::Quit => Choice::Quit,
            Item::Workshop => {
                self.index = 0;
                Choice::Workshop
            }
            Item::Editor => Choice::OpenEditor,
            Item::Benchmark => Choice::Benchmark,
            Item::EngineOptions => Choice::EngineOptions,
            Item::Synth => Choice::Synth,
            Item::DebugPanels => Choice::ToggleDebug,
            Item::Back => Choice::Back,
            Item::Fullscreen | Item::Shake | Item::BeatCue => {
                self.adjust(item, 1);
                Choice::Changed
            }
            Item::Master | Item::Effects => return None,
        })
    }

    //? Change a setting; false if the item has no value.
    fn adjust(&mut self, item: Item, delta: i32) -> bool {
        let step = |v: u8| (v as i32 + delta).clamp(0, 10) as u8;
        let s = &mut self.settings;
        match item {
            Item::Master => s.master = step(s.master),
            Item::Effects => s.effects = step(s.effects),
            Item::Fullscreen => s.fullscreen = !s.fullscreen,
            Item::Shake => s.shake = !s.shake,
            Item::BeatCue => s.beat_cue = !s.beat_cue,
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
        let dim = match screen {
            Screen::Title => 0.30,
            Screen::End => 0.55,
            _ => 0.50,
        };
        ctx.draw_rect_layer(
            RenderLayer::Debug,
            camera,
            size,
            [0.0, 0.0, 0.0, dim * alpha],
        );
        if screen == Screen::End {
            //? Night over the tower for the credits.
            ctx.draw_rect_layer(
                RenderLayer::Debug,
                camera,
                size,
                [0.02, 0.03, 0.10, 0.35 * alpha],
            );
        }

        let l = self.layout(screen, size);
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
            let w = Font::width(TITLE, scale);
            font.draw(
                ctx,
                TITLE,
                camera + Vec2::new(((size.x - w) / 2.0).round(), y),
                scale,
                TITLE_COLOUR,
                alpha,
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
            let text_y = at.y + ((PLATE_H - Font::height(1.0)) / 2.0).round();
            let locked = matches!(item, Item::Floor(n) if *n >= self.finished);
            let colour = if locked {
                TEXT_DIM
            } else if selected {
                TEXT_LIT
            } else {
                TEXT
            };
            font.draw(
                ctx,
                label,
                Vec2::new(at.x + PLATE_PAD, text_y),
                1.0,
                colour,
                alpha,
            );
            if let Some(v) = value {
                let shown = if selected && matches!(item, Item::Master | Item::Effects) {
                    format!("< {v} >")
                } else {
                    v
                };
                let vw = Font::width(&shown, 1.0);
                font.draw(
                    ctx,
                    &shown,
                    Vec2::new(at.x + sz.x - PLATE_PAD - vw, text_y),
                    1.0,
                    colour,
                    alpha,
                );
            }
            if selected && !locked {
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
        if matches!(screen, Screen::Settings { .. }) {
            prompts.push((Button::Change, "CHANGE"));
        }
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
        for ((b, t), w) in prompts.iter().zip(widths) {
            let bw = draw_button(ctx, font, Vec2::new(x, y), *b, self.gamepad, alpha);
            font.draw(ctx, t, Vec2::new(x + bw + 4.0, y + 2.0), 1.0, TEXT, alpha);
            x += w + 14.0;
        }
    }
}

//? A control, shown as a keycap or a gamepad button depending on the last device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Confirm,
    Back,
    Change,
    Grapple,
    Dash,
    DownStrike,
}

impl Button {
    //? (keyboard, gamepad)
    fn labels(self) -> (&'static str, &'static str) {
        match self {
            Button::Confirm => ("ENTER", "A"),
            Button::Back => ("ESC", "B"),
            Button::Change => ("< >", "< >"),
            Button::Grapple => ("ALT", "LT"),
            Button::Dash => ("SHIFT", "RT"),
            Button::DownStrike => ("S + CLICK", "DOWN + X"),
        }
    }
}

pub fn button_width(b: Button, gamepad: bool) -> f32 {
    let (key, pad) = b.labels();
    if gamepad && pad.len() == 1 {
        11.0
    } else {
        Font::width(if gamepad { pad } else { key }, 1.0) + 6.0
    }
}

//? Draw a keycap (keyboard) or a round face button (gamepad). Returns its width.
pub fn draw_button(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    at: Vec2,
    b: Button,
    gamepad: bool,
    alpha: f32,
) -> f32 {
    let (key, pad) = b.labels();
    let w = button_width(b, gamepad);
    if gamepad && pad.len() == 1 {
        //? A face button: a pale disc with a dark letter.
        let c = at + Vec2::new(5.0, 5.0);
        for y in -5..=5 {
            for x in -5..=5 {
                let d = ((x * x + y * y) as f32).sqrt();
                if d <= 5.2 {
                    let col = if d > 4.2 { FRAME } else { TEXT_LIT };
                    rect(
                        ctx,
                        c + Vec2::new(x as f32, y as f32),
                        Vec2::ONE,
                        col,
                        alpha,
                    );
                }
            }
        }
        font.draw(ctx, pad, at + Vec2::new(3.0, 2.0), 1.0, BOARD, alpha);
    } else {
        //? A keycap: dark face, pale rim, its name inside.
        let label = if gamepad { pad } else { key };
        rect(ctx, at, Vec2::new(w, 11.0), TEXT, alpha);
        rect(
            ctx,
            at + Vec2::new(1.0, 1.0),
            Vec2::new(w - 2.0, 9.0),
            BOARD,
            alpha,
        );
        font.draw(ctx, label, at + Vec2::new(3.0, 2.0), 1.0, TEXT_LIT, alpha);
    }
    w
}

//? Plates are bells: walking down the menu walks down the scale.
fn scale_step(index: usize) -> u8 {
    (5 - (index % 6)) as u8
}

fn rect(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, c: Rgb, alpha: f32) {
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
            camera + Vec2::new(24.0, ry),
            Vec2::new(size.x - 48.0, 1.0),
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
fn plate(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, selected: bool, alpha: f32) {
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
        assert_eq!(*menus.items(Screen::Workshop).last().unwrap(), Item::Back);
        assert_eq!(menus.items(Screen::End), vec![Item::ToTitle]);
    }

    #[test]
    fn locked_floors_hide_their_names() {
        let mut menus = Menus::new(false);
        menus.finished = 1;
        assert_eq!(menus.label(Item::Floor(0)).0, "THE BELL TOWER");
        assert_eq!(menus.label(Item::Floor(1)).0, "- - - - -");
    }

    #[test]
    fn boards_fit_the_screen_and_plates_do_not_overlap() {
        let mut menus = Menus::new(true);
        menus.finished = 1;
        let size = Vec2::new(640.0, 360.0);
        for screen in [
            Screen::Title,
            Screen::Pause,
            Screen::Settings { from_pause: true },
            Screen::Floors,
            Screen::End,
            Screen::Workshop,
        ] {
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
}
