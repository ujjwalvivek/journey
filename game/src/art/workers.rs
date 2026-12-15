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
    APRON, APRON_DARK, BOOTS, BRONZE, BRONZE_DARK, BRONZE_HI, HANDLE, IRON, IRON_HI, Look, ORIGIN,
    SKIN, SKIN_DARK, SLIT, TROUSERS, WRAP, WRAP_DARK,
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
