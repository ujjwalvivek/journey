/**--------------------------------------------------------------------------------
 *!  The small animals drawn (animals.rs): a few pixels each, dull and dark, lit along the
 *?  top like the workers, and none of them blue or glowing. With them what they live
 *?  about: the pigeons' beams, heaps of shavings, broken moulds, the moths' lamps.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Rgb, linear, mix, rand01, rgb, scale};
use super::world::WorldArt;
use crate::animals::{Act, Animals, BEAM, FLAME, Shown, Species};
use crate::input::JourneyAction;
use engine::{Context, RenderLayer, Vec2};

type Picture = &'static [&'static str];

const PIGEON: Picture = &[
    "......aa..",
    "......gkb.",
    ".....nnn..",
    "...aannn..",
    "..aawwgg..",
    ".dwwwwgg..",
    "dd.gggg...",
    "....l.l...",
];
const PIGEON_STEP: Picture = &[
    ".......aa.",
    ".......gkb",
    ".....nnnn.",
    "...aannn..",
    "..aawwgg..",
    ".dwwwwgg..",
    "dd.gggg...",
    "...l..l...",
];
const PIGEON_PECK: Picture = &[
    "..........",
    "..aaaa....",
    ".aawwgg...",
    "dwwwwgnn..",
    "d.ggggnnn.",
    "....l.lgk.",
    ".......ab.",
];
const PIGEON_FLY: [Picture; 3] = [
    &[
        "...aw.......",
        "...aww......",
        "....www.....",
        "....wwwg.aa.",
        "ttdggggnngkb",
        ".ttggggnn...",
        "............",
    ],
    &[
        "............",
        "............",
        ".........aa.",
        "ttdaaaanngkb",
        ".ttwwwwnn...",
        "....www.....",
        "............",
    ],
    &[
        "............",
        "............",
        ".........aa.",
        "ttdggggnngkb",
        ".ttgwwgnn...",
        "....www.....",
        "...aww......",
    ],
];
const MOUSE: Picture = &["....ee..", "..aagge.", ".aggggkn", "tggggg..", "..l..l.."];
const MOUSE_WASH: Picture = &["...ee.", "..agkn", "..ggl.", ".agggl", "tgggg.", "..ll.."];
const MOUSE_RUN: [Picture; 2] = [
    &[".....ee..", "..aaagge.", "ttgggggkn", "..l...l.."],
    &[".....ee..", "..aaagge.", "ttgggggkn", "...l.l..."],
];
const RAT: Picture = &[
    "......ee..",
    "...aaagge.",
    "..aggggkgn",
    ".dgggggg..",
    "tdgggggg..",
    ".tt.l..l..",
];
const RAT_WASH: Picture = &[
    ".....ee..",
    "....agkgn",
    "...agggl.",
    "..agggl..",
    ".dgggg...",
    "tdgggg...",
    ".tt.ll...",
];
const RAT_RUN: [Picture; 2] = [
    &[
        "........ee..",
        "....aaaagge.",
        "tttggggggkgn",
        "...dggggg...",
        "...l....l...",
    ],
    &[
        "........ee..",
        "....aaaagge.",
        "tttggggggkgn",
        "...dggggg...",
        ".....ll.....",
    ],
];
const BAT: Picture = &[
    ".l.l.", ".gag.", "wgagw", "wwgww", "wwgww", ".wgw.", ".ege.", "..k..",
];
const BAT_STRETCH: Picture = &[
    "...l.l...",
    "...gag...",
    "aawgag...",
    "wwwggww..",
    "wwwwgww..",
    ".w.wgw...",
    "...ege...",
    "....k....",
];
const BAT_FLY: [Picture; 3] = [
    &[
        "w.........w",
        "aww..e.eww.",
        ".wwwwggwww.",
        "..w.wggw.w.",
        ".....g.....",
    ],
    &[
        "...........",
        ".aaw.e.ewaa",
        "wwwwwggwwww",
        ".w..wggw..w",
        "...........",
    ],
    &[
        "...........",
        ".....e.e...",
        "..aawggwaa.",
        ".wwwwggwwww",
        "ww.w..w..ww",
    ],
];
const CAT: Picture = &[
    "................a..a.",
    ".....aaaaaa.....aggg.",
    "...aaggggggaa..aggggg",
    "..agggggggggga.agggkg",
    ".aggsgggggggggagggggn",
    "aggsggggsgggggggggggg",
    "ggsggggsggggggggggg..",
    "ggggggggsgggggggll...",
    ".gggggggggggggggg....",
];

//? A letter of a picture as a colour.
fn tone(species: Species, ch: u8) -> Option<Rgb> {
    let (top, body, dark) = match species {
        Species::Pigeon => (rgb(172, 160, 158), rgb(122, 112, 114), rgb(72, 64, 68)),
        Species::Mouse => (rgb(146, 118, 92), rgb(104, 80, 62), rgb(62, 46, 38)),
        Species::Rat => (rgb(164, 142, 122), rgb(112, 94, 82), rgb(70, 58, 52)),
        Species::Bat => (rgb(134, 108, 96), rgb(82, 66, 62), rgb(54, 44, 46)),
        Species::Cat => (rgb(96, 70, 58), rgb(46, 34, 34), rgb(28, 21, 23)),
        Species::Moth => (rgb(196, 178, 146), rgb(150, 132, 104), rgb(110, 94, 74)),
    };
    Some(match ch {
        b'a' => top,
        b'g' => body,
        b'd' | b'w' | b's' | b't' => dark,
        b'n' if species == Species::Pigeon => rgb(108, 88, 98),
        b'n' => rgb(168, 112, 100),
        b'e' => mix(top, body, 0.4),
        b'k' => rgb(20, 14, 14),
        b'b' => rgb(150, 136, 116),
        b'l' => rgb(146, 92, 76),
        _ => return None,
    })
}

//? A picture with the middle of its foot at `at`, in runs of one colour.
fn draw_picture(
    ctx: &mut Context<JourneyAction>,
    picture: Picture,
    at: Vec2,
    right: bool,
    species: Species,
    light: f32,
) {
    let wide = picture[0].len();
    let corner = (at - Vec2::new(wide as f32 / 2.0, picture.len() as f32)).round();
    for (y, row) in picture.iter().enumerate() {
        let row = row.as_bytes();
        let cell = |x: usize| row.get(if right { x } else { wide - 1 - x }).copied();
        let mut x = 0;
        while x < wide {
            let ch = cell(x);
            let from = x;
            while x < wide && cell(x) == ch {
                x += 1;
            }
            if let Some(c) = ch.and_then(|ch| tone(species, ch)) {
                let at = corner + Vec2::new(from as f32, y as f32);
                let size = Vec2::new((x - from) as f32, 1.0);
                ctx.draw_rect_layer(RenderLayer::World, at, size, linear(scale(c, light), 1.0));
            }
        }
    }
}

fn draw_one(ctx: &mut Context<JourneyAction>, a: &Shown, at: Vec2, light: f32) {
    let beat = |rate: f32, n: usize| (a.time * rate) as usize % n;
    let flap = [0, 1, 2, 1];
    let (picture, off) = match (a.species, a.act) {
        (Species::Pigeon, Act::Fly) => (PIGEON_FLY[flap[beat(20.0, 4)]], Vec2::new(0.0, 2.0)),
        (Species::Pigeon, Act::Peck) if beat(5.0, 2) == 0 => (PIGEON_PECK, Vec2::ZERO),
        (Species::Pigeon, Act::Walk) if beat(6.0, 2) == 0 => (PIGEON_STEP, Vec2::ZERO),
        (Species::Pigeon, _) => (PIGEON, Vec2::ZERO),
        (Species::Mouse, Act::Run) => (MOUSE_RUN[beat(16.0, 2)], Vec2::ZERO),
        (Species::Mouse, Act::Wash) => (MOUSE_WASH, Vec2::new((beat(7.0, 2)) as f32, 0.0)),
        (Species::Mouse, _) => (MOUSE, Vec2::ZERO),
        (Species::Rat, Act::Run) => (RAT_RUN[beat(14.0, 2)], Vec2::ZERO),
        (Species::Rat, Act::Wash) => (RAT_WASH, Vec2::new((beat(6.0, 2)) as f32, 0.0)),
        (Species::Rat, _) => (RAT, Vec2::ZERO),
        (Species::Bat, Act::Fly) => {
            let flutter = Vec2::new((a.time * 11.0).sin() * 3.0, (a.time * 17.0).cos() * 2.0);
            (BAT_FLY[flap[beat(26.0, 4)]], flutter)
        }
        (Species::Bat, Act::Stretch) => (BAT_STRETCH, Vec2::new(0.0, 8.0)),
        (Species::Bat, _) => (BAT, Vec2::new(0.0, 8.0)),
        (Species::Moth, _) => {
            //* Two wings, open and shut.
            let open = beat(24.0, 2) == 0;
            let wing = if open { 2.0 } else { 1.0 };
            let p = at.round();
            for (x, w, ch) in [(-wing, wing, b'a'), (0.0, 1.0, b'd'), (1.0, wing, b'g')] {
                if let Some(c) = tone(a.species, ch) {
                    let y = if ch == b'd' {
                        0.0
                    } else {
                        f32::from(u8::from(!open)) - 1.0
                    };
                    let c = linear(scale(c, light), 1.0);
                    let size = Vec2::new(w, 2.0);
                    ctx.draw_rect_layer(RenderLayer::World, p + Vec2::new(x, y), size, c);
                }
            }
            return;
        }
        (Species::Cat, _) => {
            draw_cat(ctx, a, at, light);
            return;
        }
    };
    draw_picture(ctx, picture, at + off, a.right, a.species, light);
}

//? Curled up, breathing, the end of its tail never quite still.
fn draw_cat(ctx: &mut Context<JourneyAction>, a: &Shown, at: Vec2, light: f32) {
    draw_picture(ctx, CAT, at, true, Species::Cat, light);
    let corner = (at - Vec2::new(10.5, 9.0)).round();
    let mut put = |x: f32, y: f32, w: f32, c: Rgb| {
        let at = corner + Vec2::new(x, y);
        ctx.draw_rect_layer(
            RenderLayer::World,
            at,
            Vec2::new(w, 1.0),
            linear(scale(c, light), 1.0),
        );
    };
    let body = tone(Species::Cat, b'g').unwrap_or_default();
    let top = tone(Species::Cat, b'a').unwrap_or_default();
    if (a.time * 1.9).sin() > 0.0 {
        put(6.0, 0.0, 4.0, top);
    }
    //* Round its feet, the end of it flicking.
    let flick = ((a.time * 0.7).sin() * 3.0).max(0.0) * (a.time * 9.0).sin();
    put(1.0, 8.0, 12.0, scale(body, 1.5));
    put(-2.0, 8.0 - flick.max(0.0).round(), 3.0, scale(body, 1.5));
    //* A shut eye is a line; open, two bright points.
    if a.act == Act::Eye {
        put(18.0, 3.0, 2.0, rgb(214, 206, 96));
        put(18.0, 4.0, 1.0, rgb(150, 140, 60));
    }
}

fn block(ctx: &mut Context<JourneyAction>, at: Vec2, size: Vec2, c: Rgb) {
    ctx.draw_rect_layer(RenderLayer::World, at.round(), size, linear(c, 1.0));
}

//? A beam let into the wall, its top where they stand.
fn draw_beam(ctx: &mut Context<JourneyAction>, at: Vec2, wall: f32) {
    const WOOD: Rgb = rgb(88, 64, 46);
    let (from, to) = if wall < at.x {
        (wall, at.x + BEAM)
    } else {
        (at.x - BEAM, wall)
    };
    let wide = to - from;
    block(
        ctx,
        Vec2::new(from, at.y),
        Vec2::new(wide, 7.0),
        scale(WOOD, 0.62),
    );
    block(
        ctx,
        Vec2::new(from, at.y),
        Vec2::new(wide, 1.0),
        scale(WOOD, 1.25),
    );
    block(
        ctx,
        Vec2::new(from, at.y + 6.0),
        Vec2::new(wide, 1.0),
        scale(WOOD, 0.3),
    );
    for i in 0..(wide / 9.0) as i32 {
        let x = from + i as f32 * 9.0 + 5.0 * rand01(i, at.x as i32, 31);
        let y = at.y + 2.0 + (3.0 * rand01(i, at.y as i32, 32)).floor();
        block(ctx, Vec2::new(x, y), Vec2::new(5.0, 1.0), scale(WOOD, 0.45));
    }
    //* The sawn end, and a strut back down to the wall.
    let (end, way) = if wall < at.x {
        (to - 2.0, 1.0)
    } else {
        (from, -1.0)
    };
    block(
        ctx,
        Vec2::new(end, at.y + 1.0),
        Vec2::new(2.0, 5.0),
        scale(WOOD, 0.95),
    );
    for i in 0..16 {
        let off = Vec2::new(way * i as f32, 22.0 - i as f32);
        block(
            ctx,
            Vec2::new(wall, at.y) + off,
            Vec2::new(3.0, 2.0),
            scale(WOOD, 0.5),
        );
    }
}

//? Curls of bronze off the lathes, swept into a heap.
fn draw_shavings(ctx: &mut Context<JourneyAction>, at: Vec2, light: f32) {
    for i in 0..70 {
        let r = |k: i32| rand01(i, at.x as i32, 40 + k as u32);
        let x = (r(1) + r(2) - 1.0) * 17.0;
        let high = 10.0 * (1.0 - (x / 17.0).powi(2));
        let y = -1.0 - (r(3) * high).floor();
        let c = mix(
            rgb(74, 48, 28),
            rgb(206, 154, 86),
            r(4) * r(4) + 0.3 * (-y / 10.0),
        );
        let size = if r(5) < 0.4 {
            Vec2::new(2.0, 1.0)
        } else {
            Vec2::ONE
        };
        block(ctx, at + Vec2::new(x, y), size, scale(c, light));
    }
    block(
        ctx,
        at + Vec2::new(-3.0, -3.0),
        Vec2::new(5.0, 3.0),
        rgb(14, 9, 9),
    );
    block(
        ctx,
        at + Vec2::new(-2.0, -4.0),
        Vec2::new(3.0, 1.0),
        rgb(14, 9, 9),
    );
}

//? A shard of a broken mould lying on its edge, no higher than a rat: thick at one end, and
//? at the other propped off the floor by a crumb, with the dark under it.
const SHARD: Picture = &[
    "....aaa........",
    "..aaccccaa.....",
    ".accccccccaa...",
    "acccdkkkdcccaa.",
    "acddkkkkkkddccc",
    "cddkkkkkkkkkddc",
];

fn draw_mould(ctx: &mut Context<JourneyAction>, at: Vec2, light: f32) {
    const CLAY: Rgb = rgb(88, 76, 72);
    let turned = rand01(at.x as i32, 3, 51) < 0.5;
    let wide = SHARD[0].len() as i32;
    let corner = at - Vec2::new(7.0, SHARD.len() as f32);
    for (y, row) in SHARD.iter().enumerate() {
        for x in 0..wide {
            let from = if turned { wide - 1 - x } else { x };
            let tone = match row.as_bytes()[from as usize] {
                b'a' => scale(CLAY, 1.35),
                b'c' => scale(CLAY, 0.72 + 0.3 * rand01(x, y as i32, at.x as u32)),
                b'd' => scale(CLAY, 0.42),
                b'k' => rgb(10, 8, 9),
                _ => continue,
            };
            let p = corner + Vec2::new(x as f32, y as f32);
            block(ctx, p, Vec2::ONE, scale(tone, light));
        }
    }
    //* What broke off it.
    for i in 0..5 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = side * (9.0 + 7.0 * rand01(i, at.x as i32, 52)).round();
        let size = Vec2::new(1.0 + (2.0 * rand01(i, at.x as i32, 53)).floor(), 1.0);
        block(ctx, at + Vec2::new(x, -1.0), size, scale(CLAY, 0.9 * light));
    }
}

fn draw_lamp(ctx: &mut Context<JourneyAction>, foot: Vec2, time: f32, world: &WorldArt) {
    const IRON: Rgb = rgb(58, 50, 50);
    let post = FLAME - 7.0;
    block(
        ctx,
        foot - Vec2::new(5.0, 2.0),
        Vec2::new(11.0, 2.0),
        scale(IRON, 0.9),
    );
    block(
        ctx,
        foot - Vec2::new(0.0, post),
        Vec2::new(1.0, post),
        scale(IRON, 1.5),
    );
    block(
        ctx,
        foot - Vec2::new(-1.0, post),
        Vec2::new(1.0, post),
        scale(IRON, 0.7),
    );
    let mid = foot - Vec2::new(0.0, FLAME);
    block(
        ctx,
        mid + Vec2::new(-5.0, 6.0),
        Vec2::new(11.0, 1.0),
        scale(IRON, 1.5),
    );
    block(
        ctx,
        mid + Vec2::new(-4.0, -5.0),
        Vec2::new(9.0, 11.0),
        rgb(150, 92, 44),
    );
    block(
        ctx,
        mid + Vec2::new(-2.0, -3.0),
        Vec2::new(5.0, 8.0),
        rgb(214, 148, 74),
    );
    let lean = (time * 5.0).sin().round();
    block(
        ctx,
        mid + Vec2::new(0.0, 0.0),
        Vec2::new(1.0, 4.0),
        rgb(250, 220, 156),
    );
    block(
        ctx,
        mid + Vec2::new(lean.min(0.0), 1.0),
        Vec2::new(2.0, 2.0),
        rgb(250, 220, 156),
    );
    for x in [-5.0, 5.0] {
        block(ctx, mid + Vec2::new(x, -5.0), Vec2::new(1.0, 11.0), IRON);
    }
    for (y, half) in [(-6.0, 6.0), (-7.0, 4.0), (-8.0, 2.0)] {
        block(
            ctx,
            mid + Vec2::new(-half, y),
            Vec2::new(half * 2.0 + 1.0, 1.0),
            scale(IRON, 1.2),
        );
    }
    let breath = 0.20 + 0.02 * (time * 3.1).sin() + 0.015 * (time * 7.7).sin();
    world.glow(ctx, mid, 70.0, [1.0, 0.50, 0.18, breath]);
}

//? Everything of theirs in view. `top` is the world's height of the level's first row.
pub fn draw(
    ctx: &mut Context<JourneyAction>,
    animals: &Animals,
    (camera, screen, top): (Vec2, Vec2, f32),
    (time, light): (f32, f32),
    world: &WorldArt,
) {
    let lift = Vec2::new(0.0, top);
    let seen = |at: Vec2| {
        let p = at + lift - camera;
        p.x > -90.0 && p.y > -90.0 && p.x < screen.x + 90.0 && p.y < screen.y + 90.0
    };
    for p in animals.perches.iter().filter(|p| seen(p.at)) {
        if let Some(wall) = p.wall {
            draw_beam(ctx, p.at + lift, wall);
        }
    }
    for foot in animals.lamps().filter(|l| seen(*l)) {
        draw_lamp(ctx, foot + lift, time, world);
    }
    let shown = animals.shown();
    //* What is on its way into a hole goes in behind its edge.
    for a in shown.iter().filter(|a| seen(a.at)) {
        draw_one(ctx, a, a.at + lift, light);
    }
    for hole in animals.holes.iter().filter(|h| seen(**h)) {
        if animals.is_mould(*hole) {
            draw_mould(ctx, *hole + lift, light);
        } else {
            draw_shavings(ctx, *hole + lift, light);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_square_and_small() {
        let mut all = vec![
            PIGEON,
            PIGEON_STEP,
            PIGEON_PECK,
            MOUSE,
            MOUSE_WASH,
            RAT,
            RAT_WASH,
        ];
        all.extend([BAT, BAT_STRETCH, CAT]);
        all.extend(PIGEON_FLY);
        all.extend(MOUSE_RUN);
        all.extend(RAT_RUN);
        all.extend(BAT_FLY);
        for p in all {
            assert!(p.iter().all(|r| r.len() == p[0].len()), "{p:?}");
            assert!(p.len() <= 9 && p[0].len() <= 21);
        }
    }
}
