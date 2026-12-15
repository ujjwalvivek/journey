/**--------------------------------------------------------------------------------
 *!  The wheels a pair of counterweights runs over (rigging.rs): two spoked sheaves on a
 *?  beam, and the stretch of chain between them, moving as the bells do, so it can be
 *?  seen that the two are one.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Rgb, linear, rgb, scale};
use crate::input::JourneyAction;
use crate::rigging::{HALF, Pair, WHEEL};
use engine::{Context, RenderLayer, Vec2};

const IRON: Rgb = rgb(64, 62, 68);
const IRON_HI: Rgb = rgb(146, 144, 154);
const BRONZE: Rgb = rgb(158, 110, 58);
const BRONZE_HI: Rgb = rgb(226, 176, 102);
const BEAM: Rgb = rgb(88, 62, 40);
const BEAM_HI: Rgb = rgb(132, 96, 60);

pub fn draw(ctx: &mut Context<JourneyAction>, pair: &Pair, ceiling: f32) {
    let mut rect = |x: f32, y: f32, w: f32, h: f32, col: Rgb| {
        ctx.draw_rect_layer(
            RenderLayer::World,
            Vec2::new(x, y).round(),
            Vec2::new(w, h),
            linear(col, 1.0),
        );
    };
    let (mid, axle) = (pair.middle.x, pair.axle);
    let inner = HALF - WHEEL;
    //? The beam they turn on, hung from the stone by iron straps.
    for side in [-1.0f32, 1.0] {
        rect(
            mid + side * inner - 2.0,
            ceiling,
            4.0,
            axle - ceiling,
            scale(IRON, 0.8),
        );
    }
    rect(
        mid - inner - 10.0,
        axle - 3.0,
        inner * 2.0 + 20.0,
        7.0,
        BEAM,
    );
    rect(
        mid - inner - 10.0,
        axle - 3.0,
        inner * 2.0 + 20.0,
        1.0,
        BEAM_HI,
    );
    rect(
        mid - inner - 10.0,
        axle + 3.0,
        inner * 2.0 + 20.0,
        1.0,
        scale(BEAM, 0.5),
    );

    //? The chain along the top, from wheel to wheel: its links travel with the bells.
    let run = pair.shift;
    let mut x = -inner + (-run).rem_euclid(10.0);
    while x < inner {
        let y = axle - WHEEL;
        rect(mid + x, y - 2.0, 6.0, 1.0, scale(IRON, 2.0));
        rect(mid + x, y + 1.0, 6.0, 1.0, scale(IRON, 0.8));
        rect(mid + x, y - 1.0, 1.0, 2.0, scale(IRON, 1.5));
        rect(mid + x + 5.0, y - 1.0, 1.0, 2.0, scale(IRON, 1.1));
        rect(mid + x + 6.0, y, 4.0, 1.0, scale(IRON, 1.6));
        x += 10.0;
    }

    //? The wheels. Both turn the same way, as one chain turns them.
    let turn = -run / WHEEL;
    for side in [-1.0f32, 1.0] {
        let centre = Vec2::new(mid + side * inner, axle);
        let n = WHEEL as i32 + 1;
        for dy in -n..=n {
            let mut dx = -n;
            while dx <= n {
                let colour = |dx: i32| -> Option<Rgb> {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    if d > WHEEL {
                        return None;
                    }
                    let lit = 1.0 - 0.4 * (dx + dy) as f32 / (2.0 * WHEEL);
                    if d > WHEEL - 1.2 {
                        return Some(scale(IRON_HI, 0.8 * lit));
                    }
                    if d > WHEEL - 4.5 {
                        return Some(scale(IRON, lit));
                    }
                    if d < 4.0 {
                        return Some(scale(if d < 2.0 { BRONZE_HI } else { BRONZE }, lit));
                    }
                    let a = (dy as f32).atan2(dx as f32) - turn;
                    let spoke = (a / std::f32::consts::TAU * 5.0).rem_euclid(1.0);
                    ((spoke - 0.5).abs() * d < 1.5).then(|| scale(IRON, 1.2 * lit))
                };
                let Some(col) = colour(dx) else {
                    dx += 1;
                    continue;
                };
                let from = dx;
                while dx <= n && colour(dx) == Some(col) {
                    dx += 1;
                }
                rect(
                    centre.x + from as f32,
                    centre.y + dy as f32,
                    (dx - from) as f32,
                    1.0,
                    col,
                );
            }
        }
    }
}
