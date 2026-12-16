/**--------------------------------------------------------------------------------
 *!  The furnaces' Warden, drawn in code (wader.rs, CAST.md): what shows of him over the
 *?  metal. A chest like a boiler with the fire showing through its grate, a bell for a
 *?  helm with a crack for every blow it has taken, one great iron arm with a maul on it
 *?  and one bare. He is drawn down to the knees and before the metal, which covers what it
 *?  covers. Bowed, the helm hangs out in front of him, low enough to come down on.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, linear, mix, rgb, scale, value_noise};
use super::ringer::{
    BRONZE, BRONZE_DARK, BRONZE_HI, IRON_HI, PLATE, PLATE_DARK, PLATE_HI, SKIN, SKIN_DARK, SLIT,
};
use super::tuner::{OUTLINE, disc, ease, fill_polygon, line, outline, rotate};
use super::world::WorldArt;
use crate::enemy::{Enemy, EnemyState};
use crate::input::JourneyAction;
use crate::wader::{Act, Wade};
use engine::{Context, RenderLayer, Vec2};

pub const W: u32 = 220;
pub const H: u32 = 236;
//? Where the metal's surface crosses the middle of him.
pub const WAIST: Vec2 = Vec2::new(100.0, 164.0);
//* How far under the standing metal's surface he is drawn: it covers at least this much.
const UNDER: f32 = 16.0;
const EMBER: Rgb = rgb(120, 30, 14);
const FLAME: Rgb = rgb(255, 176, 66);
const HOT: Rgb = rgb(255, 236, 170);
const COAL: Rgb = rgb(206, 70, 22);

struct Pose {
    lean: f32,
    //* Arms from straight down, forward positive: shoulder, then elbow.
    maul: (f32, f32),
    bare: (f32, f32),
    drop: f32,
    fire: f32,
    //? What he holds, 0 to 1 of its size.
    held: f32,
}

fn pose(e: &Enemy, w: &Wade, time: f32) -> Pose {
    let breath = (time * 1.4).sin();
    let wading = (time * 3.2).sin() * (e.entity.velocity.x.abs() / 80.0).min(1.0);
    let mut p = Pose {
        lean: 0.06 + 0.02 * breath + 0.05 * wading,
        maul: (0.75 + 0.06 * breath, 0.75),
        bare: (-0.5 - 0.25 * wading, 0.5),
        drop: breath + wading.abs() * 2.0,
        fire: 0.45 + 0.1 * breath,
        held: 0.0,
    };
    let whole = f32::from(e.windup_total.max(1));
    match e.state {
        EnemyState::MeleeWindup { timer } => {
            let t = 1.0 - f32::from(timer) / whole;
            //* Up and back, held, and down in the last few ticks: the blow lands as it ends.
            let up = ease((t / 0.55).min(1.0));
            let down = (1.0 - f32::from(timer.saturating_sub(1)) / 5.0)
                .clamp(0.0, 1.0)
                .powi(2);
            p.maul = (
                0.75 + 2.15 * up - 1.75 * down,
                0.75 - 0.35 * up - 0.2 * down,
            );
            p.lean = 0.06 - 0.22 * up + 0.50 * down;
            p.bare = (-0.5 - 0.5 * up, 0.6);
            p.fire = 0.5 + 0.5 * t;
        }
        EnemyState::Attacking => {
            p.maul = (1.12, 0.2);
            p.lean = 0.36;
            p.fire = 1.0;
        }
        EnemyState::Aim { timer } => {
            let t = 1.0 - f32::from(timer) / whole;
            let up = ease((t / 0.6).min(1.0));
            let down = (1.0 - f32::from(timer.saturating_sub(1)) / 5.0)
                .clamp(0.0, 1.0)
                .powi(2);
            match w.act {
                //* Both arms over his head, and both down.
                Act::Wave => {
                    p.maul = (0.75 + 2.2 * up - 2.2 * down, 0.4);
                    p.bare = (-0.5 + 3.3 * up - 2.2 * down, 0.4);
                    p.lean = 0.06 - 0.20 * up + 0.62 * down;
                }
                //* The bare hand goes down into it and comes up full.
                _ => {
                    let dip = (t * std::f32::consts::PI).sin();
                    let over = (p.bare.0 + 3.1 * up, 0.5 + 0.5 * dip - 0.3 * up);
                    //* Right over him she gets it from behind his back: the arm cocked, the
                    //* ball up beside his shoulder.
                    let back = (p.bare.0 - 1.1 * up, 0.5 - 1.5 * up);
                    let k = w.behind;
                    p.bare = (
                        over.0 + (back.0 - over.0) * k - 0.75 * down * (1.0 - k),
                        over.1 + (back.1 - over.1) * k,
                    );
                    p.lean = (0.22 * dip - 0.1 * up) * (1.0 - 0.6 * k);
                    p.held = ((t - 0.25) / 0.35).clamp(0.0, 1.0);
                }
            }
            p.fire = 0.5 + 0.5 * t;
        }
        EnemyState::Cooldown { .. } => {
            p.lean = 0.16 + 0.03 * breath;
            p.maul = (0.95, 0.35);
            if w.act == Act::Ball {
                //* The arm comes down from where it let go, the way it went up.
                let t = (f32::from(w.since) / 18.0).min(1.0);
                let left = 1.0 - t * t * (3.0 - 2.0 * t);
                let (from, bent) = if w.behind > 0.5 {
                    (-1.1, -1.5)
                } else {
                    (2.35, -0.3)
                };
                p.bare.0 += from * left;
                p.bare.1 += bent * left;
            }
        }
        _ => {}
    }
    if w.bow > 0.02 {
        let b = w.bow;
        p.lean = p.lean * (1.0 - b) + 0.86 * b;
        p.maul = (p.maul.0 * (1.0 - b) + 0.15 * b, 0.2);
        p.bare = (p.bare.0 * (1.0 - b) + 0.35 * b, 0.25);
        p.drop += 4.0 * b;
        p.fire *= 1.0 - 0.75 * b;
    }
    p
}

//? Down the arm: shoulder, elbow, fist.
fn arm(shoulder: Vec2, (a, b): (f32, f32), upper: f32, fore: f32) -> (Vec2, Vec2, Vec2) {
    let dir = |a: f32| Vec2::new(a.sin(), a.cos());
    let elbow = shoulder + dir(a) * upper;
    let along = dir(a + b);
    (elbow, elbow + along * fore, along)
}

//? What is worth lighting, in the canvas.
pub struct Marks {
    maul: Vec2,
    hand: Vec2,
    held: f32,
    grate: Vec2,
}

pub fn picture(e: &Enemy, w: &Wade, time: f32) -> (Canvas, Marks) {
    let mut canvas = Canvas::new(W, H);
    let c = &mut canvas;
    let p = pose(e, w, time);
    let root = WAIST + Vec2::new(0.0, p.drop + 10.0);
    let at = |x: f32, y: f32| root + rotate(Vec2::new(x, y), p.lean);

    //? The far arm: bare, scarred, wrapped at the wrist.
    let (elbow, hand, along_bare) = arm(at(-14.0, -50.0), p.bare, 23.0, 22.0);
    line(c, at(-14.0, -50.0), elbow, 11.0, SKIN_DARK);
    line(c, elbow, hand, 9.0, SKIN_DARK);
    line(
        c,
        hand - along_bare * 8.0,
        hand - along_bare * 3.0,
        10.0,
        rgb(112, 100, 84),
    );
    disc(c, hand, 6.0, SKIN_DARK);

    //? Hips and legs, plain iron like the rest of him. The metal hides them.
    let stride = (time * 3.2).sin() * 4.0 * (e.entity.velocity.x.abs() / 80.0).min(1.0);
    let hips = root + Vec2::new(0.0, 4.0);
    for (x, way, col) in [(-9.0, -1.0, PLATE_DARK), (9.0, 1.0, PLATE)] {
        let knee = hips + Vec2::new(x + way * (3.0 + stride), 34.0);
        line(c, hips + Vec2::new(x, 0.0), knee, 15.0, col);
        line(c, knee, knee + Vec2::new(-1.0, 46.0), 13.0, col);
        disc(c, knee, 8.5, PLATE_DARK);
    }
    disc(c, hips, 18.0, PLATE_DARK);
    disc(c, hips + Vec2::new(4.0, 0.0), 14.0, PLATE);

    //? The chest: a riveted boiler, wide at the shoulders.
    let hull = [
        (-19.0, 4.0),
        (-25.0, -30.0),
        (-23.0, -48.0),
        (-12.0, -57.0),
        (13.0, -57.0),
        (24.0, -47.0),
        (26.0, -28.0),
        (19.0, 4.0),
    ]
    .map(|(x, y)| at(x, y));
    fill_polygon(c, &hull, PLATE);
    let shade = [
        (-19.0, 4.0),
        (-25.0, -30.0),
        (-23.0, -48.0),
        (-12.0, -57.0),
        (-11.0, 4.0),
    ];
    fill_polygon(c, &shade.map(|(x, y)| at(x, y)), PLATE_DARK);
    for y in [-40.0, -10.0] {
        line(c, at(-24.0, y), at(25.0, y), 3.6, BRONZE_DARK);
        line(c, at(-24.0, y - 1.4), at(25.0, y - 1.4), 1.0, BRONZE);
        for k in 0..7 {
            disc(c, at(-20.0 + 7.0 * k as f32, y), 1.0, BRONZE_HI);
        }
    }
    line(c, at(14.0, -56.0), at(24.0, -46.0), 1.6, PLATE_HI);
    //? The grate, and the fire he is fed with.
    let grate = at(8.0, -25.0);
    let fire = mix(COAL, HOT, p.fire.clamp(0.0, 1.0));
    let mouth = [(-3.0, -34.0), (19.0, -34.0), (18.0, -17.0), (-2.0, -17.0)].map(|(x, y)| at(x, y));
    fill_polygon(c, &mouth, if p.fire < 0.15 { COAL } else { fire });
    for k in 0..4 {
        let x = 0.5 + 5.2 * k as f32;
        line(c, at(x, -34.5), at(x, -16.5), 1.8, PLATE_DARK);
    }
    for k in 0..4 {
        line(c, mouth[k], mouth[(k + 1) % 4], 1.6, IRON_HI);
    }

    //? The helm: a bell, mouth down over his shoulders, with a slit to see by.
    let neck = at(3.0, -56.0);
    let tilt = p.lean * 0.7
        + if e.rung_for < 20 {
            (time * 80.0).sin() * 0.05
        } else {
            0.0
        };
    let bell = |x: f32, y: f32| neck + rotate(Vec2::new(x, y), tilt);
    let shape = [
        (-17.0, 5.0),
        (-14.0, -1.0),
        (-12.0, -13.0),
        (-8.0, -21.0),
        (0.0, -24.0),
        (8.0, -21.0),
        (12.0, -13.0),
        (14.0, -1.0),
        (17.0, 5.0),
    ]
    .map(|(x, y)| bell(x, y));
    fill_polygon(c, &shape, BRONZE);
    let lit = [
        (2.0, -23.0),
        (8.0, -21.0),
        (12.0, -13.0),
        (14.0, -1.0),
        (8.0, -1.0),
        (6.0, -14.0),
    ];
    fill_polygon(c, &lit.map(|(x, y)| bell(x, y)), BRONZE_HI);
    let dark = [
        (-17.0, 5.0),
        (-14.0, -1.0),
        (-12.0, -13.0),
        (-8.0, -21.0),
        (-5.0, -13.0),
        (-8.0, 5.0),
    ];
    fill_polygon(c, &dark.map(|(x, y)| bell(x, y)), BRONZE_DARK);
    line(c, bell(-17.0, 4.0), bell(17.0, 4.0), 2.6, BRONZE);
    line(c, bell(-4.0, 3.2), bell(17.0, 3.2), 1.0, BRONZE_HI);
    line(c, bell(-12.0, -14.0), bell(12.0, -14.0), 1.2, BRONZE_DARK);
    disc(c, bell(0.0, -26.0), 3.2, BRONZE_DARK);
    line(c, bell(2.0, -7.0), bell(13.0, -7.0), 2.4, SLIT);
    if p.fire > 0.2 {
        line(c, bell(7.0, -7.0), bell(10.0, -7.0), 1.2, fire);
    }
    let cracks: [&[(f32, f32)]; 3] = [
        &[(5.0, 5.0), (3.0, -2.0), (6.0, -9.0), (4.0, -16.0)],
        &[(-7.0, 5.0), (-5.0, -3.0), (-9.0, -10.0), (-4.0, -18.0)],
        &[(0.0, -24.0), (1.0, -15.0), (-2.0, -8.0), (0.0, 5.0)],
    ];
    for crack in cracks.iter().take(usize::from(e.cracks)) {
        for pair in crack.windows(2) {
            let (a, b) = (bell(pair[0].0, pair[0].1), bell(pair[1].0, pair[1].1));
            line(c, a, b, 2.0, SLIT);
            line(c, a, b, 0.7, COAL);
        }
    }

    //? The near arm in iron, the maul at the end of it.
    let shoulder = at(15.0, -49.0);
    let (elbow, fist, along) = arm(shoulder, p.maul, 24.0, 22.0);
    line(c, shoulder, elbow, 12.0, PLATE);
    line(c, elbow, fist, 10.0, PLATE);
    line(
        c,
        shoulder + Vec2::new(1.5, -2.0),
        elbow + Vec2::new(1.5, -2.0),
        2.0,
        PLATE_HI,
    );
    disc(c, elbow, 6.4, PLATE_DARK);
    disc(c, elbow, 3.2, BRONZE);
    disc(c, shoulder, 10.5, PLATE);
    disc(c, shoulder + Vec2::new(1.5, -2.5), 6.5, PLATE_HI);
    disc(c, shoulder + Vec2::new(1.5, -1.0), 6.5, PLATE);
    disc(c, fist, 5.4, SKIN);
    let side = Vec2::new(along.y, -along.x);
    let head = fist + along * 21.0;
    line(c, fist - along * 9.0, head, 3.6, rgb(96, 68, 44));
    let block = [(-12.0, -8.0), (12.0, -8.0), (12.0, 8.0), (-12.0, 8.0)]
        .map(|(s, a)| head + side * s + along * a);
    fill_polygon(c, &block, scale(PLATE_DARK, 1.15));
    line(c, block[0], block[1], 1.6, PLATE_HI);
    for s in [-8.0, 8.0] {
        line(
            c,
            head + side * s - along * 8.0,
            head + side * s + along * 8.0,
            2.0,
            BRONZE_DARK,
        );
    }
    outline(c);
    let marks = Marks {
        maul: head,
        hand: hand + along_bare * 6.0,
        held: p.held,
        grate,
    };
    (canvas, marks)
}

//? A ball of metal, never quite round and never still, white in the middle.
pub fn lump(ctx: &mut Context<JourneyAction>, layer: RenderLayer, at: Vec2, r: f32, time: f32) {
    let at = at.round();
    let reach = r.ceil() as i32 + 2;
    for (k, (part, col)) in [(1.0, EMBER), (0.90, COAL), (0.70, FLAME), (0.44, HOT)]
        .into_iter()
        .enumerate()
    {
        for y in -reach..=reach {
            let edge = |side: f32| {
                let n = value_noise(y as f32 * 0.28 + side * 7.0, time * 9.0 + k as f32, 889);
                let r = r * part * (0.90 + 0.22 * n);
                let off = y as f32 + 0.5 + part * 1.2;
                (r * r - off * off).max(0.0).sqrt().round()
            };
            let (a, b) = (edge(-1.0), edge(1.0));
            if a + b >= 1.0 {
                let place = at + Vec2::new(-a, y as f32);
                ctx.draw_rect_layer(layer, place, Vec2::new(a + b, 1.0), linear(col, 1.0));
            }
        }
    }
}

pub fn draw(ctx: &mut Context<JourneyAction>, e: &Enemy, w: &Wade, time: f32, world: &WorldArt) {
    let off = e.entity.position - Vec2::new(ctx.camera_offset_x, ctx.camera_offset_y);
    let (wide, high) = (W as f32 * 0.6, H as f32);
    if off.x < -wide
        || off.x > ctx.screen_width + wide
        || off.y < -high
        || off.y > ctx.screen_height + high
    {
        return;
    }
    let (c, marks) = picture(e, w, time);
    let right = e.entity.facing_right;
    let sunk = w.sunk.round();
    if sunk > 100.0 {
        return;
    }
    let at = Vec2::new(e.entity.position.x.round(), w.surface.round() + sunk);
    let heat = match e.state {
        EnemyState::MeleeWindup { timer } | EnemyState::Aim { timer } => {
            0.35 + 0.65 * (1.0 - f32::from(timer) / f32::from(e.windup_total.max(1)))
        }
        _ => 0.0,
    };
    let flash = match e.state {
        EnemyState::Staggered { timer } => {
            let t = 1.0 - f32::from(timer) / f32::from(e.stagger_total.max(1));
            (1.0 - t / 0.08).max(0.0)
        }
        _ => 0.0,
    };
    let to_world = |q: Vec2| {
        let x = q.x - WAIST.x;
        at + Vec2::new(if right { x } else { -x }, q.y - WAIST.y)
    };
    let foot =
        (WAIST.y + (w.still - w.surface).max(0.0) + UNDER - sunk).clamp(0.0, H as f32) as i32;
    for y in 0..foot {
        let mut x = 0;
        while x < W as i32 {
            let Some((col, a)) = c.get(x, y) else { break };
            if a == 0.0 {
                x += 1;
                continue;
            }
            let from = x;
            while x < W as i32 && c.get(x, y) == Some((col, a)) {
                x += 1;
            }
            //* Lit from under, strongest just over the surface.
            let low = (1.0 - (WAIST.y - y as f32) / 44.0).clamp(0.0, 1.0);
            let colour = if flash > 0.0 {
                mix(col, rgb(255, 250, 235), flash)
            } else if heat > 0.0 && col == OUTLINE {
                mix(OUTLINE, rgb(255, 150, 60), heat)
            } else {
                mix(col, rgb(255, 120, 40), 0.42 * low * low)
            };
            let wide = (x - from) as f32;
            let left = if right {
                from as f32 - WAIST.x
            } else {
                WAIST.x - x as f32
            };
            ctx.draw_rect_layer(
                RenderLayer::World,
                at + Vec2::new(left, y as f32 - WAIST.y),
                Vec2::new(wide, 1.0),
                linear(colour, 1.0),
            );
        }
    }
    let fire = if e.is_kneeling() {
        0.12
    } else {
        0.5 + 0.4 * heat
    };
    world.glow(
        ctx,
        to_world(marks.grate),
        44.0,
        [
            1.0,
            0.5,
            0.16,
            fire * (1.0 - 0.7 * w.bow) * (1.0 - sunk / 45.0).max(0.0),
        ],
    );
    //* Where he comes through, the metal is brighter before he shows.
    let through = Vec2::new(at.x, w.surface.round());
    world.glow(ctx, through, 60.0, [1.0, 0.42, 0.12, 0.4]);
    if marks.held > 0.05 && matches!(e.state, EnemyState::Aim { .. }) {
        let hand = to_world(marks.hand);
        lump(ctx, RenderLayer::World, hand, 11.0 * marks.held, time);
        world.glow(ctx, hand, 34.0, [1.0, 0.6, 0.2, 0.8 * marks.held]);
    }
    //? The maul as it starts up, and at the top: the same glint the other workers give.
    if matches!(e.state, EnemyState::MeleeWindup { .. }) && heat > 0.75 {
        let g = to_world(marks.maul).round();
        let s = (14.0 * (heat - 0.75) / 0.25).round();
        for (o, size) in [
            (Vec2::new(-s, 0.0), Vec2::new(s * 2.0 + 1.0, 1.0)),
            (Vec2::new(0.0, -s), Vec2::new(1.0, s * 2.0 + 1.0)),
        ] {
            ctx.draw_rect_additive_layer(
                RenderLayer::Effects,
                g + o,
                size,
                [1.0, 0.85, 0.55, 0.85],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enemy::EnemyType;

    fn him(state: EnemyState, act: Act) -> (Enemy, Wade) {
        let mut e = Enemy::new(Vec2::new(300.0, 162.0), EnemyType::Warden);
        e.state = state;
        e.windup_total = 48;
        e.entity.facing_right = true;
        let mut w = Wade::new(0.0, 600.0, 200.0);
        w.act = act;
        (e, w)
    }

    #[test]
    fn what_he_throws_leaves_from_his_hand() {
        for (behind, x) in [
            (0.0, crate::wader::HAND_AHEAD),
            (1.0, -crate::wader::HAND_BEHIND),
        ] {
            let (e, mut w) = him(EnemyState::Aim { timer: 1 }, Act::Ball);
            w.behind = behind;
            let (_, marks) = picture(&e, &w, 0.4);
            let off = marks.hand - WAIST - Vec2::new(x, -72.0);
            assert!(off.length() < 18.0, "{behind}: {off} from it");
        }
    }

    #[test]
    fn he_goes_on_under_the_metal_whatever_he_does() {
        use EnemyState::*;
        for state in [
            Approach,
            Attacking,
            MeleeWindup { timer: 20 },
            MeleeWindup { timer: 2 },
            Aim { timer: 20 },
            Cooldown { timer: 9 },
            Staggered { timer: 60 },
            Kneeling,
        ] {
            for act in [Act::Hammer, Act::Wave, Act::Ball] {
                for bow in [0.0, 1.0] {
                    let (e, mut w) = him(state, act);
                    w.bow = bow;
                    let (c, _) = picture(&e, &w, 0.4);
                    //* As far down as the fullest pit bares him.
                    for y in WAIST.y as i32 - 10..(WAIST.y + 48.0 + UNDER) as i32 {
                        let there = (0..W as i32)
                            .filter(|x| c.get(*x, y).is_some_and(|p| p.1 > 0.0))
                            .count();
                        assert!(there >= 14, "{state:?} {act:?}: {there} px at row {y}");
                    }
                }
            }
        }
    }
}
