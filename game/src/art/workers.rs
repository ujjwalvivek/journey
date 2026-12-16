/**--------------------------------------------------------------------------------
 *!  The Caster and the Bearer (step 11, CAST.md), on the Ringer's canvas and palette.
 *?  The Caster is lean, under a wide leather hat, a pot of molten bronze hanging from
 *?  one hand and a long ladle in the other. Its tell is the ladle dipping into the pot
 *?  and coming up full. The Bearer is broad and low behind a bell held by its crown.
 *?  Its tell is the bell drawn back and down as it plants its feet; broken, the bell
 *?  is knocked round behind it and its chest is open.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, mix, rgb, scale};
use super::ringer::{
    APRON, APRON_DARK, BOOTS, BRONZE, BRONZE_DARK, BRONZE_HI, CLOAK, CLOAK_DARK, HANDLE, IRON,
    IRON_HI, Look, ORIGIN, PLATE, PLATE_DARK, PLATE_HI, SKIN, SKIN_DARK, SLIT, TROUSERS, WRAP,
    WRAP_DARK,
};
use super::tuner::{angle_vec, disc, ease, fill_polygon, line, rotate};
use crate::enemy::EnemyState;
use engine::Vec2;

const HIDE: Rgb = rgb(112, 70, 44);
const HIDE_HI: Rgb = rgb(158, 106, 66);
const HIDE_DARK: Rgb = rgb(66, 40, 28);
const COAT: Rgb = rgb(74, 62, 58);
const COAT_DARK: Rgb = rgb(48, 40, 40);
const HOT: Rgb = rgb(255, 214, 130);
const WARM: Rgb = rgb(255, 136, 44);
//? Where the Caster's pot hangs, from the point between its feet.
pub(super) const POT: Vec2 = Vec2::new(-7.0, -9.0);

type Leg = (f32, f32);

//? Hip to boot, bent at the knee.
fn leg(c: &mut Canvas, root: Vec2, (a, b): Leg, len: f32, thick: f32, shade: f32) {
    let knee = root + angle_vec(a) * len;
    let foot = knee + angle_vec(a - b) * (len + 0.5);
    line(c, root, knee, thick, scale(TROUSERS, shade));
    line(c, knee, foot, thick * 0.85, scale(TROUSERS, shade));
    line(c, foot, foot + Vec2::new(2.2, 0.0), thick * 0.7, BOOTS);
}

fn stride(phase: f32) -> (Leg, Leg) {
    (
        (0.45 * phase.sin(), 0.2 + 0.6 * (-phase.cos()).max(0.0)),
        (-0.45 * phase.sin(), 0.2 + 0.6 * phase.cos().max(0.0)),
    )
}

//? Returns where the ladle's bowl is.
pub(super) fn caster(c: &mut Canvas, look: &Look, time: f32) -> Vec2 {
    //? Lean, crouch, the ladle's angle (from straight down, forward positive), how far out
    //? the hand is, and the legs.
    let still = ((0.22, 0.12), (-0.2, 0.1));
    let (mut lean, mut crouch, mut ladle, mut reach, mut legs) =
        (0.04, (time * 1.7).sin() * 0.4, 0.75, 0.6, still);
    let mut full = 0.0;
    match look.state {
        EnemyState::Patrol { .. } if look.walking => {
            let phase = time * 5.0;
            legs = stride(phase);
            crouch = phase.sin().abs() * 0.8;
            ladle = 0.75 + 0.1 * phase.sin();
        }
        EnemyState::MeleeWindup { .. } => {
            //? Back and down into the pot, then up and over the shoulder, brimming.
            let dip = ease((look.windup_t / 0.35).min(1.0));
            let lift = ease(((look.windup_t - 0.42) / 0.45).clamp(0.0, 1.0));
            ladle = 0.75 - 1.75 * dip - 1.75 * lift;
            reach = 0.6 + 0.2 * dip + 0.2 * lift;
            lean = 0.04 - 0.1 * dip - 0.14 * lift;
            crouch = 2.0 * dip - 1.6 * lift;
            full = if look.windup_t > 0.36 { 1.0 } else { 0.0 };
            legs = ((0.4, 0.3), (-0.4, 0.2));
        }
        EnemyState::Cooldown { timer } => {
            //? Flung: the arm whips over and follows through, then it draws back.
            let t = ease(((46.0 - f32::from(timer)) / 9.0).clamp(0.0, 1.0));
            let back = ease(((24.0 - f32::from(timer)) / 18.0).clamp(0.0, 1.0));
            ladle = -2.75 - 2.6 * t;
            lean = -0.2 + 0.5 * t * (1.0 - back);
            reach = 1.0 - 0.4 * back;
            if back > 0.0 {
                ladle = 0.93 - 0.18 * back;
            }
            if look.walking {
                legs = stride(time * 8.0);
            } else {
                legs = ((0.5, 0.45), (-0.45, 0.2));
            }
        }
        EnemyState::Staggered { .. } => {
            lean = -0.4;
            crouch = 1.0;
            ladle = -1.3 + (time * 5.0).sin() * 0.12;
            reach = 0.9;
            legs = ((0.7, 0.3), (-0.1, 0.9));
        }
        EnemyState::Dead => {
            lean = 0.8;
            crouch = 6.0;
            ladle = 2.4;
            legs = ((1.2, 2.0), (0.8, 1.8));
        }
        _ => {}
    }

    let hip = ORIGIN + Vec2::new(0.0, -14.0 + crouch);
    let shoulder = hip + rotate(Vec2::new(0.0, -12.0), lean);
    let across = rotate(Vec2::new(1.0, 0.0), lean);
    let head = shoulder + rotate(Vec2::new(0.8, -4.0), lean);
    let dir = angle_vec(ladle);
    let hand = shoulder + Vec2::new(1.0, 1.5) + dir * (8.5 * reach);

    leg(c, hip + Vec2::new(-1.3, 0.0), legs.1, 7.0, 2.7, 0.75);

    //? The pot on its bail, hanging straight down from the far hand.
    let pot = ORIGIN + POT + Vec2::new(0.0, crouch * 0.4);
    let grip = pot - Vec2::new(0.0, 6.5);
    line(c, shoulder - across * 2.2, grip, 2.2, SKIN_DARK);
    line(c, grip, pot + Vec2::new(-3.5, -2.0), 0.8, IRON_HI);
    line(c, grip, pot + Vec2::new(3.5, -2.0), 0.8, IRON_HI);
    let bowl = [
        pot + Vec2::new(-4.2, -2.0),
        pot + Vec2::new(4.2, -2.0),
        pot + Vec2::new(3.0, 3.6),
        pot + Vec2::new(-3.0, 3.6),
    ];
    fill_polygon(c, &bowl, IRON);
    line(c, bowl[0] + Vec2::new(0.8, 1.0), bowl[3], 0.9, IRON_HI);
    line(
        c,
        bowl[0] + Vec2::new(0.6, 0.0),
        bowl[1] - Vec2::new(0.6, 0.0),
        1.6,
        WARM,
    );
    line(
        c,
        pot + Vec2::new(-1.8, -2.2),
        pot + Vec2::new(1.6, -2.2),
        0.8,
        HOT,
    );

    //? A long coat, open over the legs, under a hide apron.
    let coat = [
        shoulder - across * 3.0,
        shoulder + across * 2.8,
        hip + Vec2::new(3.2, 1.0),
        hip + Vec2::new(3.0, 8.5),
        hip + Vec2::new(-4.6, 9.0),
        hip + Vec2::new(-3.0, 0.0),
    ];
    fill_polygon(c, &coat, COAT);
    line(c, coat[0], coat[5], 1.1, COAT_DARK);
    line(c, coat[5], coat[4], 1.1, COAT_DARK);
    leg(c, hip + Vec2::new(1.3, 0.0), legs.0, 7.0, 2.7, 1.0);
    let apron = [
        shoulder + across * 0.2 + Vec2::new(0.0, 3.0),
        shoulder + across * 3.2 + Vec2::new(0.0, 3.0),
        hip + Vec2::new(3.8, 0.0),
        hip + Vec2::new(4.0, 6.5),
        hip + Vec2::new(-0.6, 6.5),
        hip + Vec2::new(-0.4, 0.0),
    ];
    fill_polygon(c, &apron, HIDE);
    line(c, apron[1], apron[2], 0.9, HIDE_HI);
    line(c, apron[5], apron[2], 1.0, HIDE_DARK);

    //? Wrapped ears and jaw, the hat's wide brim over them.
    disc(c, head, 3.3, WRAP);
    line(
        c,
        head + Vec2::new(-2.6, -0.5),
        head + Vec2::new(-1.6, 2.6),
        1.0,
        WRAP_DARK,
    );
    line(
        c,
        head + Vec2::new(0.6, 0.2),
        head + Vec2::new(3.0, 0.2),
        1.0,
        SLIT,
    );
    line(
        c,
        head + Vec2::new(-2.8, 1.4),
        head + Vec2::new(-4.6, 3.6),
        1.0,
        WRAP_DARK,
    );
    let hat = head + rotate(Vec2::new(0.0, -1.8), lean);
    let crown = [
        hat + across * -2.8,
        hat + across * 2.8,
        hat + across * 1.9 - Vec2::new(0.0, 3.6),
        hat + across * -2.1 - Vec2::new(0.0, 3.4),
    ];
    fill_polygon(c, &crown, HIDE);
    line(
        c,
        hat - across * 6.6 + Vec2::new(0.0, 0.8),
        hat + across * 6.6,
        1.5,
        HIDE_DARK,
    );
    line(
        c,
        hat - across * 5.0,
        hat + across * 6.0 - Vec2::new(0.0, 0.8),
        0.8,
        HIDE_HI,
    );

    //? The ladle: a long iron rod, a small deep bowl across its end.
    let end = hand + dir * 12.0;
    line(c, hand - dir * 4.0, end, 1.1, IRON_HI);
    let side = Vec2::new(-dir.y, dir.x);
    disc(c, end + dir * 1.6, 2.6, IRON);
    let mouth = if full > 0.0 { HOT } else { scale(WARM, 0.75) };
    disc(c, end + dir * 1.6 - Vec2::new(0.0, 0.9), 1.6, mouth);
    if full > 0.0 {
        disc(c, end + dir * 1.6 - Vec2::new(0.0, 0.4), 2.2, WARM);
        disc(c, end + dir * 1.6 - Vec2::new(0.0, 0.9), 1.5, HOT);
        //* A string running off the lip as it comes up.
        if look.windup_t < 0.8 {
            line(
                c,
                end + side * 1.5,
                end + side * 1.5 + Vec2::new(0.0, 3.5),
                0.8,
                WARM,
            );
        }
    }
    line(c, shoulder + across * 1.8, hand, 2.3, COAT);
    disc(c, hand, 1.5, HIDE);
    end + dir * 1.6
}

//? A bell seen from the side: `crown` is the middle of its top, `down` the way its mouth
//? points. Drawn big enough to hide behind.
fn shield(c: &mut Canvas, crown: Vec2, down: Vec2, ring: f32) {
    const PROFILE: [(f32, f32); 9] = [
        (0.0, 2.2),
        (1.0, 4.0),
        (3.0, 4.9),
        (8.0, 5.5),
        (13.0, 6.3),
        (17.0, 7.6),
        (19.5, 9.0),
        (21.0, 9.4),
        (22.0, 8.8),
    ];
    let side = Vec2::new(down.y, -down.x);
    let at = |t: f32, w: f32| crown + down * t + side * w;
    let band = |c: &mut Canvas, from: f32, to: f32, col: Rgb| {
        let mut poly: Vec<Vec2> = PROFILE.iter().map(|&(t, w)| at(t, w * from)).collect();
        poly.extend(PROFILE.iter().rev().map(|&(t, w)| at(t, w * to)));
        fill_polygon(c, &poly, col);
    };
    let lit = |c: Rgb| mix(c, rgb(255, 236, 190), 0.55 * ring);
    disc(c, crown - down * 1.0, 1.9, BRONZE_DARK);
    band(c, 1.0, -1.0, lit(BRONZE_DARK));
    band(c, 0.72, -0.45, lit(BRONZE));
    band(c, 0.5, 0.22, lit(BRONZE_HI));
    //? The inscription's rule lines and the heavy lip.
    line(c, at(4.4, -4.6), at(4.4, 4.8), 0.8, scale(BRONZE_DARK, 0.8));
    line(c, at(7.4, -4.9), at(7.4, 5.1), 0.8, scale(BRONZE_DARK, 0.8));
    for k in 0..4 {
        let w = -3.0 + k as f32 * 2.0;
        line(c, at(5.6, w), at(6.4, w), 0.8, BRONZE_HI);
    }
    line(
        c,
        at(18.2, -7.6),
        at(18.2, 7.8),
        0.8,
        scale(BRONZE_DARK, 0.8),
    );
    line(c, at(22.4, -7.6), at(22.4, 7.6), 1.1, SLIT);
}

//? Returns the middle of its bell.
pub(super) fn bearer(c: &mut Canvas, look: &Look, time: f32) -> Vec2 {
    const K: f32 = 1.28;
    let still = ((0.32, 0.25), (-0.3, 0.2));
    //? The bell: where its crown is from the shoulders, and how far its mouth is tipped
    //? forward.
    let breath = (time * 1.6).sin() * 0.4;
    let (mut lean, mut crouch, mut bell, mut tip, mut legs) =
        (0.1, breath, Vec2::new(11.5, -1.0), 0.04, still);
    let mut broken = false;
    match look.state {
        EnemyState::Patrol { .. } | EnemyState::Approach if look.walking => {
            let pace = if matches!(look.state, EnemyState::Approach) {
                6.5
            } else {
                3.6
            };
            let phase = time * pace;
            legs = stride(phase);
            crouch = phase.sin().abs() * 1.2;
            bell.y += (phase * 2.0).sin() * 0.7;
            lean = 0.14;
        }
        EnemyState::MeleeWindup { .. } => {
            //? Feet wide, the bell drawn in against the chest and down.
            let t = ease((look.windup_t / 0.6).min(1.0));
            let shake = if look.windup_t > 0.75 {
                (time * 55.0).sin() * 0.5
            } else {
                0.0
            };
            lean = 0.1 - 0.24 * t;
            crouch = 4.0 * t;
            bell += Vec2::new(-6.0 * t + shake, 3.0 * t);
            tip = 0.04 - 0.3 * t;
            legs = (
                (0.32 + 0.35 * t, 0.25 + 0.5 * t),
                (-0.3 - 0.35 * t, 0.2 + 0.2 * t),
            );
        }
        EnemyState::Attacking => {
            let t = ease((look.attack_t / 0.28).min(1.0));
            let home = ease(((look.attack_t - 0.55) / 0.45).clamp(0.0, 1.0));
            let out = t * (1.0 - 0.7 * home);
            lean = -0.14 + 0.5 * out;
            crouch = 4.0 - 1.5 * out;
            bell += Vec2::new(-6.0 + 14.0 * out, 3.0 - 4.0 * out);
            tip = -0.26 + 0.75 * out;
            legs = ((0.8, 0.7), (-0.7, 0.2));
        }
        EnemyState::Cooldown { .. } => {
            lean = 0.22;
            crouch = 2.5 + breath * 2.0;
            bell += Vec2::new(0.0, 3.0);
            tip = 0.1;
            legs = ((0.5, 0.5), (-0.45, 0.3));
        }
        EnemyState::Staggered { .. } => {
            //? Broken: the bell drags at the end of a slack arm, the chest is bare.
            broken = true;
            lean = -0.3 + (time * 4.0).sin() * 0.04;
            crouch = 2.0;
            legs = ((0.7, 0.4), (-0.35, 0.8));
        }
        EnemyState::Dead => {
            broken = true;
            lean = 0.8;
            crouch = 7.0;
            legs = ((1.2, 2.0), (0.8, 1.8));
        }
        _ => {}
    }
    if look.ring > 0.0 {
        bell.x += (time * 90.0).sin() * 1.4 * look.ring - 2.0 * look.ring;
    }

    let hip = ORIGIN + Vec2::new(0.0, -13.0 * K + crouch);
    let shoulder = hip + rotate(Vec2::new(0.0, -11.0 * K), lean);
    let across = rotate(Vec2::new(1.0, 0.0), lean);
    //* Head sunk between the shoulders.
    let head = shoulder + rotate(Vec2::new(2.2, -4.2), lean);

    leg(c, hip + Vec2::new(-2.6, 0.0), legs.1, 6.5 * K, 4.4, 0.75);
    if broken {
        //? Knocked round behind it, the bell drags at the end of a slack arm.
        let hand = shoulder + Vec2::new(-12.0, 6.0);
        let hang = angle_vec(-0.45 + (time * 3.0).sin() * 0.08);
        line(c, shoulder - across * 3.0, hand, 3.6, SKIN_DARK);
        let low = (hand.y + hang.y * 23.0 - ORIGIN.y).max(0.0);
        shield(c, hand - Vec2::new(0.0, low), hang, look.ring);
    } else {
        let hand = shoulder + bell + Vec2::new(-3.0, 6.0);
        line(c, shoulder - across * 3.0, hand, 3.6, SKIN_DARK);
    }

    //? A barrel of a body: bronze plate in front, a bare strapped back.
    let torso = [
        shoulder - across * 6.4 + Vec2::new(0.0, 1.0),
        shoulder - across * 3.0 - Vec2::new(0.0, 2.4),
        shoulder + across * 5.0 - Vec2::new(0.0, 1.0),
        hip + Vec2::new(5.4, -1.0),
        hip + Vec2::new(-5.2, -1.0),
    ];
    fill_polygon(c, &torso, SKIN);
    let plate = [
        torso[1] + across * 3.4,
        torso[2],
        torso[3],
        hip + Vec2::new(0.6, -1.0),
    ];
    fill_polygon(c, &plate, BRONZE_DARK);
    line(
        c,
        torso[2] - across * 1.2,
        torso[3] - Vec2::new(1.2, 0.0),
        1.2,
        BRONZE,
    );
    //? Straps crossing the back: this is the side to strike.
    line(
        c,
        torso[0] + Vec2::new(0.5, 1.5),
        hip + Vec2::new(0.0, -3.0),
        1.3,
        APRON_DARK,
    );
    line(
        c,
        torso[4] + Vec2::new(0.5, -3.0),
        torso[1] + across * 2.6,
        1.3,
        APRON_DARK,
    );
    line(c, torso[0], torso[4], 1.0, SKIN_DARK);
    let apron = [
        hip + Vec2::new(-5.4, -2.0),
        hip + Vec2::new(5.8, -2.0),
        hip + Vec2::new(6.2, 8.0),
        hip + Vec2::new(-4.6, 8.0),
    ];
    fill_polygon(c, &apron, APRON);
    line(c, apron[0], apron[1], 1.8, APRON_DARK);
    line(c, apron[3], apron[2], 1.0, APRON_DARK);
    leg(c, hip + Vec2::new(2.6, 0.0), legs.0, 6.5 * K, 4.4, 1.0);

    //? Wrapped head, an iron band over the brow.
    disc(c, head, 4.1, WRAP);
    line(
        c,
        head + Vec2::new(-3.6, -1.0),
        head + Vec2::new(-2.0, 3.0),
        1.0,
        WRAP_DARK,
    );
    line(
        c,
        head + Vec2::new(-3.8, 1.2),
        head + Vec2::new(-6.4, 3.0),
        1.1,
        WRAP_DARK,
    );
    line(
        c,
        head + Vec2::new(-3.6, -2.0),
        head + Vec2::new(3.9, -2.0),
        1.6,
        IRON,
    );
    line(
        c,
        head + Vec2::new(0.8, 0.2),
        head + Vec2::new(3.8, 0.2),
        1.1,
        SLIT,
    );

    if broken {
        //? The other arm flung wide: nothing between her and its chest.
        let hand = shoulder + rotate(Vec2::new(10.0, -2.0), (time * 5.0).sin() * 0.12);
        line(c, shoulder + across * 3.6, hand, 3.6, SKIN);
        disc(c, hand, 2.0, SKIN);
        return shoulder;
    }
    let down = angle_vec(tip);
    //* It never sinks into the floor.
    let low = (shoulder.y + bell.y + down.y * 22.0 + 1.0 - ORIGIN.y).max(0.0);
    let crown = shoulder + bell - Vec2::new(0.0, low);
    shield(c, crown, down, look.ring);
    //? Its arm over the crown, a fist on the canon.
    line(c, shoulder + across * 3.6, crown - down * 1.5, 3.8, SKIN);
    disc(c, crown - down * 1.5, 2.3, SKIN);
    let strap = shoulder + across * 4.4;
    line(c, strap, strap + (crown - shoulder) * 0.4, 1.6, HANDLE);
    crown + down * 10.0
}

//? From the Rigger's middle up the chain to the hand that holds it.
pub(super) const RIGGER_HAND: f32 = 23.0;
const CANVAS_GREEN: Rgb = rgb(76, 86, 70);
const CANVAS_LIT: Rgb = rgb(116, 126, 98);
const CANVAS_DARK: Rgb = rgb(46, 54, 46);
const STRAP: Rgb = rgb(148, 96, 52);

//? A Rigger: slight and all reach, in a short canvas jacket and a harness, one fist on the
//? chain, one boot through a loop of it, a long billhook in the other hand. The whole body
//? lies along the chain. Returns the billhook's point.
pub(super) fn rigger(c: &mut Canvas, look: &Look, time: f32) -> Vec2 {
    let side = if look.facing_right { 1.0 } else { -1.0 };
    let swing = look.hang.map_or(0.0, |(_, _, a)| a * side);
    //* The body is drawn hanging straight down from the fist, then turned about its middle.
    let middle = ORIGIN - Vec2::new(0.0, 16.0);
    let at = |x: f32, y: f32| middle + rotate(Vec2::new(x, y), -swing);
    //? How far the hook arm is raised (0 down at its side, 1 cocked behind), how far out in
    //? front, and how much the free leg trails.
    let (mut cock, mut reach, mut trail) = (0.1, 0.2, 0.25 + (time * 1.7).sin() * 0.1);
    let mut slack = 0.0;
    match look.state {
        //? Working itself up: the free leg kicks with the swing.
        EnemyState::Approach => {
            cock = 0.3;
            trail = (look.speed * side * 0.28).clamp(-0.7, 0.9);
        }
        EnemyState::MeleeWindup { .. } => {
            //? The stop at the top: the hook goes back over its shoulder.
            cock = 0.45 + 0.55 * ease((look.windup_t / 0.5).min(1.0));
            trail = 0.9;
        }
        EnemyState::Attacking => {
            cock = 0.0;
            reach = 1.0;
            trail = -0.5;
        }
        EnemyState::Staggered { .. } | EnemyState::Dead => {
            slack = 1.0;
            cock = 0.0;
            reach = -0.2;
            trail = 0.15 + (time * 3.0).sin() * 0.15;
        }
        _ => {}
    }

    let fist = at(0.0, -RIGGER_HAND);
    let shoulder = at(1.4 - slack * 2.0, -7.5 + slack * 2.0);
    let hip = at(0.4 - slack, 3.0 + slack);
    let loop_foot = at(0.0, 14.0);

    //? The chain runs on past it to the loop its boot stands in.
    line(c, fist, loop_foot, 1.2, IRON);
    line(c, at(-2.0, 14.5), at(2.0, 14.5), 1.0, IRON_HI);

    //? Free leg, trailing behind.
    let knee = hip + rotate(Vec2::new(0.0, 5.6), -swing + trail);
    let boot = knee + rotate(Vec2::new(0.0, 5.6), -swing + trail * 1.9 + 0.35);
    line(c, hip, knee, 2.4, scale(TROUSERS, 0.75));
    line(c, knee, boot, 2.0, scale(TROUSERS, 0.75));
    line(
        c,
        boot,
        boot + rotate(Vec2::new(2.0, 0.0), -swing),
        1.8,
        BOOTS,
    );

    //? Hook arm, behind the body while it is cocked back.
    let arm_angle = if reach > 0.5 {
        1.25
    } else {
        0.35 - cock * 3.3 + reach * 0.4
    };
    let hand = shoulder + rotate(angle_vec(arm_angle), -swing) * (8.5 - slack);
    let pole = rotate(
        angle_vec(arm_angle + if reach > 0.5 { 0.35 } else { 0.5 }),
        -swing,
    );
    let tip = hand + pole * 13.0;
    let across = Vec2::new(-pole.y, pole.x);
    line(c, hand - pole * 6.0, tip, 1.1, HANDLE);
    //? The billhook: a blade that curls back toward the hand.
    let bill = [
        tip - pole * 1.0 + across * 0.5,
        tip + pole * 4.5 + across * 1.0,
        tip + pole * 4.0 - across * 3.5,
        tip + pole * 0.5 - across * 4.5,
        tip + pole * 1.5 - across * 1.2,
    ];
    fill_polygon(c, &bill, IRON);
    line(c, bill[1], bill[2], 0.9, IRON_HI);
    line(c, bill[2], bill[3], 0.8, IRON_HI);

    //? Standing leg, down to the loop.
    line(c, hip, at(1.6, 8.6), 2.4, TROUSERS);
    line(c, at(1.6, 8.6), loop_foot, 2.0, TROUSERS);
    line(
        c,
        loop_foot,
        loop_foot + rotate(Vec2::new(2.4, 0.0), -swing),
        1.8,
        BOOTS,
    );

    //? Short jacket and the harness over it.
    let body = [
        shoulder + rotate(Vec2::new(-3.2, -0.5), -swing),
        shoulder + rotate(Vec2::new(2.8, -0.5), -swing),
        hip + rotate(Vec2::new(2.6, 1.5), -swing),
        hip + rotate(Vec2::new(-3.0, 1.5), -swing),
    ];
    fill_polygon(c, &body, CANVAS_GREEN);
    line(c, body[0], body[3], 1.1, CANVAS_DARK);
    line(c, body[1], body[2], 0.9, CANVAS_LIT);
    line(c, body[0], body[2], 1.0, STRAP);
    line(c, body[3], body[2], 1.2, STRAP);

    //? The holding arm, straight up the chain.
    let back = shoulder + rotate(Vec2::new(-2.0, 0.5), -swing);
    let elbow = (back + fist) * 0.5 + rotate(Vec2::new(-1.8, 0.0), -swing);
    line(c, back, elbow, 2.2, CANVAS_GREEN);
    line(c, elbow, fist, 1.9, SKIN);
    disc(c, fist, 1.5, SKIN);
    //? Wrapped head, a knotted cloth over it with its ends flying.
    let head = shoulder + rotate(Vec2::new(2.6 + slack, -4.0 + slack * 1.8), -swing);
    disc(c, head, 3.2, WRAP);
    line(
        c,
        head + Vec2::new(0.5, 0.2),
        head + Vec2::new(2.9, 0.2),
        1.0,
        SLIT,
    );
    line(
        c,
        head + Vec2::new(-2.8, -1.6),
        head + Vec2::new(2.8, -1.8),
        1.6,
        CANVAS_DARK,
    );
    let blow = (time * 7.0).sin() * 0.8;
    for k in [0.0, 1.6] {
        line(
            c,
            head + Vec2::new(-2.6, -1.0),
            head + Vec2::new(-6.4, 0.2 + k + blow),
            0.9,
            CANVAS_DARK,
        );
    }

    if cock > 0.6 || reach > 0.5 {
        line(c, shoulder, hand, 2.0, CANVAS_LIT);
    } else {
        line(c, shoulder, hand, 2.0, CANVAS_GREEN);
    }
    disc(c, hand, 1.3, SKIN_DARK);
    tip + pole * 2.0
}

//? From the shafts' Warden's middle up the chain to its fist.
pub(super) const WARDEN_HAND: f32 = 31.0;

//? The shafts' Warden: the same iron and bell helm as the others, hung by one fist from a
//? great chain with a boot in the last link, its cloak streaming, a bell on a chain in the
//? other hand. Returns the bell.
pub(super) fn shaft_warden(c: &mut Canvas, look: &Look, time: f32) -> Vec2 {
    let side = if look.facing_right { 1.0 } else { -1.0 };
    let swing = look.hang.map_or(0.0, |(_, _, a)| a * side);
    let middle = ORIGIN - Vec2::new(0.0, 16.0);
    let turn = |v: Vec2| rotate(v, -swing);
    let at = |x: f32, y: f32| middle + turn(Vec2::new(x, y));
    //? The flail's angle (from along the body, forward positive) and how far it is let out.
    let (mut flail, mut out, mut trail) = (0.35, 0.5, (look.speed * side * 0.25).clamp(-0.6, 0.8));
    let mut slack = 0.0;
    match look.state {
        EnemyState::MeleeWindup { .. } | EnemyState::Aim { .. } => {
            let t = ease((look.windup_t / 0.6).min(1.0));
            flail = 0.35 - 3.1 * t;
            out = 0.5 + 0.4 * t;
        }
        EnemyState::Attacking => {
            flail = 1.45;
            out = 1.0;
            trail = -0.6;
        }
        EnemyState::Staggered { .. } | EnemyState::Cooldown { .. } => {
            slack = 1.0;
            flail = -0.2 + (time * 4.0).sin() * 0.2;
            trail = 0.1;
        }
        EnemyState::Kneeling | EnemyState::Dead => {
            slack = 1.6;
            flail = 0.0;
            out = 0.2;
            trail = 0.05 + (time * 1.4).sin() * 0.05;
        }
        _ => {}
    }

    let fist = at(0.0, -WARDEN_HAND);
    let shoulder = at(1.0 - slack * 2.4, -11.0 + slack * 2.5);
    let hip = at(0.4 - slack * 1.5, 5.0 + slack);
    let foot = at(0.0, 20.0);

    //? Cloak, blown back by the swing.
    let blow = (-look.speed * side * 5.0).clamp(-12.0, 12.0) + (time * 5.0).sin() * 1.5;
    let cloak = [
        shoulder + turn(Vec2::new(-5.5, -2.0)),
        shoulder + turn(Vec2::new(2.0, -2.0)),
        hip + turn(Vec2::new(-2.0 + blow * 0.5, 15.0)),
        hip + turn(Vec2::new(-12.0 + blow, 12.0)),
    ];
    fill_polygon(c, &cloak, CLOAK);
    line(c, cloak[0], cloak[3], 1.5, CLOAK_DARK);
    line(
        c,
        (cloak[0] + cloak[1]) * 0.5,
        (cloak[2] + cloak[3]) * 0.5,
        1.2,
        CLOAK_DARK,
    );

    //? The chain through its fist and down to the link it stands in.
    line(c, fist, foot, 2.0, IRON);
    line(c, at(-3.5, 20.5), at(3.5, 20.5), 1.6, IRON_HI);
    let knee = hip + turn(rotate(Vec2::new(0.0, 8.5), trail));
    let boot = knee + turn(rotate(Vec2::new(0.0, 8.5), trail * 1.8 + 0.3));
    line(c, hip, knee, 4.2, scale(PLATE, 0.7));
    line(c, knee, boot, 3.6, scale(PLATE_DARK, 0.9));
    line(c, boot, boot + turn(Vec2::new(3.0, 0.0)), 2.6, BOOTS);

    //? The flail, behind the body when it is cocked.
    let arm = turn(angle_vec(flail));
    let hand = shoulder + arm * (11.0 - slack);
    let links = turn(angle_vec(flail + if out > 0.95 { 0.25 } else { -0.15 })) * (6.0 + 12.0 * out);
    let knot = hand + links;
    for k in 0..=7 {
        let p = hand + links * (k as f32 / 7.0);
        disc(
            c,
            p,
            if k % 2 == 0 { 1.1 } else { 0.7 },
            if k % 2 == 0 { IRON_HI } else { IRON },
        );
    }
    let down = links.normalize_or(Vec2::Y);
    let wide = Vec2::new(-down.y, down.x);
    let bell = [
        knot + wide * 2.6,
        knot + wide * 4.2 + down * 5.0,
        knot + wide * 7.4 + down * 12.5,
        knot - wide * 7.4 + down * 12.5,
        knot - wide * 4.2 + down * 5.0,
        knot - wide * 2.6,
    ];
    if look.cracks < 3 {
        fill_polygon(c, &bell, BRONZE);
        line(c, bell[0] + down, bell[2] - down, 1.4, BRONZE_HI);
        line(c, bell[5], bell[3], 1.3, BRONZE_DARK);
        line(c, bell[2], bell[3], 1.8, BRONZE_DARK);
        //* Brimming with molten metal before it throws.
        if matches!(look.state, EnemyState::Aim { .. }) {
            line(c, bell[2], bell[3], 3.0, WARM);
            line(
                c,
                bell[2] * 0.75 + bell[3] * 0.25,
                bell[3] * 0.75 + bell[2] * 0.25,
                1.8,
                HOT,
            );
        }
        for k in 0..look.cracks {
            let x = -2.0 + 4.0 * f32::from(k);
            let (a, b) = (
                knot + wide * x + down * 2.0,
                knot + wide * (x + 1.5) + down * 11.0,
            );
            line(c, a, b, 1.0, SLIT);
        }
    }

    //? Standing leg, plated.
    line(c, hip, at(2.4, 12.5), 4.4, PLATE);
    line(c, at(2.4, 12.5), foot, 3.8, PLATE_DARK);
    line(c, at(1.6, 12.0), at(3.4, 12.0), 3.0, PLATE_HI);
    line(c, foot, foot + turn(Vec2::new(3.6, 0.0)), 2.8, BOOTS);

    //? Breastplate, belt and tassets.
    let body = [
        shoulder + turn(Vec2::new(-5.2, -1.0)),
        shoulder + turn(Vec2::new(4.8, -1.0)),
        hip + turn(Vec2::new(4.2, 2.0)),
        hip + turn(Vec2::new(-4.6, 2.0)),
    ];
    fill_polygon(c, &body, PLATE);
    line(c, body[0], body[3], 1.6, PLATE_DARK);
    line(
        c,
        body[1] + turn(Vec2::new(-1.6, 1.0)),
        body[2] + turn(Vec2::new(-1.4, -1.0)),
        1.2,
        PLATE_HI,
    );
    line(c, body[3], body[2], 2.2, BRONZE_DARK);
    line(
        c,
        body[3] + turn(Vec2::new(0.0, -1.2)),
        body[2] + turn(Vec2::new(0.0, -1.2)),
        0.8,
        BRONZE,
    );

    //? The arm it hangs by, with its pauldron.
    let back = shoulder + turn(Vec2::new(-2.6, 0.5));
    let elbow = (back + fist) * 0.5 + turn(Vec2::new(-2.4, 0.0));
    line(c, back, elbow, 3.8, PLATE);
    line(c, elbow, fist, 3.4, PLATE_DARK);
    disc(c, fist, 2.6, PLATE_HI);
    disc(c, back, 3.6, PLATE);
    line(
        c,
        back + turn(Vec2::new(-2.6, -1.6)),
        back + turn(Vec2::new(1.4, -3.0)),
        1.1,
        PLATE_HI,
    );

    //? The bell helm, bowed once it is beaten.
    let head = shoulder + turn(Vec2::new(3.4 + slack, -6.4 + slack * 2.2));
    let rim = head + turn(Vec2::new(0.0, 3.2));
    let helm = [
        head + turn(Vec2::new(-2.4, -5.2)),
        head + turn(Vec2::new(2.4, -5.2)),
        head + turn(Vec2::new(4.0, 0.5)),
        rim + turn(Vec2::new(5.8, 0.6)),
        rim + turn(Vec2::new(-5.8, 0.6)),
        head + turn(Vec2::new(-4.0, 0.5)),
    ];
    fill_polygon(c, &helm, BRONZE);
    line(c, helm[0], helm[5], 1.2, BRONZE_HI);
    line(c, helm[4], helm[3], 1.4, BRONZE_DARK);
    line(
        c,
        head + turn(Vec2::new(0.8, 0.2)),
        head + turn(Vec2::new(4.2, 0.2)),
        1.3,
        SLIT,
    );
    disc(c, head + turn(Vec2::new(0.0, -5.8)), 1.3, BRONZE_HI);

    //? The arm with the flail, over everything.
    line(c, shoulder + turn(Vec2::new(2.6, 0.5)), hand, 3.4, PLATE);
    disc(c, shoulder + turn(Vec2::new(2.8, 0.0)), 3.4, PLATE_HI);
    disc(c, hand, 2.0, PLATE_DARK);
    knot + down * 8.0
}

//? The Stoker: a round iron stove strapped to its chest by a harness, its pipe up over the
//? shoulder with a lid on top. Small wrapped head behind it, long gloves, a wide stance.
//? Returns the door's middle.
pub(super) fn stoker(c: &mut Canvas, look: &Look, time: f32) -> Vec2 {
    const K: f32 = 1.2;
    let breath = (time * 2.1).sin() * 0.5;
    //? `fire`: how bright the grate. `door`: how far open. `lid`: how far the lid lifts.
    let (mut lean, mut crouch, mut fire, mut door, mut lid) = (-0.06, breath, 0.35, 0.0, 0.0);
    let mut legs = ((0.36, 0.3), (-0.36, 0.25));
    let mut slack = false;
    match look.state {
        EnemyState::Patrol { .. } | EnemyState::Approach if look.walking => {
            let phase = time * 4.2;
            legs = stride(phase);
            crouch = phase.sin().abs() * 1.4;
            lean = -0.10 + phase.cos() * 0.03;
        }
        EnemyState::MeleeWindup { .. } => {
            //* Feet wide, leaning back against the weight; the fire climbs, the lid rattles.
            let t = ease((look.windup_t / 0.5).min(1.0));
            fire = 0.35 + 0.65 * look.windup_t;
            lean = -0.06 - 0.24 * t;
            crouch = 3.6 * t + (time * 60.0).sin() * 0.5 * look.windup_t;
            lid = ((time * 34.0).sin() * 0.5 + 0.5) * 2.4 * look.windup_t;
            legs = (
                (0.36 + 0.34 * t, 0.3 + 0.4 * t),
                (-0.36 - 0.34 * t, 0.25 + 0.2 * t),
            );
        }
        EnemyState::Aim { .. } => {
            fire = 1.0;
            door = ease((look.windup_t / 0.2).min(1.0));
            lean = -0.30 + 0.16 * look.windup_t;
            crouch = 3.6;
            lid = 3.0;
            legs = ((0.8, 0.7), (-0.7, 0.4));
        }
        EnemyState::Cooldown { .. } => {
            fire = 0.22;
            lean = 0.06;
            crouch = 1.5 + breath * 1.6;
        }
        EnemyState::Staggered { .. } => {
            fire = 0.0;
            lean = 0.34 + (time * 5.0).sin() * 0.04;
            crouch = 4.0;
            legs = ((0.7, 1.1), (-0.2, 0.9));
            slack = true;
        }
        EnemyState::Dead => {
            fire = 0.0;
            lean = 0.9;
            crouch = 8.0;
            legs = ((1.2, 2.0), (0.8, 1.8));
            slack = true;
        }
        _ => {}
    }
    let hip = ORIGIN + Vec2::new(-2.0, -12.0 * K + crouch);
    let up = rotate(Vec2::new(0.0, -1.0), lean);
    let across = rotate(Vec2::new(1.0, 0.0), lean);
    let shoulder = hip + up * 12.5;
    leg(c, hip + Vec2::new(-2.4, 0.0), legs.1, 6.0 * K, 4.0, 0.7);

    //? The pipe, behind the head, its lid on a hinge.
    let pipe = shoulder - across * 4.5 + up * 1.0;
    let top = pipe + up * 14.0;
    line(c, pipe, top, 4.4, scale(IRON, 0.75));
    line(c, pipe + across * 1.1, top + across * 1.1, 1.0, IRON_HI);
    line(c, top - across * 2.6, top + across * 2.6, 1.8, IRON);
    let hinge = top - across * 2.8 + up * 1.6;
    let cap = hinge + rotate(across, -lid * 0.28) * 6.6;
    line(c, hinge, cap, 2.2, BRONZE);
    line(c, hinge + up * 0.8, cap + up * 0.8, 0.8, BRONZE_HI);

    //? Back and shoulders, under a hide coat.
    let torso = [
        shoulder - across * 5.2,
        shoulder + across * 3.0 + up * 1.6,
        hip + Vec2::new(4.0, 0.0),
        hip + Vec2::new(-5.2, 0.0),
    ];
    fill_polygon(c, &torso, HIDE);
    line(c, torso[0], torso[3], 1.4, HIDE_DARK);
    let skirt = [
        hip + Vec2::new(-5.6, -1.5),
        hip + Vec2::new(5.0, -1.5),
        hip + Vec2::new(5.6, 7.0),
        hip + Vec2::new(-6.4, 8.0),
    ];
    fill_polygon(c, &skirt, HIDE_DARK);
    leg(c, hip + Vec2::new(2.6, 0.0), legs.0, 6.0 * K, 4.0, 1.0);

    //? Head low behind the stove: wraps, and round smoked glasses.
    let head = shoulder + across * 1.6 + up * 4.6;
    disc(c, head, 3.9, WRAP);
    line(
        c,
        head - across * 3.4 + up * 1.2,
        head - across * 1.8 - up * 2.8,
        1.0,
        WRAP_DARK,
    );
    line(c, head - across * 3.6, head + across * 3.8, 1.3, SLIT);
    disc(c, head + across * 2.2, 1.7, SLIT);
    if fire > 0.5 {
        disc(c, head + across * 2.6, 0.8, WARM);
    }

    //? The stove: a drum with two hoops, rounded at top and bottom.
    let belly = hip + across * 7.6 + up * 7.0;
    let drum = [
        (-5.0, 10.0),
        (4.4, 10.0),
        (7.4, 6.5),
        (7.8, -5.5),
        (5.0, -9.0),
        (-5.0, -9.0),
    ]
    .map(|(x, y)| belly + across * x + up * y);
    fill_polygon(c, &drum, IRON);
    fill_polygon(
        c,
        &[
            drum[0],
            belly + across * -1.5 + up * 10.0,
            belly + across * -1.5 - up * 9.0,
            drum[5],
        ],
        scale(IRON, 0.62),
    );
    for h in [6.6, -6.2] {
        line(
            c,
            belly - across * 5.0 + up * h,
            belly + across * 7.4 + up * h,
            1.3,
            BRONZE_DARK,
        );
    }
    line(c, drum[0], drum[1], 1.2, IRON_HI);
    //* Iron this near the fire goes red.
    if fire > 0.45 {
        let k = (fire - 0.45) / 0.55;
        line(
            c,
            belly + across * 6.6 + up * 4.8,
            belly + across * 6.9 - up * 4.6,
            1.6,
            mix(IRON, rgb(206, 64, 24), k),
        );
    }
    //? The door in front, seen nearly edge-on, with the fire behind its bars.
    let mouth = belly + across * 4.6;
    let coal = if fire <= 0.0 {
        SLIT
    } else {
        mix(rgb(120, 34, 16), HOT, fire * fire)
    };
    fill_polygon(
        c,
        &[(-3.2, 4.4), (3.2, 4.4), (3.4, -4.2), (-3.2, -4.2)]
            .map(|(x, y)| mouth + across * x + up * y),
        coal,
    );
    if door > 0.05 {
        let leaf = mouth + across * 3.2 + up * 4.4;
        let out = rotate(across, -1.2 * door);
        line(c, leaf, leaf + out * 8.0, 2.0, IRON_HI);
    } else {
        for x in [-1.8, 0.4, 2.6] {
            line(
                c,
                mouth + across * x + up * 4.4,
                mouth + across * x - up * 4.2,
                0.9,
                scale(IRON, 0.7),
            );
        }
    }
    //? Straps over the shoulder, and a glove on the side of the drum.
    line(
        c,
        shoulder - across * 2.0 + up * 1.0,
        drum[0],
        1.5,
        APRON_DARK,
    );
    let hand = if slack {
        shoulder + across * 4.0 - up * 12.0
    } else {
        belly + across * 1.0 - up * 2.5
    };
    let elbow = shoulder.lerp(hand, 0.5) - across * 2.6 - up * 1.6;
    line(c, shoulder, elbow, 3.4, HIDE_HI);
    line(c, elbow, hand, 3.2, HIDE);
    disc(c, hand, 2.2, HIDE_DARK);
    mouth + across * 3.4
}

//? The Moulder. Packed in the loam mould of a bell from its knees to the top of its head,
//? iron hoops round it, only arms and legs coming out, and what it is full of showing at
//? the eyes and in every crack. Out of it, `burnt` below. Returns the rammer's iron.
pub(super) fn moulder(c: &mut Canvas, look: &Look, time: f32) -> Vec2 {
    if !look.mould {
        return burnt(c, look, time);
    }
    const LOAM: Rgb = rgb(112, 92, 76);
    const LOAM_HI: Rgb = rgb(158, 134, 110);
    const LOAM_DARK: Rgb = rgb(66, 53, 46);
    let breath = (time * 1.6).sin() * 0.5;
    //? `iron`: the rammer from straight down, forward positive. `grip`: how far out.
    let (mut lean, mut crouch, mut iron, mut grip) = (0.06, breath, 0.55, 9.0);
    let mut legs = ((0.30, 0.2), (-0.34, 0.2));
    let mut fire = 0.35 + 0.08 * breath;
    match look.state {
        EnemyState::Patrol { .. } | EnemyState::Approach if look.walking => {
            let phase = time * 5.2;
            legs = stride(phase);
            crouch = phase.sin().abs() * 1.8;
            lean = 0.08 + phase.cos() * 0.05;
        }
        EnemyState::MeleeWindup { .. } => {
            let t = ease((look.windup_t / 0.45).min(1.0));
            let shake = (time * 55.0).sin() * 0.03 * (1.0 - look.dip);
            iron = 0.55 + 3.05 * t - 1.70 * look.dip + shake;
            grip = 9.0 + 5.0 * t;
            lean = 0.06 - 0.20 * t + 0.34 * look.dip;
            crouch = 0.5 + 2.6 * look.dip;
            legs = ((0.50, 0.3), (-0.46, 0.25));
            fire = if look.glints { 1.0 } else { 0.45 + 0.2 * t };
        }
        EnemyState::Attacking => {
            (lean, crouch, iron, grip) = (0.34, 3.4, 1.08, 15.0);
            legs = ((0.66, 0.6), (-0.55, 0.2));
            fire = 1.0;
        }
        EnemyState::Cooldown { .. } => {
            (lean, crouch, iron, grip) = (0.36, 3.0 + breath * 1.5, 0.88, 14.0);
            legs = ((0.60, 0.6), (-0.45, 0.3));
        }
        _ => {}
    }
    let foot = ORIGIN;
    let hip = foot + Vec2::new(0.0, -13.0 + crouch);
    let up = rotate(Vec2::new(0.0, -1.0), lean);
    let across = rotate(Vec2::new(1.0, 0.0), lean);
    let at = |x: f32, y: f32| hip + across * x + up * y;
    leg(c, hip + Vec2::new(-6.0, 0.0), legs.1, 6.6, 5.6, 0.7);

    let way = angle_vec(iron);
    let near = at(10.0, 21.0);
    let hands = near + way * grip;
    let far_hand = hands - way * 7.0;
    line(c, at(-4.0, 22.0), far_hand, 5.0, SKIN_DARK);

    //? The mould: a bell's outline, thick as a wall.
    const SIDE: [(f32, f32); 8] = [
        (17.5, -4.0),
        (17.0, 3.0),
        (15.0, 12.0),
        (14.0, 22.0),
        (12.5, 30.0),
        (9.5, 36.0),
        (5.0, 39.5),
        (0.0, 41.0),
    ];
    let mut shell: Vec<Vec2> = SIDE.iter().map(|(x, y)| at(*x, *y)).collect();
    shell.extend(SIDE.iter().rev().skip(1).map(|(x, y)| at(-x, *y)));
    fill_polygon(c, &shell, LOAM);
    let mut dark: Vec<Vec2> = SIDE.iter().map(|(x, y)| at(-x, *y)).collect();
    dark.extend(SIDE.iter().rev().map(|(x, y)| at(-x * 0.52, *y)));
    fill_polygon(c, &dark, LOAM_DARK);
    let mut lit: Vec<Vec2> = SIDE[..6].iter().map(|(x, y)| at(*x - 1.0, *y)).collect();
    lit.extend(SIDE[..6].iter().rev().map(|(x, y)| at(*x - 4.5, *y)));
    fill_polygon(c, &lit, LOAM_HI);
    //* The ragged foot of it, and the hoops that hold it.
    for (x, y) in [(-12.0, -5.5), (-4.0, -6.5), (5.0, -5.5), (13.0, -6.5)] {
        disc(
            c,
            at(x, y + 2.0),
            2.8,
            if x < 0.0 { LOAM_DARK } else { LOAM },
        );
    }
    for (y, half) in [(2.0, 17.6), (17.0, 15.0), (31.0, 12.4)] {
        line(c, at(-half, y), at(half, y), 2.6, IRON);
        line(c, at(-half * 0.2, y + 0.8), at(half, y + 0.8), 1.0, IRON_HI);
    }
    //? What it is full of.
    let glow = mix(rgb(150, 44, 18), HOT, fire);
    for crack in [
        [(-9.0, 27.0), (-5.0, 22.0), (-8.0, 19.0)],
        [(3.0, 14.0), (6.0, 9.0), (3.0, 4.0)],
        [(-4.0, 13.0), (-8.0, 8.0), (-6.0, 4.0)],
        [(8.0, 28.0), (10.0, 23.0), (7.0, 19.5)],
    ] {
        for w in crack.windows(2) {
            let (a, b) = (at(w[0].0, w[0].1), at(w[1].0, w[1].1));
            line(c, a, b, 2.4, SLIT);
            line(c, a, b, 1.0, glow);
        }
    }
    line(c, at(1.0, 26.0), at(11.5, 26.0), 3.6, SLIT);
    line(c, at(4.0, 26.0), at(6.0, 26.0), 1.8, glow);
    line(c, at(8.6, 26.0), at(10.4, 26.0), 1.8, glow);
    leg(c, hip + Vec2::new(6.0, 0.0), legs.0, 6.6, 5.6, 1.0);

    //? A rammer to match: a pole like a post, a foot like an anvil, hot along its edge.
    let end = hands + way * 13.0;
    line(c, hands - way * 14.0, end, 2.8, HANDLE);
    let side = Vec2::new(way.y, -way.x);
    line(c, end - way * 3.0, end, 5.0, BRONZE_DARK);
    let block = [
        end + side * 9.0,
        end + side * 9.0 + way * 6.0,
        end - side * 9.0 + way * 6.0,
        end - side * 9.0,
    ];
    fill_polygon(c, &block, IRON);
    line(c, block[0], block[3], 1.4, IRON_HI);
    line(
        c,
        block[1],
        block[2],
        1.8,
        mix(IRON, HOT, (fire - 0.3).max(0.0)),
    );
    line(c, near, hands, 5.4, SKIN);
    line(c, hands - way * 4.5, hands - way * 1.5, 6.0, WRAP);
    disc(c, hands, 3.0, SKIN);
    disc(c, far_hand, 2.8, SKIN_DARK);
    end + way * 3.0
}

//? What was in the mould: lean, burnt black, the heat still running in it, bandages
//? streaming off, a piece of the mould left on one shoulder. Low to the ground, the rammer
//? broken short in one fist.
fn burnt(c: &mut Canvas, look: &Look, time: f32) -> Vec2 {
    const CHAR: Rgb = rgb(58, 38, 40);
    const CHAR_HI: Rgb = rgb(104, 68, 62);
    const CHAR_DARK: Rgb = rgb(34, 24, 28);
    let breath = (time * 6.0).sin() * 0.5;
    let (mut lean, mut crouch, mut iron, mut grip) = (0.50, 3.0 + breath, -0.7, 8.0);
    let mut legs = ((0.75, 0.9), (-0.45, 0.5));
    let mut fire = 0.55;
    let mut blown = 0.35;
    match look.state {
        EnemyState::Approach | EnemyState::Patrol { .. } if look.walking => {
            let phase = time * 15.0;
            legs = (
                (0.95 * phase.sin(), 0.4 + 1.1 * (-phase.cos()).max(0.0)),
                (-0.95 * phase.sin(), 0.4 + 1.1 * phase.cos().max(0.0)),
            );
            (lean, crouch, iron, blown) = (0.72, 2.5, -1.2, 1.0);
        }
        EnemyState::MeleeWindup { .. } => {
            let t = ease((look.windup_t / 0.5).min(1.0));
            iron = -0.7 - 2.1 * t + 1.6 * look.dip;
            grip = 8.0 + 3.0 * t;
            lean = 0.50 - 0.34 * t + 0.4 * look.dip;
            crouch = 3.0 + 1.5 * look.dip;
            fire = if look.glints { 1.0 } else { 0.6 };
        }
        EnemyState::Attacking => {
            (lean, crouch, iron, grip) = (0.80, 4.0, 1.25, 12.0);
            legs = ((1.0, 0.8), (-0.8, 0.2));
            (fire, blown) = (1.0, 1.0);
        }
        //* Landing out of the burst, and out of every blow.
        EnemyState::Cooldown { .. } => {
            (lean, crouch, iron) = (0.62, 6.0 + breath, 0.3);
            legs = ((0.95, 1.6), (-0.3, 1.2));
        }
        EnemyState::Staggered { .. } => {
            (lean, crouch, iron) = (-0.42, 2.0, -1.8 + (time * 6.0).sin() * 0.12);
            legs = ((0.75, 0.4), (-0.05, 0.9));
            fire = 0.35;
        }
        EnemyState::Dead => {
            (lean, crouch, iron, fire) = (0.95, 8.0, 1.3, 0.1);
            legs = ((1.2, 2.0), (0.8, 1.8));
        }
        _ => {}
    }
    let hip = ORIGIN + Vec2::new(-2.0, -14.0 + crouch);
    let up = rotate(Vec2::new(0.0, -1.0), lean);
    let across = rotate(Vec2::new(1.0, 0.0), lean);
    let shoulder = hip + up * 13.0;
    let glow = mix(rgb(150, 40, 18), HOT, fire);
    let limb = |c: &mut Canvas, root: Vec2, (a, b): Leg, col: Rgb| {
        let knee = root + angle_vec(a) * 7.0;
        let foot = knee + angle_vec(a - b) * 7.6;
        line(c, root, knee, 3.2, col);
        line(c, knee, foot, 2.4, col);
        line(c, foot, foot + Vec2::new(2.4, 0.0), 1.8, CHAR_DARK);
        line(c, knee, knee.lerp(foot, 0.5), 0.8, glow);
    };
    limb(c, hip - Vec2::new(1.0, 0.0), legs.1, CHAR_DARK);
    //? Bandages, loose, going back from its neck and its wrist.
    for (k, long) in [(0.0f32, 15.0f32), (1.7, 11.0)] {
        let mut p = shoulder - across * 1.5 + up * (1.0 - k);
        for i in 0..(long as i32) {
            let wave = (time * 11.0 + k * 3.0 + i as f32 * 0.6).sin() * 0.5;
            let next = p + Vec2::new(-0.35 - 0.75 * blown, 0.75 - 0.6 * blown + wave);
            line(c, p, next, 1.6, if i % 5 < 3 { WRAP } else { WRAP_DARK });
            p = next;
        }
    }
    let back = shoulder - across * 1.0;
    line(c, back, back + angle_vec(lean + 0.5) * 11.0, 2.4, CHAR_DARK);

    //? Ribs you could count, lit from within.
    let torso = [
        shoulder - across * 3.8,
        shoulder + across * 3.8,
        hip + across * 2.2,
        hip - across * 2.4,
    ];
    fill_polygon(c, &torso, CHAR);
    line(c, torso[1], torso[2], 1.2, CHAR_HI);
    for k in 0..3 {
        let y = 3.5 + 3.0 * k as f32;
        let (a, b) = (shoulder - up * y, shoulder - up * (y + 1.0) + across * 2.8);
        line(c, a, b, 0.9, glow);
    }
    limb(c, hip + Vec2::new(1.0, 0.0), legs.0, CHAR);
    //* A slab of the mould it did not shake off, one hoop still round it.
    let slab = [
        shoulder - across * 6.4 + up * 2.6,
        shoulder + across * 0.8 + up * 3.8,
        shoulder + across * 1.4 - up * 2.6,
        shoulder - across * 6.0 - up * 4.4,
    ];
    fill_polygon(c, &slab, rgb(112, 92, 76));
    line(c, slab[0], slab[1], 1.2, rgb(158, 134, 110));
    line(
        c,
        slab[3].lerp(slab[0], 0.4),
        slab[2].lerp(slab[1], 0.4),
        1.4,
        IRON,
    );

    let head = shoulder + across * 2.2 + up * 4.2;
    disc(c, head, 3.3, CHAR);
    line(
        c,
        head - across * 2.4 + up * 2.0,
        head + across * 1.4 + up * 2.8,
        1.4,
        CHAR_HI,
    );
    line(c, head + across * 1.0, head + across * 3.2, 1.6, glow);

    let way = angle_vec(iron);
    let hand = shoulder + across * 1.5 + way * grip;
    line(c, shoulder + across * 1.5, hand, 2.8, CHAR_HI);
    let end = hand + way * 8.0;
    line(c, hand - way * 4.0, end, 1.8, HANDLE);
    let side = Vec2::new(way.y, -way.x);
    let block = [
        end + side * 5.4,
        end + side * 5.4 + way * 4.0,
        end - side * 5.4 + way * 4.0,
        end - side * 5.4,
    ];
    fill_polygon(c, &block, IRON);
    line(c, block[1], block[2], 1.6, glow);
    disc(c, hand, 1.8, CHAR);
    end + way * 2.0
}
