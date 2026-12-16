/**--------------------------------------------------------------------------------
 *!  Bots that play the game by its own rules: they read the game's state and press her
 *?  buttons, nothing else. For proving that a fight can be won and finding what cannot be
 *?  answered. Builds with the `bot` feature only; JOURNEY_BOT=furnace, duel, cross or founder picks one.
 *--------------------------------------------------------------------------------**/
mod cross;
mod duel;
mod founder;
mod furnace;
mod press;

use crate::JourneyGame;
use crate::input::JourneyAction;
use engine::Context;

#[derive(Default)]
pub struct Bot {
    furnace: furnace::Hands,
    duel: duel::Hands,
    founder: founder::Hands,
    cross: cross::Hands,
}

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
