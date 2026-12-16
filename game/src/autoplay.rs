/**--------------------------------------------------------------------------------
 *!  Scripted play for development (native only).
 *?  JOURNEY_SCRIPT=path runs a script of inputs counted in game ticks, skipping the
 *?  menus, and can save frames as PNG. Used to play the game from code: to check
 *?  how something looks or feels without a person at the keyboard.
 *?
 *?  Script lines, one per line, `#` starts a comment:
 *?    <tick> hold <Action>       hold an action (MoveRight, Jump, Attack, Block, Dash, Grapple, ...)
 *?                               or a key (Escape, Enter, F1)
 *?    <tick> release <Action>    let it go
 *?    <tick> tap <Action>        hold for 3 ticks
 *?    <tick> capture <name>      save the next frame as <name>.png
 *?    <tick> quit                close the game
 *?  Captures go to JOURNEY_CAPTURE_DIR, default "captures".
 *--------------------------------------------------------------------------------**/
use crate::input::JourneyAction;
use engine::{Context, GameAction, Key};
use std::path::PathBuf;

const TAP_TICKS: u64 = 3;

#[derive(Debug, Clone, PartialEq)]
enum Command {
    Hold(JourneyAction),
    Release(JourneyAction),
    HoldKey(Key),
    ReleaseKey(Key),
    Capture(String),
    Quit,
}

#[derive(Debug, Clone)]
pub struct Autoplay {
    //* Sorted by tick.
    events: Vec<(u64, Command)>,
    next: usize,
    capture_dir: PathBuf,
}

impl Autoplay {
    //? Load the script named by JOURNEY_SCRIPT, if any.
    pub fn from_env() -> Option<Self> {
        let path = std::env::var("JOURNEY_SCRIPT").ok()?;
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => {
                log::error!("JOURNEY_SCRIPT {path}: {e}");
                return None;
            }
        };
        let capture_dir = std::env::var("JOURNEY_CAPTURE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("captures"));
        match Self::parse(&text, capture_dir) {
            Ok(script) => {
                log::info!("Autoplay: {} events from {path}", script.events.len());
                Some(script)
            }
            Err(e) => {
                log::error!("JOURNEY_SCRIPT {path}: {e}");
                None
            }
        }
    }

    fn parse(text: &str, capture_dir: PathBuf) -> Result<Self, String> {
        let mut events = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let err = |msg: &str| format!("line {}: {msg}: {raw}", n + 1);
            let mut parts = line.split_whitespace();
            let tick: u64 = parts
                .next()
                .and_then(|t| t.parse().ok())
                .ok_or_else(|| err("expected a tick number first"))?;
            let verb = parts.next().ok_or_else(|| err("missing command"))?;
            let arg = parts.next();
            match verb {
                "hold" | "release" | "tap" => {
                    let name = arg.ok_or_else(|| err("missing action"))?;
                    let (down, up) = if let Some(action) = action_by_name(name) {
                        (Command::Hold(action), Command::Release(action))
                    } else if let Some(key) = key_by_name(name) {
                        (Command::HoldKey(key), Command::ReleaseKey(key))
                    } else {
                        return Err(err("unknown action or key"));
                    };
                    match verb {
                        "hold" => events.push((tick, down)),
                        "release" => events.push((tick, up)),
                        _ => {
                            events.push((tick, down));
                            events.push((tick + TAP_TICKS, up));
                        }
                    }
                }
                "capture" => {
                    let name = arg.ok_or_else(|| err("missing capture name"))?;
                    events.push((tick, Command::Capture(name.to_string())));
                }
                "quit" => events.push((tick, Command::Quit)),
                _ => return Err(err("unknown command")),
            }
        }
        events.sort_by_key(|(tick, _)| *tick);
        Ok(Self {
            events,
            next: 0,
            capture_dir,
        })
    }

    //? Apply every event due at or before `tick`.
    pub fn apply(&mut self, tick: u64, ctx: &mut Context<JourneyAction>) {
        while let Some((at, command)) = self.events.get(self.next) {
            if *at > tick {
                break;
            }
            match command {
                Command::Hold(action) => ctx.input.set_virtual_action(*action, true),
                Command::Release(action) => ctx.input.set_virtual_action(*action, false),
                Command::HoldKey(key) => ctx.input.set_virtual_key(*key, true),
                Command::ReleaseKey(key) => ctx.input.set_virtual_key(*key, false),
                Command::Capture(name) => {
                    ctx.request_capture(self.capture_dir.join(format!("{name}.png")))
                }
                Command::Quit => ctx.request_exit = true,
            }
            self.next += 1;
        }
    }
}

//? Raw keys a script can press: menus and dev keys.
fn key_by_name(name: &str) -> Option<Key> {
    match name.to_ascii_lowercase().as_str() {
        "escape" | "esc" => Some(Key::Escape),
        "enter" => Some(Key::Enter),
        "f1" => Some(Key::F1),
        "q" => Some(Key::Q),
        "e" => Some(Key::E),
        _ => None,
    }
}

fn action_by_name(name: &str) -> Option<JourneyAction> {
    (0..JourneyAction::count())
        .filter_map(JourneyAction::from_index)
        .find(|action| format!("{action:?}").eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_sorts_a_script() {
        let script = Autoplay::parse(
            "# walk right, jump, look\n10 hold MoveRight\n40 tap jump\n60 capture after_jump\n90 quit\n",
            PathBuf::from("out"),
        )
        .unwrap();
        let ticks: Vec<u64> = script.events.iter().map(|(t, _)| *t).collect();
        assert_eq!(ticks, [10, 40, 43, 60, 90]);
        assert_eq!(script.events[1].1, Command::Hold(JourneyAction::Jump));
        assert_eq!(script.events[2].1, Command::Release(JourneyAction::Jump));
    }

    #[test]
    fn rejects_unknown_actions() {
        assert!(Autoplay::parse("5 hold Fly", PathBuf::new()).is_err());
    }
}
