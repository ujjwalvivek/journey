/**--------------------------------------------------------------------------------
 *!  The full screen (step 18, UI.md): the tree, the Listener's book, the floors and the
 *!  settings, four pages of one cast bronze face.
 *?  Tab or the pad's View button opens it in play, held down straight on the tree; the pause plates go straight to the
 *?  settings, the title to the floors or the settings. Q and E or the shoulder buttons turn the page, the
 *?  directions go to whatever lies nearest that way, so a page is only a list of
 *?  places. The world is not drawn and does not move behind it.
 *?  Moves are tuned on the tree, at a shrine or where one is picked up (tuning.rs); anywhere
 *?  else it can only be looked at. The book's pages open as she meets what is on them (book.rs).
 *--------------------------------------------------------------------------------**/
use crate::art::canvas::{Rgb, mix, rgb, scale};
use crate::art::font::Font;
use crate::art::pages::{
    FIELD, FORK, LEAF, PAUSE, PAUSE_BELL, PAUSE_FIELD, PagesArt, Ring, STOREY, VIEW,
};
use crate::audio::AudioEvent;
use crate::book::{ACROSS, ENTRIES};
use crate::input::JourneyAction;
use crate::player::{Abilities, Move};
use crate::screens::{
    BOARD, Button, Choice, FLOOR_NAMES, FRAME, GREAVE_ICON, HOOK_ICON, Item, Menus, NOTE_ICON,
    PLATE_BOTTOM, PLATE_TOP, Screen, TEXT, TEXT_DIM, TEXT_LIT, TITLE_COLOUR, TUNER_BLUE,
    button_width, draw_button, plate, rect,
};
use crate::tuning::Purse;
use engine::{Context, GamepadButton, Key, MouseBinding, Vec2};

//? Where it was opened from, and so where it goes back to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opened {
    Play,
    Pause,
    Title,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Tree,
    Book,
    Floors,
    Settings,
}

impl Page {
    const ALL: [Self; 4] = [Self::Tree, Self::Book, Self::Floors, Self::Settings];

    fn name(self) -> &'static str {
        match self {
            Self::Tree => "SKILLS",
            Self::Book => "BOOK",
            Self::Floors => "FLOORS",
            Self::Settings => "SETTINGS",
        }
    }
}

//? What the tree shows: her moves, her points, and whether she is where she can tune.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tree {
    pub tuned: Abilities,
    pub purse: Purse,
    pub here: bool,
}

#[derive(Default)]
pub(crate) struct Pages {
    art: Option<PagesArt>,
    page: Page,
    //? What is chosen on each page; kept while the screen is shut.
    at: [usize; 4],
    tree: Option<Tree>,
    //? Seconds in which nothing can be chosen: what she was pressing as it opened was not
    //? meant for it.
    deaf: f32,
    //? The floor she is on, or the one CONTINUE goes back to.
    floor: Option<usize>,
    //? A floor has been chosen once while a descent is under way: once more starts it.
    sure: bool,
}

impl Pages {
    pub(crate) fn on_floors(&self) -> bool {
        self.page == Page::Floors
    }
}

//? A place on a page: its top left and its size.
pub(crate) type Spot = (Vec2, Vec2);

//? A move on the bell: the ring it sits on and where, what it is called and what it does.
struct Node {
    mv: Move,
    ring: Ring,
    u: f32,
    name: &'static str,
    button: Button,
    verb: &'static str,
    does: &'static str,
}

const NODES: [Node; 7] = [
    Node {
        mv: Move::Dash,
        ring: Ring::Quint,
        u: -0.4,
        name: "GREAVES",
        button: Button::Dash,
        verb: "DASH",
        does: "A SHORT RUSH, ON THE GROUND OR IN THE AIR.",
    },
    Node {
        mv: Move::Hook,
        ring: Ring::Tierce,
        u: -0.6,
        name: "THE HOOK",
        button: Button::Grapple,
        verb: "GRAPPLE",
        does: "PULLS HER TO A BELL, OR TO A WORKER KNOCKED OFF BALANCE.",
    },
    Node {
        mv: Move::Swing,
        ring: Ring::Tierce,
        u: 0.6,
        name: "THE LONG CAPE",
        button: Button::Grapple,
        verb: "HOLD TO SWING",
        does: "SHE HANGS ON THE HOOK'S LINE AND SWINGS.",
    },
    Node {
        mv: Move::DownStrike,
        ring: Ring::Prime,
        u: 0.0,
        name: "THE PAULDRON",
        button: Button::DownStrike,
        verb: "STRIKE DOWN",
        does: "A BLOW STRAIGHT DOWN FROM THE AIR.",
    },
    Node {
        mv: Move::Through,
        ring: Ring::Quint,
        u: 0.4,
        name: "THROUGH",
        button: Button::Dash,
        verb: "DASH THROUGH A BLOW",
        does: "A DASH THAT GOES THROUGH A BLOW COMES STRAIGHT BACK.",
    },
    Node {
        mv: Move::Sling,
        ring: Ring::Tierce,
        u: 0.0,
        name: "THE SLING",
        button: Button::Grapple,
        verb: "CATCH AND THROW",
        does: "THE HOOK TAKES FLUNG METAL OUT OF THE AIR AND THROWS IT BACK.",
    },
    Node {
        mv: Move::Note,
        ring: Ring::Hum,
        u: 0.0,
        name: "THE LONG NOTE",
        button: Button::Note,
        verb: "HOLD, THEN LET GO",
        does: "SHE STANDS STILL WHILE IT GATHERS. EVERYONE IN FRONT OF HER FEELS IT. ONE TO A SHRINE.",
    },
];

const NODE: f32 = 20.0;

//? On the pause board: the rule between the bell and the rows, and seconds for the bell to go
//? round once.
const PAUSE_RULE: f32 = 198.0;
const BELL_TURN: f32 = 22.0;

const PAULDRON_ICON: [&[u8; 14]; 14] = [
    b"..............",
    b"......BBHH....",
    b"....BBBBBHHH..",
    b"...BBBBBBBHHH.",
    b"..BBBBBBBBBHH.",
    b"..BBBBBBBBBBH.",
    b".BBBBBbbbbbbb.",
    b".BBBbbBBH.....",
    b".bbbBBBBH.....",
    b"..BBBBBbb.....",
    b"..BBbbbBH.....",
    b"..bbBBBBH.....",
    b"...BBBbb......",
    b"...bbb........",
];
const CAPE_ICON: [&[u8; 14]; 14] = [
    b".....BHHB.....",
    b"....SSWWWW....",
    b"...SSSSWWWW...",
    b"...SSSSSWWW...",
    b"...SSSSSWWW...",
    b"..SSSSSSWWWW..",
    b"..SSSSSSSWWW..",
    b"..SSSSSSSWWW..",
    b"..SSSS.SSWWWW.",
    b".SSSSS.SSSWWW.",
    b".SSSSS..SSWWW.",
    b".SSS.S..SSWWWW",
    b".SS......SS.WW",
    b".S.......S...W",
];

const THROUGH_ICON: [&[u8; 14]; 14] = [
    b"..............",
    b".........SWW..",
    b"........SWW...",
    b".......SWW....",
    b"T.T.T..SWW....",
    b"......SWW.....",
    b".TT.TTTSWTTT..",
    b".TTTTTTTTTTTT.",
    b".TT.TTTTTTTT..",
    b"....SWW.......",
    b"T.T.SW........",
    b"...SWW........",
    b"..SWW.........",
    b"..............",
];
const SLING_ICON: [&[u8; 14]; 14] = [
    b"..............",
    b".......ooo....",
    b"......oOOOo...",
    b".....oOOHOOo..",
    b".....oOHHOOo..",
    b"..W..oOOOOOo..",
    b"..WW..oOOOoW..",
    b"..SW...ooo.W..",
    b"..SW......SW..",
    b"..SSW....SWW..",
    b"...SSWWWWSW...",
    b"....SSSSSW....",
    b"......SW......",
    b"......SW......",
];

//? The book: the grid its pages lie in on the left leaf, a part of it to a row.
const CELL: Vec2 = Vec2::new(36.0, 32.0);
const CELL_GAP: Vec2 = Vec2::new(5.0, 9.0);
//? On the right leaf: the drawing, and how wide the words run under it.
const DRAWING: Vec2 = Vec2::new(340.0, 66.0);
const WORDS: f32 = 2.0 * crate::art::book::W as f32;
const BINDING: f32 = VIEW.x / 2.0;

//? The right half of the tree and of the settings: what is chosen, spelled out.
const DETAIL: Spot = (Vec2::new(404.0, 60.0), Vec2::new(196.0, 248.0));
const RING_NAMES_X: f32 = 342.0;

const ROW: Vec2 = Vec2::new(330.0, 19.0);
const ROW_X: f32 = 44.0;
//? A volume's ten marks.
const MARK: Vec2 = Vec2::new(7.0, 9.0);
const MARK_GAP: f32 = 3.0;

fn marks_x() -> f32 {
    ROW_X + ROW.x - 12.0 - 10.0 * (MARK.x + MARK_GAP) + MARK_GAP
}

fn volume(item: Item) -> bool {
    matches!(item, Item::Master | Item::Music | Item::Effects)
}

//? What a setting is for, where its name does not say it.
fn about(item: Item) -> &'static str {
    match item {
        Item::Master => "EVERYTHING TOGETHER.",
        Item::Music => "THE SCORE, AND THE DRONE UNDER EACH FLOOR.",
        Item::Effects => "BLOWS, BELLS, STEPS AND MACHINES.",
        Item::Fullscreen => "THE WHOLE SCREEN, OR A WINDOW.",
        Item::Shake => "THE VIEW JOLTS UNDER HEAVY BLOWS.",
        Item::Fps => "FRAMES PER SECOND, IN THE TOP RIGHT CORNER.",
        Item::BeatCue => "A LIGHT ON EVERY BEAT OF A FIGHT, FOR PLAYING WITHOUT SOUND.",
        Item::Counter => "BLOWS ANSWERED AND DEATHS, IN THE CORNER.",
        Item::GamepadXy => "THE X AND Y BUTTONS ON A GAMEPAD. AUTO GOES BY THE PAD AND ITS DRIVER.",
        _ => "",
    }
}

//? `text` in lines no wider than `width`.
fn wrap(text: &str, width: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().expect("one line to start with");
        let longer = if last.is_empty() {
            word.to_string()
        } else {
            format!("{last} {word}")
        };
        if last.is_empty() || Font::width(&longer, 1.0) <= width {
            *last = longer;
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}

fn within(p: Vec2, (at, size): Spot) -> bool {
    p.x >= at.x && p.y >= at.y && p.x < at.x + size.x && p.y < at.y + size.y
}

//? The spot nearest to `from` that way, straight ahead before off to the side.
fn nearest(spots: &[Spot], from: usize, way: (i32, i32)) -> Option<usize> {
    let middle = |i: usize| spots[i].0 + spots[i].1 * 0.5;
    let way = Vec2::new(way.0 as f32, way.1 as f32);
    let cost = |i: usize| {
        let to = middle(i) - middle(from);
        let ahead = to.dot(way);
        (ahead > 1.0).then(|| ahead + 2.0 * (to - way * ahead).length())
    };
    (0..spots.len())
        .filter(|&i| i != from)
        .filter_map(|i| cost(i).map(|c| (i, c)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

//? The tabs along the top, left to right. From the title there is no descent to look at, no
//? book before a page of it is open, and no floors until one is finished.
fn tabs(from: Opened, finished: u8, book: bool) -> Vec<(Page, Spot)> {
    let pages: &[Page] = match (from, finished) {
        (Opened::Title, 0) if book => &[Page::Book, Page::Settings],
        (Opened::Title, 0) => &[Page::Settings],
        (Opened::Title, _) if book => &[Page::Book, Page::Floors, Page::Settings],
        (Opened::Title, _) => &[Page::Floors, Page::Settings],
        _ => &Page::ALL,
    };
    let wide = 116.0;
    let gap = 8.0;
    let all = pages.len() as f32 * (wide + gap) - gap;
    pages
        .iter()
        .enumerate()
        .map(|(i, &page)| {
            let x = ((VIEW.x - all) / 2.0 + i as f32 * (wide + gap)).round();
            (page, (Vec2::new(x, 11.0), Vec2::new(wide, 22.0)))
        })
        .collect()
}

impl Menus {
    pub fn load_pages(&mut self, ctx: &mut Context<JourneyAction>) {
        self.pages.art = Some(PagesArt::new(ctx));
    }

    //? Opened in play it is where she left it; the plates and the title say which page.
    pub(crate) fn open_pages(&mut self, page: Option<Page>, tree: Tree, floor: Option<usize>) {
        self.pages.tree = Some(tree);
        self.pages.deaf = 0.3;
        //? The move whose point she has just found, or has not used yet, is the one chosen.
        let waits = |n: &Node| {
            let p = tree.purse;
            p.found.has(n.mv) && p.can_tune(tree.tuned, n.mv)
        };
        if let Some(i) = NODES.iter().position(waits) {
            self.pages.at[Page::Tree as usize] = i;
        }
        self.pages.floor = floor;
        self.pages.sure = false;
        self.pages.at[Page::Floors as usize] = floor.unwrap_or(0);
        self.pages.page = page.unwrap_or(self.pages.page);
        self.ignore_held_stick();
    }

    pub(crate) fn on_the_tree(&self) -> bool {
        self.pages.page == Page::Tree
    }

    pub(crate) fn show_tree(&mut self, tree: Tree) {
        self.pages.tree = Some(tree);
    }

    fn rows(&self) -> Vec<Item> {
        self.items(Screen::Pages { from: Opened::Play })
    }

    //? The places on a page, in the order they are counted.
    fn spots(&self, page: Page) -> Vec<Spot> {
        match page {
            Page::Tree => NODES
                .iter()
                .map(|n| (n.ring.at(n.u) - Vec2::splat(NODE / 2.0), Vec2::splat(NODE)))
                .collect(),
            Page::Book => {
                let step = CELL + CELL_GAP;
                let wide = ACROSS as f32 * step.x - CELL_GAP.x;
                let x0 = BINDING - LEAF.x + ((LEAF.x - wide) / 2.0).round() - 4.0;
                (0..ENTRIES.len())
                    .map(|i| {
                        let cell = Vec2::new((i % ACROSS) as f32, (i / ACROSS) as f32);
                        //* Five rows: hers lies at the end of the last.
                        (Vec2::new(x0, 80.0) + step * cell, CELL)
                    })
                    .collect()
            }
            Page::Floors => (0..FLOOR_NAMES.len())
                .map(|i| (Vec2::new(ROW_X, 50.0 + i as f32 * (STOREY.y + 6.0)), STOREY))
                .collect(),
            Page::Settings => {
                let mut y = 62.0;
                self.rows()
                    .iter()
                    .map(|item| {
                        //* A gap between the sounds, the picture and the rest.
                        if matches!(item, Item::BeatCue)
                            || *item == Item::Fullscreen
                            || *item == Item::Shake && !self.rows().contains(&Item::Fullscreen)
                        {
                            y += 12.0;
                        }
                        let at = Vec2::new(ROW_X, y);
                        y += ROW.y + 7.0;
                        (at, ROW)
                    })
                    .collect()
            }
        }
    }

    pub(crate) fn pages_input(
        &mut self,
        from: Opened,
        ctx: &Context<JourneyAction>,
        audio: &mut Vec<AudioEvent>,
    ) -> Option<Choice> {
        let input = &ctx.input;
        let tabs = tabs(from, self.finished, self.book.any());
        let click = input.is_mouse_just_pressed(MouseBinding::Left);
        let cursor = input.cursor();

        //? The shoulder buttons parry and throw the hook in play; here they turn the page.
        let shoulder = |a: JourneyAction| self.gamepad && input.is_action_just_pressed(a);
        let mut turn = 0;
        if input.is_key_just_pressed(Key::Q) || shoulder(JourneyAction::Block) {
            turn -= 1;
        }
        if input.is_key_just_pressed(Key::E) || shoulder(JourneyAction::Grapple) {
            turn += 1;
        }
        let here = tabs
            .iter()
            .position(|(p, _)| *p == self.pages.page)
            .unwrap_or(0);
        let mut to = (here as i32 + turn).clamp(0, tabs.len() as i32 - 1) as usize;
        if click
            && let Some(i) = tabs
                .iter()
                .position(|t| cursor.is_some_and(|c| within(c, t.1)))
        {
            to = i;
        }
        if to != here {
            self.pages.page = tabs[to].0;
            self.pages.sure = false;
            audio.push(AudioEvent::MenuNote(4 + to as u8));
            return None;
        }

        let back = input.is_key_just_pressed(Key::Escape)
            || input.is_action_just_pressed(JourneyAction::Back)
            || input.is_action_just_pressed(JourneyAction::Pages)
            || input.is_mouse_just_pressed(MouseBinding::Right)
            || input.is_button_just_pressed(GamepadButton::Start);
        if back {
            audio.push(AudioEvent::MenuNote(0));
            //* The first thing to go back on is a floor chosen but not yet begun.
            if std::mem::take(&mut self.pages.sure) {
                return None;
            }
            return Some(Choice::Back);
        }

        let pressed = |a: JourneyAction| i32::from(input.is_action_just_pressed(a));
        let keys = (
            pressed(JourneyAction::MoveRight) - pressed(JourneyAction::MoveLeft),
            pressed(JourneyAction::MoveDown) - pressed(JourneyAction::MoveUp),
        );
        let held = [
            JourneyAction::MoveLeft,
            JourneyAction::MoveRight,
            JourneyAction::MoveUp,
            JourneyAction::MoveDown,
        ]
        .iter()
        .any(|&a| input.is_action_pressed(a));
        let way = if held {
            keys
        } else {
            self.stick_step(input.get_move_x(), input.get_move_y(), ctx.delta_time)
        };

        let page = self.pages.page;
        let spots = self.spots(page);
        let under = cursor.and_then(|c| spots.iter().position(|s| within(c, *s)));
        let now = self.pages.at[page as usize].min(spots.len() - 1);
        let mut next = now;
        if (input.cursor_moved() || click)
            && let Some(i) = under
        {
            next = i;
        }
        //? On the settings left and right are for the value, not for going anywhere.
        let go = match (page, way) {
            (Page::Settings, (_, 0)) | (_, (0, 0)) => None,
            (_, (0, y)) => Some((0, y)),
            (_, (x, _)) => Some((x, 0)),
        };
        if let Some(i) = go.and_then(|go| nearest(&spots, now, go)) {
            next = i;
        }
        self.pages.at[page as usize] = next;
        if next != now {
            self.pages.sure = false;
            audio.push(AudioEvent::MenuNote(self.note(page, next)));
        }
        self.pages.deaf = (self.pages.deaf - ctx.delta_time).max(0.0);
        let heard = self.pages.deaf == 0.0;
        let confirm = heard
            && (input.is_action_just_pressed(JourneyAction::Jump)
                || input.is_key_just_pressed(Key::Enter));
        let clicked = heard && click && under == Some(next);
        //? A click on a move not chosen yet only chooses it.
        if page == Page::Tree && (confirm || clicked && next == now) {
            let mv = NODES[next].mv;
            let tree = self.pages.tree?;
            let can = tree.here && (tree.tuned.has(mv) || tree.purse.can_tune(tree.tuned, mv));
            if !can {
                audio.push(AudioEvent::MenuNote(0));
                return None;
            }
            return Some(Choice::Tune(mv));
        }
        if page == Page::Floors && (confirm || clicked) {
            let floor = next as u8;
            if !self.reached(floor) {
                audio.push(AudioEvent::MenuNote(0));
                return None;
            }
            //? It ends the descent under way, so it asks once.
            if self.under_way(from) && !self.pages.sure {
                self.pages.sure = true;
                audio.push(AudioEvent::MenuNote(3));
                return None;
            }
            audio.push(AudioEvent::MenuNote(7));
            return Some(Choice::StartFloor(floor));
        }
        if page != Page::Settings {
            return None;
        }

        let item = self.rows()[next];
        let before = self.settings;
        if volume(item) {
            //* A click on the marks sets it there.
            let mark = cursor
                .filter(|_| clicked)
                .map(|c| ((c.x - marks_x()) / (MARK.x + MARK_GAP)).floor() as i32 + 1)
                .filter(|m| (0..=10).contains(m));
            let level = match item {
                Item::Master => self.settings.master,
                Item::Music => self.settings.music,
                _ => self.settings.effects,
            };
            self.adjust(item, mark.map_or(way.0, |m| m - i32::from(level)));
        } else if way.0 != 0 || confirm || clicked {
            self.adjust(item, 1);
        }
        if self.settings == before {
            return None;
        }
        let note = match item {
            Item::Master => self.settings.master * 7 / 10,
            Item::Music => self.settings.music * 7 / 10,
            Item::Effects => self.settings.effects * 7 / 10,
            _ => 5,
        };
        audio.push(AudioEvent::MenuNote(note));
        Some(Choice::Changed)
    }

    fn under_way(&self, from: Opened) -> bool {
        from != Opened::Title || self.can_continue
    }

    //? What a place sounds like: the rings ring their own heights, the rest go down a scale.
    fn note(&self, page: Page, i: usize) -> u8 {
        match page {
            Page::Tree => 6 - NODES[i].ring as u8,
            Page::Book => 6 - (i / ACROSS) as u8,
            Page::Floors | Page::Settings => 5 - (i % 6) as u8,
        }
    }

    pub(crate) fn draw_pages(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        from: Opened,
        camera: Vec2,
        time: f32,
    ) {
        let Some(art) = &self.pages.art else {
            return;
        };
        art.draw_face(ctx, camera);
        self.draw_tabs(ctx, font, from, camera);
        match self.pages.page {
            Page::Tree => self.draw_tree(ctx, font, art, camera, time),
            Page::Book => self.draw_book(ctx, font, art, camera, time),
            Page::Floors => self.draw_floors(ctx, font, art, from, camera, time),
            Page::Settings => self.draw_settings(ctx, font, camera, time),
        }

        //? Prompts along the foot of the face.
        let mut prompts = vec![(Button::Back, "BACK")];
        if self.pages.page == Page::Settings {
            prompts.insert(0, (Button::Change, "CHANGE"));
        }
        self.prompts(ctx, font, camera, VIEW, &prompts);
    }

    //? What the buttons do, along the foot of a slab at `slab`.
    fn prompts(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        slab: Vec2,
        size: Vec2,
        prompts: &[(Button, &str)],
    ) {
        let wide = |(b, t): &(Button, &str)| {
            button_width(*b, self.gamepad) + 4.0 + Font::width(t, 1.0) + 14.0
        };
        let total = prompts.iter().map(wide).sum::<f32>() - 14.0;
        let mut x = ((size.x - total) / 2.0).round();
        for p in prompts {
            let at = slab + Vec2::new(x, size.y - 22.0);
            let bw = draw_button(ctx, font, at, p.0, self.gamepad, 1.0);
            font.draw(ctx, p.1, at + Vec2::new(bw + 4.0, 2.0), 1.0, TEXT_LIT, 1.0);
            x += wide(p);
        }
    }

    //? The pause board: a smaller slab of the same casting, let down on its chains. A bell on
    //? the left, turning; what can be chosen on the right, as on the settings page.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_pause(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        name: &str,
        slab: Vec2,
        rows: &[Spot],
        names: &[&str],
        time: f32,
    ) {
        let Some(art) = &self.pages.art else {
            return;
        };
        art.draw_hanging(ctx, slab, true);
        let tab = Vec2::new(116f32.max(Font::width(name, 2.0) + 20.0).round(), 22.0);
        let at = slab + Vec2::new(((PAUSE.x - tab.x) / 2.0).round(), 11.0);
        draw_name(ctx, font, name, at, tab, true);
        art.draw_turning(ctx, slab + PAUSE_BELL, time / BELL_TURN, 1.0);
        let rule = Vec2::new(PAUSE_RULE, PAUSE_FIELD.y + 12.0);
        let long = Vec2::new(1.0, PAUSE_FIELD.h - 24.0);
        rect(ctx, slab + rule, long, FRAME, 0.7);
        for (i, ((at, size), label)) in rows.iter().zip(names).enumerate() {
            let on = i == self.index;
            plate(ctx, *at, *size, on, 1.0);
            let colour = if on { TEXT_LIT } else { TEXT };
            font.draw(ctx, label, *at + Vec2::new(14.0, 6.0), 1.0, colour, 1.0);
            if on {
                frame_chosen(ctx, *at, *size, time);
            }
        }
        let prompts = [(Button::Confirm, "CHOOSE"), (Button::Back, "BACK")];
        self.prompts(ctx, font, slab, PAUSE, &prompts);
    }

    //? The benchmark's results on the pause board: its figures down the right, and one plate
    //? at the foot that leads back to the workshop.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_results(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        slab: Vec2,
        lines: &[(&str, String)],
        by_floor: &[(&str, String)],
        rows: &[Spot],
        names: &[&str],
        time: f32,
    ) {
        let Some(art) = &self.pages.art else {
            return;
        };
        art.draw_hanging(ctx, slab, by_floor.is_empty());
        let name = "RESULTS";
        let tab = Vec2::new(116f32.max(Font::width(name, 2.0) + 20.0).round(), 22.0);
        let at = slab + Vec2::new(((PAUSE.x - tab.x) / 2.0).round(), 11.0);
        draw_name(ctx, font, name, at, tab, true);
        //? Each floor's frame rate where the bell hangs on the pause board.
        if by_floor.is_empty() {
            art.draw_turning(ctx, slab + PAUSE_BELL, time / BELL_TURN, 1.0);
        } else {
            let left = slab.x + PAUSE_FIELD.x + 14.0;
            let right = slab.x + PAUSE_RULE - 14.0;
            let top = slab.y + PAUSE_FIELD.y + 14.0;
            let dim = mix(TEXT_DIM, TEXT, 0.4);
            let what = if crate::workshop::CAPPED {
                "MS BY FLOOR"
            } else {
                "FPS BY FLOOR"
            };
            font.draw(ctx, what, Vec2::new(left, top), 1.0, dim, 1.0);
            for (i, (label, value)) in by_floor.iter().enumerate() {
                let y = top + (i as f32 + 1.5) * RESULT_STEP;
                font.draw(ctx, label, Vec2::new(left, y), 1.0, TEXT, 1.0);
                let x = (right - Font::width(value, 1.0)).round();
                font.draw(ctx, value, Vec2::new(x, y), 1.0, TEXT_LIT, 1.0);
            }
        }
        let rule = Vec2::new(PAUSE_RULE, PAUSE_FIELD.y + 12.0);
        let long = Vec2::new(1.0, PAUSE_FIELD.h - 24.0);
        rect(ctx, slab + rule, long, FRAME, 0.7);
        let left = slab.x + PAUSE_RULE + 14.0;
        let right = slab.x + PAUSE_FIELD.x + PAUSE_FIELD.w - 14.0;
        for (i, (label, value)) in lines.iter().enumerate() {
            let y = slab.y + PAUSE_FIELD.y + 14.0 + i as f32 * RESULT_STEP;
            font.draw(ctx, label, Vec2::new(left, y), 1.0, TEXT, 1.0);
            let x = (right - Font::width(value, 1.0)).round();
            font.draw(ctx, value, Vec2::new(x, y), 1.0, TEXT_LIT, 1.0);
        }
        for (i, ((at, size), label)) in rows.iter().zip(names).enumerate() {
            let on = i == self.index;
            plate(ctx, *at, *size, on, 1.0);
            let colour = if on { TEXT_LIT } else { TEXT };
            font.draw(ctx, label, *at + Vec2::new(14.0, 6.0), 1.0, colour, 1.0);
            if on {
                frame_chosen(ctx, *at, *size, time);
            }
        }
        let prompts = [(Button::Confirm, "CHOOSE"), (Button::Back, "BACK")];
        self.prompts(ctx, font, slab, PAUSE, &prompts);
    }

    fn draw_tabs(&self, ctx: &mut Context<JourneyAction>, font: &Font, from: Opened, camera: Vec2) {
        let tabs = tabs(from, self.finished, self.book.any());
        for (page, (at, size)) in &tabs {
            draw_name(
                ctx,
                font,
                page.name(),
                camera + *at,
                *size,
                *page == self.pages.page,
            );
        }
        if tabs.len() > 1 {
            let first = tabs[0].1;
            let last = tabs[tabs.len() - 1].1;
            let w = button_width(Button::PageBack, self.gamepad);
            for (b, x) in [
                (Button::PageBack, first.0.x - 14.0 - w),
                (Button::PageOn, last.0.x + last.1.x + 14.0),
            ] {
                let at = camera + Vec2::new(x, first.0.y + 6.0);
                draw_button(ctx, font, at, b, self.gamepad, 1.0);
            }
        }
    }

    fn draw_tree(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        art: &PagesArt,
        camera: Vec2,
        time: f32,
    ) {
        let Some(tree) = self.pages.tree else {
            return;
        };
        let a = tree.tuned;
        let lit = Ring::ALL.map(|r| NODES.iter().any(|n| n.ring == r && a.has(n.mv)));
        art.draw_bell(ctx, camera, lit);
        let chosen = self.pages.at[0].min(NODES.len() - 1);
        for (i, ring) in Ring::ALL.into_iter().enumerate() {
            //* A hairline from the wall to the ring's name.
            let x = ring.outside() + 3.0;
            let y = ring.y();
            let long = (RING_NAMES_X - 5.0 - x).max(0.0);
            let colour = if lit[i] {
                TEXT
            } else {
                mix(TEXT_DIM, TEXT, 0.3)
            };
            rect(
                ctx,
                camera + Vec2::new(x, y),
                Vec2::new(long, 1.0),
                FRAME,
                0.8,
            );
            let at = camera + Vec2::new(RING_NAMES_X, y - 3.0);
            font.draw(ctx, ring.name(), at, 1.0, colour, 1.0);
        }
        for (i, (node, (at, _))) in NODES.iter().zip(self.spots(Page::Tree)).enumerate() {
            draw_node(ctx, camera + at, node.mv, a.has(node.mv));
            if !a.has(node.mv) {
                //? Its price under it, bright once she can pay it.
                let price = tree.purse.price(node.mv);
                let wide = f32::from(price) * 5.0 - 1.0;
                let x = ((NODE - wide) / 2.0).round();
                for k in 0..price {
                    let p = camera + at + Vec2::new(x + f32::from(k) * 5.0, NODE + 3.0);
                    rect(ctx, p - Vec2::ONE, Vec2::splat(6.0), rgb(10, 7, 8), 1.0);
                    let c = if tree.purse.can_tune(a, node.mv) {
                        TEXT_LIT
                    } else {
                        rgb(96, 84, 80)
                    };
                    rect(ctx, p, Vec2::splat(4.0), c, 1.0);
                }
            }
            if i == chosen {
                frame_chosen(ctx, camera + at, Vec2::splat(NODE), time);
            }
        }

        let node = &NODES[chosen];
        let own = a.has(node.mv);
        let y = detail(ctx, font, camera, node.name, node.does, own);
        let left = camera.x + DETAIL.0.x + 12.0;
        let mut at = Vec2::new(left, y + 10.0);
        if own {
            let w = draw_button(ctx, font, at, node.button, self.gamepad, 1.0);
            let words = at + Vec2::new(w + 5.0, 2.0);
            font.draw(ctx, node.verb, words, 1.0, TEXT, 1.0);
            at.y += 20.0;
        }
        let needs = node.mv.needs().filter(|n| !own && !a.has(*n));
        if let Some(needs) = NODES.iter().find(|n| Some(n.mv) == needs) {
            let words = format!("NOTHING WITHOUT {}", needs.name);
            let dim = mix(TEXT_DIM, TEXT, 0.3);
            font.draw(ctx, &words, at, 1.0, dim, 1.0);
        }
        let verb = match (own, tree.purse.can_tune(a, node.mv)) {
            (true, _) => "UNDO",
            (_, true) => "TUNE",
            _ => "",
        };
        if !verb.is_empty() && tree.here {
            let w = draw_button(ctx, font, at, Button::Confirm, self.gamepad, 1.0);
            let words = at + Vec2::new(w + 5.0, 2.0);
            font.draw(ctx, verb, words, 1.0, TEXT_LIT, 1.0);
        } else if !verb.is_empty() {
            let dim = mix(TEXT_DIM, TEXT, 0.3);
            font.draw(ctx, "TUNED AT A SHRINE", at, 1.0, dim, 1.0);
        }

        //? What she has to spend: a fork for every point.
        let free = tree.purse.free(a);
        let at = Vec2::new(left, camera.y + DETAIL.0.y + DETAIL.1.y - 26.0);
        let wide = DETAIL.1.x - 20.0;
        rect(
            ctx,
            at - Vec2::new(0.0, 10.0),
            Vec2::new(wide, 1.0),
            FRAME,
            1.0,
        );
        for k in 0..free {
            draw_fork(ctx, at + Vec2::new(f32::from(k) * 16.0, 0.0));
        }
    }

    fn draw_book(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        art: &PagesArt,
        camera: Vec2,
        time: f32,
    ) {
        let top = FIELD.y + 12.0;
        art.draw_leaf(ctx, camera + Vec2::new(BINDING - LEAF.x, top), false);
        art.draw_leaf(ctx, camera + Vec2::new(BINDING, top), true);
        //? Three rings hold the leaves together.
        for y in [38.0, 124.0, 210.0] {
            let at = camera + Vec2::new(BINDING - 7.0, top + y);
            rect(ctx, at - Vec2::ONE, Vec2::new(16.0, 7.0), BOARD, 1.0);
            rect(ctx, at, Vec2::new(14.0, 5.0), rgb(92, 84, 88), 1.0);
            rect(ctx, at, Vec2::new(14.0, 1.0), rgb(168, 158, 158), 1.0);
        }
        let chosen = self.pages.at[1].min(ENTRIES.len() - 1);
        for (i, (at, size)) in self.spots(Page::Book).into_iter().enumerate() {
            let at = camera + at;
            //* Sunk a little into the sheet, with nothing in it till she has met it.
            rect(ctx, at, size, rgb(0, 0, 0), 0.22);
            if self.book.has(ENTRIES[i].leaf) {
                art.draw_glance(ctx, at, i);
            }
            rect(ctx, at, Vec2::new(size.x, 1.0), PLATE_BOTTOM, 0.9);
            rect(ctx, at, Vec2::new(1.0, size.y), PLATE_BOTTOM, 0.9);
            let foot = at + Vec2::new(0.0, size.y - 1.0);
            rect(ctx, foot, Vec2::new(size.x, 1.0), PLATE_TOP, 0.6);
            if i == chosen {
                frame_chosen(ctx, at, size, time);
            }
        }
        let page = &ENTRIES[chosen];
        if !self.book.has(page.leaf) {
            return;
        }
        let at = camera + DRAWING;
        let size = Vec2::new(WORDS, 2.0 * crate::art::book::H as f32);
        rect(
            ctx,
            at - Vec2::ONE,
            size + Vec2::splat(2.0),
            PLATE_BOTTOM,
            1.0,
        );
        let foot = at + Vec2::new(0.0, size.y);
        rect(ctx, foot, Vec2::new(size.x, 1.0), PLATE_TOP, 0.8);
        art.draw_drawing(ctx, at, chosen);
        let mut y = at.y + size.y + 9.0;
        font.draw(ctx, page.name, Vec2::new(at.x, y), 2.0, TEXT_LIT, 1.0);
        y += 23.0;
        for line in wrap(page.words, WORDS) {
            font.draw(ctx, &line, Vec2::new(at.x, y), 1.0, TEXT_LIT, 1.0);
            y += 12.0;
        }
    }

    fn draw_floors(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        art: &PagesArt,
        from: Opened,
        camera: Vec2,
        time: f32,
    ) {
        let chosen = self.pages.at[Page::Floors as usize].min(FLOOR_NAMES.len() - 1);
        for (i, (at, size)) in self.spots(Page::Floors).into_iter().enumerate() {
            let at = camera + at;
            let reached = self.reached(i as u8);
            art.draw_storey(ctx, at, reached.then_some(i));
            if i != chosen {
                rect(
                    ctx,
                    at,
                    size,
                    rgb(0, 0, 0),
                    if reached { 0.35 } else { 0.0 },
                );
            } else {
                frame_chosen(ctx, at, size, time);
            }
            //? Where she is: a light of hers beside the window.
            if self.pages.floor == Some(i) && self.under_way(from) {
                let p = at + Vec2::new(-11.0, (size.y / 2.0).round() - 2.0);
                rect(ctx, p - Vec2::ONE, Vec2::splat(6.0), BOARD, 1.0);
                rect(ctx, p, Vec2::splat(4.0), TUNER_BLUE, 1.0);
            }
        }
        if !self.reached(chosen as u8) {
            detail(ctx, font, camera, "", "", false);
            return;
        }
        let words = if self.pages.sure {
            "THIS DESCENT ENDS, AND A NEW ONE BEGINS HERE."
        } else {
            ""
        };
        let y = detail(ctx, font, camera, FLOOR_NAMES[chosen], words, true);
        let at = Vec2::new(camera.x + DETAIL.0.x + 12.0, y + 10.0);
        let w = draw_button(ctx, font, at, Button::Confirm, self.gamepad, 1.0);
        let verb = if self.pages.sure {
            "BEGIN"
        } else {
            "START HERE"
        };
        font.draw(ctx, verb, at + Vec2::new(w + 5.0, 2.0), 1.0, TEXT, 1.0);
    }

    fn draw_settings(
        &self,
        ctx: &mut Context<JourneyAction>,
        font: &Font,
        camera: Vec2,
        time: f32,
    ) {
        let rows = self.rows();
        let chosen = self.pages.at[Page::Settings as usize].min(rows.len() - 1);
        for (i, (item, (at, size))) in rows.iter().zip(self.spots(Page::Settings)).enumerate() {
            let on = i == chosen;
            let at = camera + at;
            plate(ctx, at, size, on, 1.0);
            let colour = if on { TEXT_LIT } else { TEXT };
            let (name, value) = self.label(*item);
            font.draw(ctx, name, at + Vec2::new(14.0, 6.0), 1.0, colour, 1.0);
            let level = value.as_ref().and_then(|v| v.parse::<i32>().ok());
            if let Some(level) = level {
                let x0 = camera.x + marks_x();
                for k in 0..10 {
                    let m = Vec2::new(x0 + k as f32 * (MARK.x + MARK_GAP), at.y + 5.0);
                    rect(ctx, m, MARK, PLATE_BOTTOM, 1.0);
                    if k < level {
                        let c = if on { TEXT_LIT } else { TITLE_COLOUR };
                        rect(ctx, m, MARK - Vec2::ONE, c, 1.0);
                    }
                }
            } else if let Some(v) = value {
                let x = at.x + size.x - 12.0 - Font::width(&v, 1.0);
                let c = if v == "OFF" {
                    scale(colour, 0.7)
                } else {
                    colour
                };
                font.draw(ctx, &v, Vec2::new(x, at.y + 6.0), 1.0, c, 1.0);
            }
            if on {
                frame_chosen(ctx, at, size, time);
            }
        }
        let item = rows[chosen];
        detail(ctx, font, camera, self.label(item).0, about(item), true);
    }
}

//? A page's name on the rim, `at` the top left of its tab. The open one stands in the field's
//? own dark, run down into it.
fn draw_name(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    name: &str,
    at: Vec2,
    size: Vec2,
    open: bool,
) {
    if open {
        let deep = Vec2::new(size.x, FIELD.y - 11.0 + 1.0);
        rect(ctx, at, deep, rgb(24, 18, 19), 1.0);
        rect(ctx, at, Vec2::new(size.x, 1.0), PLATE_BOTTOM, 1.0);
        for x in [-1.0, size.x] {
            let side = at + Vec2::new(x, 0.0);
            let c = if x < 0.0 { PLATE_BOTTOM } else { PLATE_TOP };
            rect(ctx, side, Vec2::new(1.0, deep.y), c, 1.0);
        }
    }
    let x = at.x + ((size.x - Font::width(name, 2.0)) / 2.0).round();
    let (colour, a) = if open {
        (TEXT_LIT, 1.0)
    } else {
        (TITLE_COLOUR, 0.75)
    };
    font.draw(ctx, name, Vec2::new(x, at.y + 5.0), 2.0, colour, a);
}

//? Where the pause board and its rows are on the screen.
pub(crate) fn pause_spots(rows: usize) -> (Vec2, Vec<Spot>) {
    let slab = ((VIEW - PAUSE) / 2.0).round();
    let left = PAUSE_RULE + 14.0;
    let size = Vec2::new(PAUSE_FIELD.x + PAUSE_FIELD.w - 14.0 - left, ROW.y);
    let step = ROW.y + 14.0;
    let tall = rows as f32 * step - 14.0;
    let top = PAUSE_FIELD.y + ((PAUSE_FIELD.h - tall) / 2.0).round();
    let rows = (0..rows)
        .map(|i| (slab + Vec2::new(left, top + i as f32 * step), size))
        .collect();
    (slab, rows)
}

//? Space between the lines of the benchmark's results.
const RESULT_STEP: f32 = 13.0;

//? Where the results board is, and its one plate at the foot of the field.
pub(crate) fn results_spots() -> (Vec2, Vec<Spot>) {
    let (slab, rows) = pause_spots(1);
    let (at, size) = rows[0];
    let y = slab.y + PAUSE_FIELD.y + PAUSE_FIELD.h - 14.0 - size.y;
    (slab, vec![(Vec2::new(at.x, y), size)])
}

//? The tuner's hum round whatever is chosen: four corners, breathing.
fn frame_chosen(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, time: f32) {
    let hum = 0.75 + 0.25 * (time * 3.1).sin();
    let (w, h) = (size.x + 3.0, size.y + 3.0);
    let at = at - Vec2::splat(2.0);
    let long = 5.0;
    for (x, y) in [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)] {
        let left = if x > 0.0 { x - long + 1.0 } else { x };
        let top = if y > 0.0 { y - long + 1.0 } else { y };
        rect(
            ctx,
            at + Vec2::new(left, y),
            Vec2::new(long, 1.0),
            TUNER_BLUE,
            hum,
        );
        rect(
            ctx,
            at + Vec2::new(x, top),
            Vec2::new(1.0, long),
            TUNER_BLUE,
            hum,
        );
    }
}

//? The right hand side: a name, a rule under it, and a line or two. Returns where they end.
fn detail(
    ctx: &mut Context<JourneyAction>,
    font: &Font,
    camera: Vec2,
    name: &str,
    text: &str,
    own: bool,
) -> f32 {
    let (at, size) = (camera + DETAIL.0, DETAIL.1);
    rect(
        ctx,
        at - Vec2::new(8.0, 0.0),
        Vec2::new(1.0, size.y),
        FRAME,
        0.7,
    );
    let at = at + Vec2::new(12.0, 8.0);
    let (title, body) = if own {
        (TITLE_COLOUR, TEXT)
    } else {
        (mix(TEXT_DIM, TEXT, 0.5), mix(TEXT_DIM, TEXT, 0.3))
    };
    let wide = size.x - 20.0;
    if name.is_empty() {
        return at.y;
    }
    //* A long name takes two lines.
    let mut at = at;
    for (i, line) in wrap(name, wide / 2.0).iter().enumerate() {
        at.y += if i > 0 { 19.0 } else { 0.0 };
        font.draw(ctx, line, at, 2.0, title, 1.0);
    }
    rect(
        ctx,
        at + Vec2::new(0.0, 22.0),
        Vec2::new(wide, 1.0),
        FRAME,
        1.0,
    );
    let mut y = at.y + 33.0;
    if text.is_empty() {
        return y - 10.0;
    }
    for line in wrap(text, wide) {
        font.draw(ctx, &line, Vec2::new(at.x, y), 1.0, body, 1.0);
        y += 13.0;
    }
    y
}

//? A point: a tuning fork, standing.
pub(crate) fn draw_fork(ctx: &mut Context<JourneyAction>, at: Vec2) {
    for (y, row) in FORK.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            let c = match cell {
                b'W' => rgb(204, 216, 236),
                b'S' => rgb(120, 130, 156),
                _ => continue,
            };
            let p = at + Vec2::new(x as f32, y as f32);
            rect(ctx, p, Vec2::ONE, c, 1.0);
        }
    }
}

//? A move on its ring: its kit on a square stud, cold iron until it is hers.
fn draw_node(ctx: &mut Context<JourneyAction>, at: Vec2, mv: Move, own: bool) {
    let art = match mv {
        Move::Hook => &HOOK_ICON,
        Move::Dash => &GREAVE_ICON,
        Move::DownStrike => &PAULDRON_ICON,
        Move::Swing => &CAPE_ICON,
        Move::Through => &THROUGH_ICON,
        Move::Sling => &SLING_ICON,
        Move::Note => &NOTE_ICON,
    };
    let edge = if own { PLATE_TOP } else { rgb(74, 66, 68) };
    let side = Vec2::splat(NODE);
    rect(
        ctx,
        at - Vec2::ONE,
        side + Vec2::splat(2.0),
        rgb(10, 7, 8),
        1.0,
    );
    rect(ctx, at, side, edge, 1.0);
    rect(ctx, at + Vec2::ONE, side - Vec2::splat(2.0), BOARD, 1.0);
    for (y, row) in art.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            let c: Rgb = match cell {
                b'H' => TEXT_LIT,
                b'B' => TITLE_COLOUR,
                b'b' => FRAME,
                b'W' => rgb(204, 216, 236),
                b'S' => rgb(120, 130, 156),
                b'T' => TUNER_BLUE,
                b'O' => rgb(250, 140, 48),
                b'o' => rgb(178, 62, 24),
                _ => continue,
            };
            let c = if own {
                c
            } else {
                let grey = (c[0] + c[1] + c[2]) / 3.0 * 0.55;
                [grey, grey * 0.95, grey * 0.98]
            };
            let p = at + Vec2::new(3.0 + x as f32, 3.0 + y as f32);
            rect(ctx, p, Vec2::ONE, c, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_is_in_the_field_and_none_overlap() {
        let menus = Menus::new(false);
        for page in Page::ALL {
            let spots = menus.spots(page);
            for (i, (at, size)) in spots.iter().enumerate() {
                assert!(at.x >= FIELD.x && at.y >= FIELD.y, "{page:?} {i}");
                assert!(at.x + size.x <= FIELD.x + FIELD.w, "{page:?} {i}");
                assert!(at.y + size.y <= FIELD.y + FIELD.h, "{page:?} {i}");
                for (b, sb) in &spots[i + 1..] {
                    let apart = at.x + size.x <= b.x
                        || b.x + sb.x <= at.x
                        || at.y + size.y <= b.y
                        || b.y + sb.y <= at.y;
                    assert!(apart, "{page:?} {i}");
                }
            }
        }
    }

    #[test]
    fn every_place_can_be_reached_with_the_directions() {
        let menus = Menus::new(false);
        for page in Page::ALL {
            let spots = menus.spots(page);
            let mut seen = vec![false; spots.len()];
            let mut todo = vec![0];
            while let Some(i) = todo.pop() {
                if std::mem::replace(&mut seen[i], true) {
                    continue;
                }
                for way in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    todo.extend(nearest(&spots, i, way));
                }
            }
            assert!(seen.iter().all(|s| *s), "{page:?} {seen:?}");
        }
    }

    #[test]
    fn the_title_has_no_tree_and_the_book_once_it_is_begun() {
        assert_eq!(tabs(Opened::Title, 0, true)[0].0, Page::Book);
        assert_eq!(tabs(Opened::Title, 2, true).len(), 3);
        assert_eq!(tabs(Opened::Title, 0, false).len(), 1);
        assert_eq!(tabs(Opened::Title, 0, false)[0].0, Page::Settings);
        assert_eq!(tabs(Opened::Title, 1, false)[0].0, Page::Floors);
        assert_eq!(tabs(Opened::Pause, 0, false).len(), 4);
        let mut menus = Menus::new(false);
        let tree = Tree {
            tuned: Abilities::NONE,
            purse: Purse::new(0, [], false),
            here: false,
        };
        menus.open_pages(Some(Page::Settings), tree, None);
        assert_eq!(menus.pages.page, Page::Settings);
    }

    #[test]
    fn every_page_of_the_book_fits_its_leaf() {
        let foot = DRAWING.y + 2.0 * crate::art::book::H as f32 + 32.0;
        for e in &ENTRIES {
            assert!(Font::width(e.name, 2.0) <= WORDS, "{}", e.name);
            let lines = wrap(e.words, WORDS).len() as f32;
            assert!(
                foot + lines * 12.0 < FIELD.y + 12.0 + LEAF.y - 6.0,
                "{} {lines}",
                e.name
            );
            for ch in e.words.chars().filter(|c| !c.is_whitespace()) {
                assert!(crate::art::font::known(ch), "no {ch:?} in the font");
            }
        }
    }

    #[test]
    fn the_words_fit_beside_the_bell() {
        for n in &NODES {
            assert!(Font::width(n.name, 2.0) <= DETAIL.1.x - 12.0, "{}", n.name);
            assert!(wrap(n.does, DETAIL.1.x - 20.0).len() <= 5);
        }
        assert!(DETAIL.0.x + DETAIL.1.x < FIELD.x + FIELD.w);
    }
}
