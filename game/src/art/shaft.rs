/**--------------------------------------------------------------------------------
 *!  The shafts between floors: the hatch over the way down, the dark, and the walls
 *?  going past. All of it is placed by world position and nothing by which floor is
 *?  loaded, so the floors can change over in the dark without anything moving.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Rgb, linear, mix, rand01, rgb, scale};
use crate::input::JourneyAction;
use crate::level::{Hatch, Level};
use engine::{Context, RenderLayer, Vec2};

const DARK: Rgb = rgb(7, 6, 9);
const STONE: Rgb = rgb(66, 56, 52);
const BRONZE: Rgb = rgb(150, 104, 54);
const BRONZE_EDGE: Rgb = rgb(226, 176, 102);
const IRON: Rgb = rgb(52, 50, 56);
//? Seconds the leaves take to fall open.
pub const HATCH_SECONDS: f32 = 0.45;

fn rect(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, c: Rgb, a: f32) {
    ctx.draw_rect_layer(RenderLayer::World, at, size, linear(c, a));
}

//? Draw over the painted floor and under everyone in it.
pub fn draw(ctx: &mut Context<JourneyAction>, level: &Level, camera: Vec2, screen: Vec2) {
    const STRIP: f32 = 4.0;
    //* A shaken view shows a little past its edges.
    let margin = Vec2::splat(16.0);
    let (camera, screen) = (camera - margin, screen + margin * 2.0);
    let first = (camera.y / STRIP).floor() as i32;
    for i in first..=first + (screen.y / STRIP) as i32 + 1 {
        let y = i as f32 * STRIP;
        let dark = level.dark(y);
        if dark > 0.004 {
            rect(
                ctx,
                Vec2::new(camera.x, y),
                Vec2::new(screen.x, STRIP),
                DARK,
                dark,
            );
        }
    }

    //? The walls, catching a little of the furnaces' light: courses of stone, drawn by
    //? height in the world so they run on from floor to floor.
    let sides = level
        .hatch
        .map(|h| (h.aabb.min().x, h.aabb.max().x))
        .filter(|_| camera.y + screen.y / 2.0 > level.top + 0.5 * (level.bottom() - level.top))
        .or(level.mouth);
    let Some((left, right)) = sides else {
        return;
    };
    let first = (camera.y / 16.0).floor() as i32;
    for row in first..=first + (screen.y / 16.0) as i32 + 1 {
        let y = row as f32 * 16.0;
        let lit = level.dark(y + 8.0);
        if lit < 0.02 {
            continue;
        }
        for (side, x, out) in [(0, left, -1.0f32), (1, right, 1.0)] {
            let r = |k: i32| rand01(row, side * 8 + k, 77);
            let depth = 5.0 + (r(0) * 9.0).round();
            let tone = mix(scale(STONE, 0.45 + 0.35 * r(1)), DARK, 0.25);
            let x0 = if out < 0.0 { x - depth } else { x };
            rect(ctx, Vec2::new(x0, y), Vec2::new(depth, 15.0), tone, lit);
            //* The edge towards the shaft, and the top of each block, a little brighter.
            let edge = if out < 0.0 { x - 1.0 } else { x };
            rect(
                ctx,
                Vec2::new(edge, y),
                Vec2::new(1.0, 15.0),
                scale(STONE, 1.15),
                lit,
            );
            rect(
                ctx,
                Vec2::new(x0, y),
                Vec2::new(depth, 1.0),
                scale(STONE, 0.95),
                lit * 0.7,
            );
        }
    }
}

//? Two bronze leaves meeting over the shaft; `open` runs 0 to 1 as they drop.
pub fn draw_hatch(ctx: &mut Context<JourneyAction>, hatch: &Hatch, open: f32) {
    let (min, max) = (hatch.aabb.min(), hatch.aabb.max());
    let leaf = ((max.x - min.x) / 2.0) as i32;
    //* They fall, so they speed up, and stop just short of the wall.
    let turn = (open * open).min(1.0) * 1.5;
    let (s, c) = turn.sin_cos();
    for (hinge, dir) in [(min.x, 1.0f32), (max.x, -1.0)] {
        for t in 0..leaf {
            for d in 0..6 {
                let at = Vec2::new(
                    hinge + dir * (t as f32 * c - d as f32 * s),
                    min.y + t as f32 * s + d as f32 * c,
                );
                let rivet = t % 12 == 6 && d == 2;
                let tone = match d {
                    _ if rivet => BRONZE_EDGE,
                    0 => scale(BRONZE, 1.35),
                    5 => scale(BRONZE, 0.45),
                    _ if t % 12 == 0 => scale(BRONZE, 0.55),
                    _ => scale(BRONZE, 0.85),
                };
                rect(ctx, at.round(), Vec2::splat(1.5), tone, 1.0);
            }
        }
        //? The hinge.
        rect(
            ctx,
            Vec2::new(hinge - 2.0, min.y - 1.0),
            Vec2::new(4.0, 7.0),
            IRON,
            1.0,
        );
    }
}
