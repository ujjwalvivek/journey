/**--------------------------------------------------------------------------------
 *!  What the game remembers between runs: settings and finished floors.
 *?  A few `key=value` lines. Natively in the user's config folder
 *?  (~/.config/strike-note/save.txt on Linux, %APPDATA%\strike-note on Windows);
 *?  on the web in localStorage. A missing or broken file means defaults.
 *?  JOURNEY_SAVE=path points it elsewhere (native).
 *--------------------------------------------------------------------------------**/
use crate::book::Open;
use crate::met::Met;
use crate::player::Move;
use crate::screens::GamepadSwap;
use crate::screens::Settings;

//? A descent under way: where CONTINUE picks it up.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Run {
    //* Which floor, 0 for the first.
    pub floor: usize,
    //? Shrines rung on it, in the order she rang them; she stands at the last.
    pub rung: Vec<usize>,
    //? Moves picked up on it. Those of the floors above come with the floor.
    pub taken: Vec<usize>,
    //? The moves she has tuned (tuning.rs). `None` is a floor started afresh, or a save from
    //? when a move was hers as soon as she found it: everything found so far.
    pub tuned: Option<Vec<Move>>,
    //? The workers met so far, on every floor of this descent.
    pub met: Met,
    pub tally: Tally,
}

//? Blows answered and deaths on this descent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally {
    pub parries: u32,
    pub deaths: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Saved {
    pub settings: Settings,
    pub run: Option<Run>,
    //? Floors finished, in order (0 = none yet).
    pub finished: u8,
    //? Pages of the Listener's book, open for good.
    pub book: Open,
}

impl Saved {
    pub fn to_text(&self) -> String {
        let s = &self.settings;
        let mut text = format!(
            "master={}\nmusic={}\neffects={}\nfullscreen={}\nshake={}\nfps={}\nbeat_cue={}\ncounter={}\ngamepad_xy={}\nfinished={}\n",
            s.master,
            s.music,
            s.effects,
            s.fullscreen,
            s.shake,
            s.fps,
            s.beat_cue,
            s.counter,
            s.gamepad_xy.to_text(),
            self.finished
        );
        text += &format!("book={}\n", self.book.to_text());
        if let Some(run) = &self.run {
            let list = |v: &[usize]| v.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
            text += &format!(
                "floor={}\nrung={}\ntaken={}\nentered={}\nspared={}\nkilled={}\nparries={}\ndeaths={}\n",
                run.floor,
                list(&run.rung),
                list(&run.taken),
                list(run.met.entered()),
                run.met.to_text(true),
                run.met.to_text(false),
                run.tally.parries,
                run.tally.deaths
            );
            if let Some(tuned) = &run.tuned {
                let names: Vec<_> = tuned.iter().map(|m| m.name()).collect();
                text += &format!("tuned={}\n", names.join(","));
            }
        }
        text
    }

    //? Unknown keys and bad values are skipped; what is missing keeps its default.
    pub fn from_text(text: &str) -> Self {
        let mut saved = Self::default();
        let (mut floor, mut rung, mut taken) = (None, Vec::new(), Vec::new());
        let mut tuned = None;
        let mut book = None;
        let mut met = Met::default();
        let mut tally = Tally::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            let num = || value.parse::<u8>().ok();
            let flag = || value.parse::<bool>().ok();
            let list = || {
                value
                    .split(',')
                    .filter_map(|v| v.trim().parse().ok())
                    .collect()
            };
            let s = &mut saved.settings;
            match key {
                "master" => s.master = num().map_or(s.master, |v| v.min(10)),
                "music" => s.music = num().map_or(s.music, |v| v.min(10)),
                "effects" => s.effects = num().map_or(s.effects, |v| v.min(10)),
                "fullscreen" => s.fullscreen = flag().unwrap_or(s.fullscreen),
                "shake" => s.shake = flag().unwrap_or(s.shake),
                "fps" => s.fps = flag().unwrap_or(s.fps),
                "beat_cue" => s.beat_cue = flag().unwrap_or(s.beat_cue),
                "counter" => s.counter = flag().unwrap_or(s.counter),
                "gamepad_xy" => {
                    if let Some(v) = GamepadSwap::from_text(value) {
                        s.gamepad_xy = v;
                    }
                }
                "parries" => tally.parries = value.parse().unwrap_or(0),
                "deaths" => tally.deaths = value.parse().unwrap_or(0),
                "finished" => saved.finished = num().unwrap_or(0).min(6),
                "book" => book = Some(Open::from_text(value)),
                "floor" => floor = value.parse::<usize>().ok(),
                "rung" => rung = list(),
                "taken" => taken = list(),
                "tuned" => {
                    let names = value.split(',');
                    tuned = Some(names.filter_map(|n| Move::from_name(n.trim())).collect());
                }
                "entered" => list().into_iter().for_each(|f| met.enter(f)),
                "spared" => met.read(value, true),
                "killed" => met.read(value, false),
                _ => {}
            }
        }
        saved.book = book.unwrap_or_else(|| Open::after(saved.finished));
        saved.run = floor.map(|floor| Run {
            floor,
            rung,
            taken,
            tuned,
            met,
            tally,
        });
        saved
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn path() -> Option<std::path::PathBuf> {
    //? JOURNEY_SAVE overrides the location (scripted tests keep away from the real save).
    if let Some(p) = std::env::var_os("JOURNEY_SAVE") {
        return Some(std::path::PathBuf::from(p));
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(std::path::PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
            })
    };
    base.map(|b| b.join("strike-note").join("save.txt"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Saved {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| Saved::from_text(&t))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn store(saved: &Saved) {
    let Some(p) = path() else {
        return;
    };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&p, saved.to_text()) {
        log::warn!("Could not save to {}: {e}", p.display());
    }
}

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "strike-note";

#[cfg(target_arch = "wasm32")]
pub fn load() -> Saved {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
        .map(|t| Saved::from_text(&t))
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
pub fn store(saved: &Saved) {
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item(STORAGE_KEY, &saved.to_text());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let mut saved = Saved::default();
        saved.settings.master = 3;
        saved.settings.beat_cue = true;
        saved.settings.counter = false;
        saved.settings.music = 4;
        saved.settings.gamepad_xy = crate::screens::GamepadSwap::On;
        saved.finished = 1;
        saved.book.open(crate::book::Leaf::Cat);
        assert_eq!(Saved::from_text(&saved.to_text()), saved);
        saved.run = Some(Run {
            floor: 1,
            rung: vec![0, 2],
            taken: Vec::new(),
            tuned: Some(vec![Move::Hook, Move::Swing]),
            tally: Tally {
                parries: 328,
                deaths: 277,
            },
            met: {
                let mut met = Met::default();
                met.enter(0);
                met.set(0, 3, true);
                met.set(1, 0, true);
                met.set(1, 2, false);
                met
            },
        });
        assert_eq!(Saved::from_text(&saved.to_text()), saved);
    }

    #[test]
    fn bad_lines_fall_back_to_defaults() {
        let saved = Saved::from_text("master=99\nshake=maybe\nnonsense\nfinished=x\n");
        assert_eq!(saved.settings.master, 10);
        assert!(saved.settings.shake);
        assert_eq!(saved.finished, 0);
    }

    #[test]
    fn saves_from_before_the_gamepad_setting_load() {
        let saved = Saved::from_text("master=7\nshake=false\nfinished=2\n");
        assert_eq!(saved.settings.master, 7);
        assert_eq!(saved.settings.gamepad_xy, crate::screens::GamepadSwap::Auto);
        let saved = Saved::from_text("gamepad_xy=sideways\n");
        assert_eq!(saved.settings.gamepad_xy, crate::screens::GamepadSwap::Auto);
    }
}
