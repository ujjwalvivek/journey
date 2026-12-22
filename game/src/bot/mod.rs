/**--------------------------------------------------------------------------------
 *!  Bots that play the game by its own rules: they read the game's state and press her
 *?  buttons, nothing else. For proving that a fight can be won and finding what cannot be
 *?  answered. All but the benchmark's (play.rs) build with the `bot` feature only; JOURNEY_BOT=furnace, duel, cross or founder picks one.
 *--------------------------------------------------------------------------------**/
#[cfg(feature = "bot")]
mod cross;
#[cfg(feature = "bot")]
mod duel;
#[cfg(feature = "bot")]
mod founder;
#[cfg(feature = "bot")]
mod furnace;
pub mod play;
#[cfg(feature = "bot")]
mod press;

#[cfg(feature = "bot")]
use crate::{JourneyGame, input::JourneyAction};
#[cfg(feature = "bot")]
use engine::Context;

#[cfg(feature = "bot")]
#[derive(Default)]
pub struct Bot {
    furnace: furnace::Hands,
    duel: duel::Hands,
    founder: founder::Hands,
    cross: cross::Hands,
}

#[cfg(feature = "bot")]
pub fn step(g: &mut JourneyGame, ctx: &mut Context<JourneyAction>, t: u64) {
    let Ok(which) = std::env::var("JOURNEY_BOT") else {
        return;
    };
    let mut bot = std::mem::take(&mut g.bot);
    match which.as_str() {
        "furnace" => furnace::run(&mut bot.furnace, g, ctx, t),
        "founder" => founder::run(&mut bot.founder, g, ctx, t),
        "cross" => cross::run(&mut bot.cross, g, ctx, t),
        _ => duel::run(&mut bot.duel, g, ctx, t),
    }
    g.bot = bot;
}
