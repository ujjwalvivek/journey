/**--------------------------------------------------------------------------------
 *!  Drawing the Stoker's fire (surge.rs): a sheet low along the floor with a rolling
 *?  head, tongues that stand up and tear off, and a floor that glows where it has been.
 *?  The Warden's waves are part of the metal's surface, in world.rs.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Rgb, linear, rand01, rgb, value_noise};
use super::world::WorldArt;
use crate::input::JourneyAction;
use crate::surge::{Kind, Surge};
use engine::{Context, RenderLayer, Vec2};

const HEATS: [Rgb; 4] = [
    rgb(190, 44, 12),
    rgb(248, 118, 28),
    rgb(255, 206, 92),
    rgb(255, 250, 224),
];

pub fn draw(ctx: &mut Context<JourneyAction>, s: &Surge, time: f32, world: &WorldArt) {
    if s.kind != Kind::Fire {
        return;
    }
    let rect = |ctx: &mut Context<JourneyAction>, x: f32, y: f32, w: f32, h: f32, c: Rgb| {
        let at = Vec2::new(x, y);
        ctx.draw_rect_layer(RenderLayer::World, at, Vec2::new(w, h), linear(c, 1.0));
    };
    let (a, b) = (
        s.head.min(s.head - s.dir * 70.0),
        s.head.max(s.head - s.dir * 70.0),
    );
    let mut x = (a / 2.0).floor() * 2.0;
    let seed = s.from;
    while x < b {
        let k = s.at(x);
        if k > 0.0 {
            let behind = (s.head - x) * s.dir;
            //* It leans back from where it is going, like anything blown.
            let lick = value_noise(x * 0.16 + s.dir * time * 9.0, time * 7.0 + seed, 861);
            let tip = value_noise(x * 0.42, time * 13.0, 862);
            let roll = (1.0 - ((behind - 9.0) / 11.0).powi(2)).max(0.0) * 6.0;
            let high = (Surge::FIRE_HIGH * k * (0.45 + 0.75 * lick) + tip * 5.0 + roll).round();
            for (part, c) in [1.0, 0.74, 0.48, 0.22].into_iter().zip(HEATS) {
                let h = (high * part * (0.8 + 0.3 * tip)).round();
                if h >= 1.0 {
                    rect(ctx, x, s.base - h, 2.0, h, c);
                }
            }
            //* A tongue torn off the top.
            if tip > 0.72 {
                let up = high + 3.0 + 7.0 * (time * 5.0 + x * 0.37).fract();
                rect(ctx, x, s.base - up, 2.0, 2.0, HEATS[1]);
            }
        }
        x += 2.0;
    }
    for k in 0..7 {
        let t = (time * 2.6 + rand01(k, 1, 863)).fract();
        let x = s.head - s.dir * (rand01(k, 2, 863) * 60.0 + 10.0 * t);
        if s.at(x) > 0.0 {
            rect(ctx, x.round(), s.base - 10.0 - 26.0 * t, 1.0, 1.0, HEATS[2]);
        }
    }
    let left = 1.0 - f32::from(s.spent) / f32::from(Surge::TAIL);
    for (back, r, a) in [(6.0, 40.0, 0.55), (34.0, 34.0, 0.32)] {
        let at = Vec2::new(s.head - s.dir * back, s.base - 8.0);
        world.glow(ctx, at, r, [1.0, 0.45, 0.12, a * left]);
    }
}
