/**--------------------------------------------------------------------------------
 *!  The tuning panel, over the workshop's drawing floor.
 *?  Everything that moves her and the camera, live. One plate down one side of the screen,
 *?  one group of values open at a time, and it goes to the other side when she is under it.
 *?  Made with egui, but lettered and coloured as the game's own boards are.
 *?
 *?  Saved values go to tuning.txt beside the save, and the drawing floor starts with them.
 *?  Nothing else in the game does: what is worth keeping is written into config.rs or
 *?  scene.rs by hand, from the list of old and new in that file.
 *--------------------------------------------------------------------------------**/
use crate::art::{canvas::Rgb, font};
use crate::config::PhysicsConfig;
use crate::scene::{CameraTuning, GameScene};
use crate::screens::{
    FRAME, PLATE_BOTTOM, PLATE_TOP, TEXT, TEXT_DIM, TEXT_LIT, TITLE_COLOUR, TUNER_BLUE,
};
use crate::workshop::Frames;
use engine::egui::{self, Color32, Pos2, Rect, Response, Sense, Ui, pos2, vec2};
use engine::{AudioManager, AudioResponse, FrameStats, UiAudioEvent};

//? What can be tuned.
#[derive(Debug, Clone, Default)]
pub struct Tuned {
    pub physics: PhysicsConfig,
    pub camera: CameraTuning,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Whole,
    Fine,
    Ticks,
}

struct Value {
    //* As it is called in the source, and in tuning.txt.
    key: &'static str,
    name: &'static str,
    from: f32,
    to: f32,
    //* Spread evenly by ratio, for ranges of a hundredfold.
    log: bool,
    kind: Kind,
    get: fn(&Tuned) -> f32,
    set: fn(&mut Tuned, f32),
}

macro_rules! value {
    ($part:ident . $field:ident, $key:literal, $name:literal, $from:literal .. $to:literal, $kind:ident $(, $log:ident)?) => {
        Value {
            key: $key,
            name: $name,
            from: $from,
            to: $to,
            log: !stringify!($($log)?).is_empty(),
            kind: Kind::$kind,
            get: |t| t.$part.$field as f32,
            set: |t, v| t.$part.$field = v as _,
        }
    };
}

const RUN: &[Value] = &[
    value!(
        physics.movement_speed,
        "MOVEMENT_SPEED",
        "SPEED",
        50.0..1200.0,
        Whole
    ),
    value!(
        physics.acceleration,
        "ACCELERATION",
        "ACCELERATION",
        100.0..20000.0,
        Whole,
        log
    ),
    value!(
        physics.ground_decel,
        "GROUND_DECEL",
        "STOPPING",
        100.0..20000.0,
        Whole,
        log
    ),
    value!(
        physics.air_decel,
        "AIR_DECEL",
        "STOPPING IN AIR",
        10.0..5000.0,
        Whole,
        log
    ),
    value!(
        physics.grounding_force,
        "GROUNDING_FORCE",
        "HOLD TO FLOOR",
        0.0..200.0,
        Whole
    ),
];
const JUMP: &[Value] = &[
    value!(
        physics.jump_power,
        "JUMP_POWER",
        "POWER",
        100.0..1500.0,
        Whole
    ),
    value!(
        physics.gravity,
        "GRAVITY",
        "GRAVITY",
        10.0..5000.0,
        Whole,
        log
    ),
    value!(
        physics.jump_end_early_gravity_mod,
        "JUMP_END_EARLY_GRAVITY_MOD",
        "LET GO EARLY",
        1.0..10.0,
        Fine
    ),
    value!(
        physics.max_fall_speed,
        "MAX_FALL_SPEED",
        "FASTEST FALL",
        50.0..2000.0,
        Whole
    ),
    value!(
        physics.coyote_ticks,
        "COYOTE_TICKS",
        "LATE JUMP",
        0.0..20.0,
        Ticks
    ),
    value!(
        physics.jump_buffer_ticks,
        "JUMP_BUFFER_TICKS",
        "EARLY JUMP",
        0.0..20.0,
        Ticks
    ),
];
const DASH: &[Value] = &[
    value!(
        physics.dash_speed,
        "DASH_SPEED",
        "SPEED",
        100.0..3000.0,
        Whole,
        log
    ),
    value!(
        physics.dash_duration_frames,
        "DASH_DURATION_TICKS",
        "LENGTH",
        1.0..30.0,
        Ticks
    ),
];
const WALL: &[Value] = &[
    value!(
        physics.wall_slide_speed,
        "WALL_SLIDE_SPEED",
        "SLIDE SPEED",
        5.0..200.0,
        Whole
    ),
    value!(
        physics.wall_jump_power_x,
        "WALL_JUMP_POWER_X",
        "JUMP OUT",
        50.0..800.0,
        Whole
    ),
    value!(
        physics.wall_jump_power_y,
        "WALL_JUMP_POWER_Y",
        "JUMP UP",
        100.0..1000.0,
        Whole
    ),
    value!(
        physics.wall_grab_timeout_ticks,
        "WALL_GRAB_TIMEOUT_TICKS",
        "HOLDS FOR",
        5.0..120.0,
        Ticks
    ),
    value!(
        physics.wall_jump_lock_ticks,
        "WALL_JUMP_LOCK_TICKS",
        "NO STEERING",
        5.0..60.0,
        Ticks
    ),
];
const GRAPPLE: &[Value] = &[
    value!(
        physics.grapple_pull_speed,
        "GRAPPLE_PULL_SPEED",
        "PULL SPEED",
        50.0..2000.0,
        Whole
    ),
    value!(
        physics.grapple_slingshot_force,
        "GRAPPLE_SLINGSHOT_FORCE",
        "SLINGSHOT",
        50.0..2000.0,
        Whole
    ),
    value!(
        physics.grapple_slingshot_ticks,
        "GRAPPLE_SLINGSHOT_TICKS",
        "SLINGSHOT FOR",
        1.0..30.0,
        Ticks
    ),
    value!(
        physics.grapple_bounce_velocity_x,
        "GRAPPLE_BOUNCE_VELOCITY_X",
        "BOUNCE OUT",
        100.0..1500.0,
        Whole
    ),
    value!(
        physics.grapple_bounce_velocity_y,
        "GRAPPLE_BOUNCE_VELOCITY_Y",
        "BOUNCE UP",
        -1500.0..0.0,
        Whole
    ),
];
const CAMERA: &[Value] = &[
    value!(
        camera.lookahead_x,
        "lookahead_x",
        "LOOK AHEAD",
        0.0..160.0,
        Whole
    ),
    value!(
        camera.dead_zone_x,
        "dead_zone_x",
        "STILL ACROSS",
        0.0..240.0,
        Whole
    ),
    value!(
        camera.dead_zone_y,
        "dead_zone_y",
        "STILL UP",
        0.0..240.0,
        Whole
    ),
    value!(
        camera.vertical_bias,
        "vertical_bias",
        "HEIGHT",
        -120.0..120.0,
        Whole
    ),
    value!(
        camera.catchup_speed,
        "catchup_speed",
        "FOLLOW SPEED",
        1.0..30.0,
        Fine
    ),
];

const GROUPS: [(&str, &[Value]); 6] = [
    ("RUN", RUN),
    ("JUMP", JUMP),
    ("DASH", DASH),
    ("WALL", WALL),
    ("GRAPPLE", GRAPPLE),
    ("CAMERA", CAMERA),
];
//? After the groups of values.
const SOUND: usize = GROUPS.len();
const WATCH: usize = SOUND + 1;
const CHANGED: usize = SOUND + 2;

fn values() -> impl Iterator<Item = (&'static str, &'static Value)> {
    GROUPS
        .iter()
        .flat_map(|(group, values)| values.iter().map(move |v| (*group, v)))
}

impl Value {
    //? As shown, and as it is written down: what is on the panel is what is saved.
    fn text(&self, v: f32) -> String {
        match self.kind {
            Kind::Whole | Kind::Ticks => format!("{:.0}", v + 0.0),
            Kind::Fine => format!("{v:.1}"),
        }
    }

    fn rounded(&self, v: f32) -> f32 {
        match self.kind {
            Kind::Whole | Kind::Ticks => v.round(),
            Kind::Fine => (v * 10.0).round() / 10.0,
        }
        .clamp(self.from, self.to)
    }

    fn at(&self, ratio: f32) -> f32 {
        let r = ratio.clamp(0.0, 1.0);
        self.rounded(if self.log {
            self.from * (self.to / self.from).powf(r)
        } else {
            self.from + (self.to - self.from) * r
        })
    }

    fn ratio(&self, v: f32) -> f32 {
        if self.log {
            (v / self.from).ln() / (self.to / self.from).ln()
        } else {
            (v - self.from) / (self.to - self.from)
        }
        .clamp(0.0, 1.0)
    }
}

impl Tuned {
    //? What is not as the game has it: the group, the value, was and is.
    fn changes(&self) -> Vec<(&'static str, &'static Value, f32, f32)> {
        let game = Self::default();
        values()
            .map(|(group, v)| (group, v, (v.get)(&game), (v.get)(self)))
            .filter(|(_, _, was, is)| was != is)
            .collect()
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("# name value was\n");
        for (_, v, was, is) in self.changes() {
            out += &format!("{} {} {}\n", v.key, v.text(is), v.text(was));
        }
        out
    }

    //? Lines it does not know, or cannot read, are left out.
    pub fn from_text(text: &str) -> Self {
        let mut tuned = Self::default();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let (Some(key), Some(is)) = (words.next(), words.next()) else {
                continue;
            };
            if let Some((_, v)) = values().find(|(_, v)| v.key == key)
                && let Ok(is) = is.parse::<f32>()
                && is.is_finite()
            {
                (v.set)(&mut tuned, v.rounded(is));
            }
        }
        tuned
    }
}

//? The panel between frames.
pub struct Tuning {
    open: Option<usize>,
    folded: bool,
    //? Her own values, put by while the game's are being tried.
    aside: Option<Tuned>,
    note: Option<String>,
    on_left: bool,
    //? How high it was last frame, in its dots.
    high: f32,
    //? The pointer is on it: a click there is not a blow.
    pub under_pointer: bool,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            open: Some(1),
            folded: false,
            aside: None,
            note: None,
            on_left: false,
            high: 0.0,
            under_pointer: false,
        }
    }
}

//? What she is doing this tick.
pub struct Readout {
    pub state: String,
    pub combat_move: String,
    pub wall: Option<&'static str>,
    pub dash_ready: u8,
    pub grapple: bool,
}

pub struct Panel<'a> {
    pub physics: &'a mut PhysicsConfig,
    pub scene: &'a mut GameScene,
    pub audio: &'a mut AudioManager,
    pub perf: FrameStats,
    pub frames: &'a Frames,
    pub readout: Readout,
    //? How far across the screen she is, 0 to 1.
    pub she_is_at: f32,
    pub pending_audio: &'a mut Vec<UiAudioEvent>,
}

//* In the panel's own dots, two thirds of the game's pixels: it is a tool, not a board.
const WIDE: f32 = 136.0;
const EDGE: f32 = 8.0;
const LINE: f32 = 9.0;

fn colour(c: Rgb) -> Color32 {
    let [r, g, b] = c.map(|v| v.round() as u8);
    Color32::from_rgb(r, g, b)
}

//? A hard-edged block. (`rect_filled` softens edges, and loses a block one dot wide.)
fn block(ui: &Ui, rect: Rect, c: Rgb) {
    let mut mesh = egui::Mesh::default();
    mesh.add_colored_rect(rect, colour(c));
    ui.painter().add(mesh);
}

//? The game's letters, painted as squares of one of its pixels each.
fn letters(ui: &Ui, at: Pos2, px: f32, text: &str, c: Rgb) {
    let c = colour(c);
    let mut mesh = egui::Mesh::default();
    for (i, ch) in text.chars().enumerate() {
        let Some(rows) = font::glyph(ch) else {
            continue;
        };
        for (y, row) in rows.iter().enumerate() {
            let row = row.as_bytes();
            let mut x = 0;
            while x < row.len() {
                let run = row[x..].iter().take_while(|b| **b == b'#').count();
                if run > 0 {
                    let min = at + vec2((i * 6 + x) as f32, y as f32) * px;
                    let dot = Rect::from_min_size(min, vec2(run as f32, 1.0) * px);
                    mesh.add_colored_rect(dot, c);
                }
                x += run.max(1);
            }
        }
    }
    ui.painter().add(mesh);
}

fn wide(text: &str) -> f32 {
    text.chars().count() as f32 * 6.0 - 1.0
}

//? A line with something at each end.
fn pair(ui: &Ui, rect: Rect, px: f32, (left, a): (&str, Rgb), (right, b): (&str, Rgb)) {
    letters(ui, rect.min, px, left, a);
    let at = pos2(rect.right() - wide(right) * px, rect.top());
    letters(ui, at, px, right, b);
}

fn row(ui: &mut Ui, px: f32, high: f32, sense: Sense) -> (Rect, Response) {
    ui.allocate_exact_size(vec2(ui.available_width(), high * px), sense)
}

fn told(ui: &mut Ui, px: f32, name: &str, value: &str) {
    let (rect, _) = row(ui, px, LINE, Sense::hover());
    pair(ui, rect, px, (name, TEXT), (value, TEXT_LIT));
}

//? A bronze plate to press, as on the boards.
fn plate(ui: &Ui, rect: Rect, px: f32, text: &str, lit: bool) {
    block(ui, rect, PLATE_BOTTOM);
    let k = if lit { 0.62 } else { 0.36 };
    let face = crate::art::canvas::scale(PLATE_TOP, k);
    block(ui, rect.shrink(px), face);
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), px));
    block(ui, top, if lit { PLATE_TOP } else { FRAME });
    let at = rect.center() - vec2(wide(text), 7.0) * px / 2.0;
    let at = pos2((at.x / px).round() * px, (at.y / px).round() * px);
    letters(ui, at, px, text, if lit { TEXT_LIT } else { TEXT });
}

fn slider(
    ui: &mut Ui,
    px: f32,
    name: &str,
    value: &str,
    ratio: f32,
    game: Option<f32>,
    live: bool,
) -> (Response, Option<f32>) {
    let sense = if live {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let (rect, response) = row(ui, px, 18.0, sense);
    let changed = game.is_some_and(|g| (g - ratio).abs() > f32::EPSILON);
    let (a, b) = match (live, changed) {
        (false, _) => (TEXT_DIM, TEXT_DIM),
        (_, true) => (TEXT, TEXT_LIT),
        _ => (TEXT, TEXT),
    };
    pair(ui, rect, px, (name, a), (value, b));
    let track = Rect::from_min_size(
        rect.min + vec2(0.0, 10.0) * px,
        vec2(rect.width(), 3.0 * px),
    );
    block(ui, track, PLATE_BOTTOM);
    let mut full = track;
    full.set_right(track.left() + track.width() * ratio);
    block(ui, full, if live { FRAME } else { TEXT_DIM });
    //* A notch where the game has it.
    if let Some(g) = game {
        let x = track.left() + (track.width() - px) * g;
        let notch = Rect::from_min_size(pos2(x, track.top() - px), vec2(px, 5.0 * px));
        block(ui, notch, TEXT_DIM);
    }
    if live {
        let held = response.hovered() || response.dragged();
        let x = track.left() + (track.width() - 3.0 * px) * ratio;
        let thumb = Rect::from_min_size(pos2(x, track.top() - 2.0 * px), vec2(3.0, 7.0) * px);
        block(ui, thumb, if held { TUNER_BLUE } else { TITLE_COLOUR });
    }
    let to = response
        .interact_pointer_pos()
        .filter(|_| response.dragged() || response.clicked())
        .map(|at| ((at.x - track.left()) / track.width()).clamp(0.0, 1.0));
    (response, to)
}

fn switch(ui: &mut Ui, px: f32, name: &str, on: &mut bool, sounds: &mut Vec<UiAudioEvent>) {
    let (rect, mut response) = row(ui, px, 11.0, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let lit = if response.hovered() { TEXT_LIT } else { TEXT };
    let state = if *on { "ON" } else { "OFF" };
    pair(
        ui,
        rect,
        px,
        (name, lit),
        (state, if *on { TEXT_LIT } else { TEXT_DIM }),
    );
    response.with_checkbox_sound(*on, sounds);
}

impl Tuning {
    //? With this group open, by its name on the panel.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open(&mut self, group: &str) {
        let last = ["SOUND", "WATCH", "CHANGED"];
        let names = GROUPS.iter().map(|g| g.0).chain(last);
        self.open = names.into_iter().position(|n| n == group).or(self.open);
    }

    pub fn show(&mut self, ctx: &egui::Context, p: Panel<'_>) {
        //* The game's picture on the screen, and one of its pixels in it.
        let screen = ctx.viewport_rect();
        let fit = (screen.width() / 640.0).min(screen.height() / 360.0);
        let dots = ctx.pixels_per_point();
        let px = (fit * dots / 1.5).round().max(1.0) / dots;
        let picture = Rect::from_center_size(screen.center(), vec2(640.0, 360.0) * fit);
        //* In a small window it is drawn smaller sooner than run off the picture.
        let px = px.min(picture.height() / (self.high + 27.0 + EDGE));

        //* Off her, with some way to go before it comes back.
        let share = (WIDE + 2.0 * EDGE) * px / picture.width();
        if self.on_left {
            self.on_left = p.she_is_at > share + 0.10;
        } else {
            self.on_left = p.she_is_at > 1.0 - share - 0.03;
        }
        let x = if self.on_left {
            picture.left() + EDGE * px
        } else {
            picture.right() - (WIDE + EDGE) * px
        };
        //* The FPS counter has the corner above it.
        let at = pos2(x, picture.top() + 27.0 * px);
        let area = egui::Area::new(egui::Id::new("tuning"))
            .fixed_pos(at)
            .constrain(false)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgba_unmultiplied(16, 12, 9, 232))
                    .stroke(egui::Stroke::new(px, colour(FRAME)))
                    .inner_margin(6.0 * px)
                    .show(ui, |ui| {
                        ui.set_width((WIDE - 12.0) * px);
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        self.contents(ui, px, p);
                    });
            });
        self.high = area.response.rect.height() / px;
        let pointer = ctx.pointer_latest_pos();
        self.under_pointer = pointer.is_some_and(|at| area.response.rect.contains(at));
    }

    fn contents(&mut self, ui: &mut Ui, px: f32, p: Panel<'_>) {
        let sounds = p.pending_audio;
        let (rect, response) = row(ui, px, 11.0, Sense::click());
        let sign = if self.folded { "+" } else { "-" };
        pair(ui, rect, px, ("TUNING", TITLE_COLOUR), (sign, TEXT));
        if response.with_tab_sound(sounds).clicked() {
            self.folded = !self.folded;
        }
        if self.folded {
            return;
        }

        let game = Tuned::default();
        let mut tuned = Tuned {
            physics: p.physics.clone(),
            camera: p.scene.camera,
        };
        let live = self.aside.is_none();
        let changes = self.aside.as_ref().unwrap_or(&tuned).changes();

        for i in 0..=CHANGED {
            let count = changes.len().to_string();
            let (name, right) = match i {
                SOUND => ("SOUND", ""),
                WATCH => ("WATCH", ""),
                CHANGED => ("CHANGED", count.as_str()),
                _ => (GROUPS.get(i).map_or("", |g| g.0), ""),
            };
            let open = self.open == Some(i);
            let (rect, response) = row(ui, px, 13.0, Sense::click());
            let lit = open || response.hovered();
            let line = Rect::from_min_size(rect.min, vec2(rect.width(), px));
            block(ui, line, PLATE_BOTTOM);
            let inner = rect.translate(vec2(0.0, 3.0 * px));
            pair(
                ui,
                inner,
                px,
                (name, if lit { TEXT_LIT } else { TEXT }),
                (right, TEXT),
            );
            if response.with_tab_sound(sounds).clicked() {
                self.open = (!open).then_some(i);
            }
            if !open {
                continue;
            }
            ui.add_space(2.0 * px);
            match i {
                SOUND => sound(ui, px, p.audio),
                WATCH => {
                    let scene = &mut *p.scene;
                    watch(ui, px, p.perf, p.frames, &p.readout);
                    switch(ui, px, "BOXES", &mut scene.show_collision_box, sounds);
                    switch(ui, px, "BLOWS", &mut scene.show_combat, sounds);
                    switch(ui, px, "CAMERA ZONE", &mut scene.show_dead_zone, sounds);
                }
                CHANGED => {
                    for (group, v, was, is) in changes.iter().take(12) {
                        let name = format!("{group} {}", v.name);
                        let (rect, _) = row(ui, px, LINE, Sense::hover());
                        letters(ui, rect.min, px, &name, TEXT);
                        told(ui, px, &format!("  WAS {}", v.text(*was)), &v.text(*is));
                    }
                }
                _ => {
                    for v in GROUPS.get(i).map_or(&[][..], |g| g.1) {
                        let now = (v.get)(&tuned);
                        let home = v.ratio((v.get)(&game));
                        let text = v.text(now);
                        let (response, to) =
                            slider(ui, px, v.name, &text, v.ratio(now), Some(home), live);
                        if response.double_clicked() {
                            (v.set)(&mut tuned, (v.get)(&game));
                        } else if let Some(r) = to
                            && (response.clicked() || response.drag_delta() != egui::Vec2::ZERO)
                        {
                            (v.set)(&mut tuned, v.at(r));
                        }
                    }
                }
            }
            ui.add_space(2.0 * px);
        }

        ui.add_space(4.0 * px);
        let press = |ui: &mut Ui, text: &str, sounds: &mut Vec<UiAudioEvent>| {
            let (rect, response) = row(ui, px, 15.0, Sense::click());
            plate(
                ui,
                rect.shrink2(vec2(0.0, px)),
                px,
                text,
                response.hovered(),
            );
            response.with_ui_sound(sounds).clicked()
        };
        //* The one button: hers, the game's, hers.
        let flip = if live {
            "TRY THE DEFAULTS"
        } else {
            "BACK TO TUNED"
        };
        if press(ui, flip, sounds) {
            tuned = match self.aside.take() {
                Some(own) => own,
                None => {
                    self.aside = Some(tuned);
                    Tuned::default()
                }
            };
            self.note = None;
        }
        if press(ui, "SAVE", sounds) {
            let own = self.aside.as_ref().unwrap_or(&tuned);
            self.note = Some(match store(own) {
                Ok(()) => format!("SAVED {}", own.changes().len()),
                Err(e) => {
                    log::error!("tuning: {e}");
                    "COULD NOT SAVE".to_string()
                }
            });
            self.open = Some(CHANGED);
        }
        if press(ui, "RESET ALL", sounds) {
            self.aside = None;
            self.note = None;
            tuned = Tuned::default();
        }
        if let Some(note) = &self.note {
            let (rect, _) = row(ui, px, LINE + 2.0, Sense::hover());
            letters(ui, rect.min + vec2(0.0, 3.0) * px, px, note, TEXT);
        }
        *p.physics = tuned.physics;
        p.scene.camera = tuned.camera;
    }
}

fn watch(ui: &mut Ui, px: f32, perf: FrameStats, frames: &Frames, r: &Readout) {
    told(ui, px, "FPS", &format!("{:.0}", perf.avg_fps));
    told(
        ui,
        px,
        "1% LOW",
        &format!("{:.0}", frames.one_percent_low()),
    );
    told(ui, px, "SLOWEST", &format!("{:.1} MS", frames.slowest_ms()));
    told(ui, px, "DRAWING", &format!("{:.2} MS", perf.draw_ms));
    told(ui, px, "SPRITES", &perf.sprites.to_string());
    //* The longest are cut: the plate is narrow.
    let short = |s: &str| s.to_uppercase().chars().take(14).collect::<String>();
    told(ui, px, "STATE", &short(&r.state));
    told(ui, px, "MOVE", &short(&r.combat_move));
    told(ui, px, "WALL", r.wall.unwrap_or("-"));
    told(ui, px, "DASHES", &r.dash_ready.to_string());
    told(ui, px, "HOOK", if r.grapple { "IN REACH" } else { "-" });
}

//? Ambience, effects and the menus' own sounds, until the game closes. Players set master
//? and music in Settings.
fn sound(ui: &mut Ui, px: f32, audio: &mut AudioManager) {
    let mut one = |name: &str, v: f64| {
        let text = format!("{:.0}%", v * 100.0);
        slider(ui, px, name, &text, v as f32, None, true).1
    };
    if let Some(v) = one("AMBIENCE", audio.ambience_volume()) {
        audio.set_ambience_volume(v as f64);
    }
    if let Some(v) = one("EFFECTS", audio.sfx_volume()) {
        audio.set_sfx_volume(v as f64);
    }
    if let Some(v) = one("MENUS", audio.ui_volume()) {
        audio.set_ui_volume(v as f64);
    }
    //? On the web the sound tools open beside the game.
    #[cfg(target_arch = "wasm32")]
    {
        let (rect, response) = row(ui, px, 15.0, Sense::click());
        plate(ui, rect, px, "SYNTHESIZER", response.hovered());
        if response.clicked() {
            crate::start_sequence::open_resonance_panel();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn path() -> Option<std::path::PathBuf> {
    crate::save::path().map(|p| p.with_file_name("tuning.txt"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Tuned {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| Tuned::from_text(&t))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn store(tuned: &Tuned) -> Result<(), String> {
    let path = path().ok_or("no folder to save in")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, tuned.to_text()).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(target_arch = "wasm32")]
const WEB_KEY: &str = "strike-note-tuning";

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
pub fn load() -> Tuned {
    storage()
        .and_then(|s| s.get_item(WEB_KEY).ok()?)
        .map(|t| Tuned::from_text(&t))
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
fn store(tuned: &Tuned) -> Result<(), String> {
    storage()
        .and_then(|s| s.set_item(WEB_KEY, &tuned.to_text()).ok())
        .ok_or_else(|| "the browser would not keep it".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_is_saved_and_read_back() {
        for (group, v) in values() {
            let mut t = Tuned::default();
            let was = (v.get)(&t);
            let to = if was == v.at(0.7) {
                v.at(0.4)
            } else {
                v.at(0.7)
            };
            (v.set)(&mut t, to);
            assert_eq!(t.changes().len(), 1, "{group} {}", v.name);
            let back = Tuned::from_text(&t.to_text());
            assert_eq!((v.get)(&back), to, "{group} {}", v.name);
        }
    }

    #[test]
    fn the_games_own_values_are_within_reach_and_are_no_change() {
        let game = Tuned::default();
        assert!(game.changes().is_empty());
        for (group, v) in values() {
            let is = (v.get)(&game);
            assert!((v.from..=v.to).contains(&is), "{group} {} {is}", v.name);
            assert_eq!(
                v.rounded(is),
                is,
                "{group} {} is finer than it shows",
                v.name
            );
        }
    }

    //? The panel worked with a pointer, on a screen of 1920 x 1080.
    struct Hand {
        ctx: egui::Context,
        tuning: Tuning,
        physics: PhysicsConfig,
        scene: GameScene,
        audio: AudioManager,
        time: f64,
    }

    impl Hand {
        fn new(group: &str) -> Self {
            let mut tuning = Tuning::default();
            tuning.open(group);
            let mut hand = Self {
                ctx: egui::Context::default(),
                tuning,
                physics: PhysicsConfig::default(),
                scene: GameScene::default(),
                audio: AudioManager::new(),
                time: 0.0,
            };
            hand.frame(vec![], 0.5);
            hand
        }

        fn frame(&mut self, events: Vec<egui::Event>, she_is_at: f32) {
            self.time += 0.15;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let ctx = self.ctx.clone();
            let _ = ctx.run(input, |ctx| {
                self.tuning.show(
                    ctx,
                    Panel {
                        physics: &mut self.physics,
                        scene: &mut self.scene,
                        audio: &mut self.audio,
                        perf: FrameStats::default(),
                        frames: &Frames::new(10),
                        readout: Readout {
                            state: "Idle".into(),
                            combat_move: "None".into(),
                            wall: None,
                            dash_ready: 1,
                            grapple: false,
                        },
                        she_is_at,
                        pending_audio: &mut Vec::new(),
                    },
                );
            });
        }

        fn button(at: Pos2, pressed: bool) -> egui::Event {
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }
        }

        //* Where on the plate: across it 0 to 1, and down it in its dots.
        fn at(across: f32, down: f32) -> Pos2 {
            let left = 1920.0 - (WIDE + EDGE - 6.0) * 2.0;
            let x = left + across * (WIDE - 12.0) * 2.0;
            pos2(x, (27.0 + 6.0 + down) * 2.0)
        }

        fn click(&mut self, across: f32, down: f32) {
            let at = Self::at(across, down);
            self.frame(vec![egui::Event::PointerMoved(at)], 0.5);
            self.frame(vec![Self::button(at, true)], 0.5);
            self.frame(vec![Self::button(at, false)], 0.5);
        }
    }

    #[test]
    fn a_hand_on_it_moves_values_and_flips_to_the_games_and_back() {
        let game = PhysicsConfig::default();
        let mut hand = Hand::new("RUN");
        //* The first slider: under the title, the group's own line and its name.
        let track = 11.0 + 13.0 + 2.0 + 11.0;
        hand.click(1.0, track);
        let own = hand.physics.movement_speed;
        assert!(own > 1150.0, "{own}");
        assert!(hand.tuning.under_pointer);

        //* The buttons, under five sliders and the other groups.
        let flip = 11.0 + 9.0 * 13.0 + 5.0 * 18.0 + 4.0 + 4.0 + 7.0;
        hand.click(0.5, flip);
        assert_eq!(hand.physics.movement_speed, game.movement_speed);
        hand.click(0.2, track);
        assert_eq!(hand.physics.movement_speed, game.movement_speed, "locked");
        hand.click(0.5, flip);
        assert_eq!(hand.physics.movement_speed, own);
        hand.click(0.5, flip + 30.0);
        assert_eq!(hand.physics.movement_speed, game.movement_speed, "reset");

        //* Folded away, there is only its title, and the rest is the game's again.
        hand.click(0.5, 4.0);
        hand.click(0.5, track);
        assert_eq!(hand.physics.movement_speed, game.movement_speed);
        assert!(!hand.tuning.under_pointer);
    }

    #[test]
    fn it_gets_out_of_her_way() {
        let mut hand = Hand::new("RUN");
        assert!(!hand.tuning.on_left);
        hand.frame(vec![], 0.9);
        assert!(hand.tuning.on_left);
        hand.frame(vec![], 0.5);
        assert!(hand.tuning.on_left, "not back and forth");
        hand.frame(vec![], 0.2);
        assert!(!hand.tuning.on_left);
    }

    #[test]
    fn what_it_cannot_read_is_left_out() {
        let t = Tuned::from_text("# x\nJUMP_POWER\nGRAVITY NaN 1\nNOTHING 4\nJUMP_POWER 640 600\n");
        assert_eq!(t.changes().len(), 1);
        assert_eq!(t.physics.jump_power, 640.0);
        assert_eq!(
            Tuned::from_text("COYOTE_TICKS -9 9").physics.coyote_ticks,
            0
        );
    }

    #[test]
    fn every_word_on_it_can_be_lettered_and_fits() {
        for (group, v) in values() {
            for ch in group.chars().chain(v.name.chars()).filter(|c| *c != ' ') {
                assert!(font::glyph(ch).is_some(), "{ch} in {}", v.name);
            }
            let longest = v.text(v.from).len().max(v.text(v.to).len());
            let across = wide(v.name) + 6.0 + 6.0 * longest as f32;
            assert!(across <= WIDE - 12.0, "{} is too long", v.name);
        }
    }
}
