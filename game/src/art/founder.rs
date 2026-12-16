/**--------------------------------------------------------------------------------
 *!  The founder, drawn in code (step 15, CAST.md).
 *?  An old man, and the biggest in the foundry: bald, a white beard to his chest, linen
 *?  wound round his ears. A long foundry coat, a hide apron, one arm cased in cast bronze
 *?  to the shoulder. In that hand a chain, and on the end of it a bell.
 *?  Posed like the others, but his arm follows the chain: the bell goes first and he is
 *?  drawn after it.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, mix, rgb, scale};
use super::ringer::{
    APRON_DARK, BOOTS, BRONZE, BRONZE_DARK, BRONZE_HI, IRON, SKIN, SKIN_DARK, WRAP, WRAP_DARK,
};
use super::tuner::{self, OUTLINE, angle_vec, ease, linear, outline, rotate};
use crate::enemy::{Enemy, EnemyState};
use crate::founder::{Act, Founder, LEAP, Stage};
use crate::input::JourneyAction;
use engine::{Context, RenderLayer, Vec2};

//? He is posed in the same measure as everyone else and drawn this much bigger, at full
//? resolution: three times her height and more.
const K: f32 = 1.6;
const CANVAS: u32 = 216;
const ORIGIN: Vec2 = Vec2::new(66.0, 112.0);
const FEET: Vec2 = Vec2::new(108.0, 186.0);
const COAT: Rgb = rgb(66, 47, 43);
const COAT_HI: Rgb = rgb(104, 76, 62);
const COAT_DARK: Rgb = rgb(38, 26, 27);
const HIDE: Rgb = rgb(134, 96, 60);
const BEARD: Rgb = rgb(222, 214, 198);
const BEARD_DARK: Rgb = rgb(160, 150, 136);
const TELL: Rgb = rgb(255, 150, 60);
const HOT: Rgb = rgb(255, 216, 140);

const HIP: f32 = -22.0;
const BACK: f32 = 21.0;
const LEG: f32 = 11.0;
const ARM: f32 = 11.5;

fn big(q: Vec2) -> Vec2 {
    FEET + (q - ORIGIN) * K
}

fn line(c: &mut Canvas, a: Vec2, b: Vec2, w: f32, col: Rgb) {
    tuner::line(c, big(a), big(b), w * K, col);
}

//? One pixel wide, however big he is: seams, folds, rivets.
fn hair(c: &mut Canvas, a: Vec2, b: Vec2, col: Rgb) {
    tuner::line(c, big(a), big(b), 1.0, col);
}

fn disc(c: &mut Canvas, at: Vec2, r: f32, col: Rgb) {
    tuner::disc(c, big(at), r * K, col);
}

fn fill_polygon(c: &mut Canvas, pts: &[Vec2], col: Rgb) {
    let pts: Vec<Vec2> = pts.iter().map(|q| big(*q)).collect();
    tuner::fill_polygon(c, &pts, col);
}

struct Pose {
    lean: f32,
    crouch: f32,
    front: (f32, f32),
    back: (f32, f32),
    //? The free hand, from the shoulder: where it reaches, 1 a whole arm.
    off: Vec2,
    coat: f32,
}

fn pose(e: &Enemy, f: &Founder, time: f32) -> Pose {
    let breath = (time * 1.6).sin();
    let stand = Pose {
        lean: 0.06 + breath * 0.012,
        crouch: breath * 0.4,
        front: (0.24, 0.10),
        back: (-0.24, 0.08),
        off: Vec2::new(0.25, 0.9),
        coat: 0.0,
    };
    //* On the great bell his free hand is on the rope, and his feet are wide.
    let holds = f.stage == Stage::Bell;
    let hold = |p: Pose| {
        if holds {
            Pose {
                front: (p.front.0.max(0.42), p.front.1.max(0.3)),
                back: (p.back.0.min(-0.40), p.back.1.max(0.22)),
                crouch: p.crouch.max(1.6),
                ..p
            }
        } else {
            p
        }
    };
    match e.state {
        _ if matches!(f.stage, Stage::Leap { .. }) => {
            let Stage::Leap { t, .. } = f.stage else {
                return stand;
            };
            let t = f32::from(t) / f32::from(LEAP);
            Pose {
                lean: 0.5 - 0.5 * t,
                crouch: 1.0,
                front: (1.25 - 0.5 * t, 1.5 - 0.9 * t),
                back: (-0.2 - 0.5 * t, 1.3),
                off: Vec2::new(0.7, -0.6),
                coat: 1.0 - 0.4 * t,
            }
        }
        EnemyState::Kneeling => Pose {
            lean: 0.34 + breath * 0.03,
            crouch: 11.0,
            front: (1.50, 1.50),
            back: (-0.05, 1.50),
            off: Vec2::new(0.12, -0.98),
            coat: 0.0,
        },
        //* Pushing the wheel round: his weight goes into it.
        EnemyState::Idle if f.grip.is_some() => {
            let k = e.stage.and_then(|t| crate::entrance::heaves(t).1);
            let k = k.unwrap_or(0.0);
            Pose {
                lean: 0.02 + 0.34 * k,
                crouch: 1.5 * (1.0 - k) + 3.0 * k,
                front: (0.30 + 0.35 * k, 0.2 + 0.5 * k),
                back: (-0.34 - 0.20 * k, 0.1),
                ..stand
            }
        }
        EnemyState::Idle if !f.awake => Pose {
            lean: 0.16,
            off: Vec2::new(0.92, -0.36),
            ..stand
        },
        EnemyState::Approach if e.entity.velocity.x.abs() > 8.0 => {
            let phase = time * 6.4;
            Pose {
                lean: 0.16,
                crouch: phase.sin().abs() * 1.2,
                front: (0.46 * phase.sin(), 0.15 + 0.55 * (-phase.cos()).max(0.0)),
                back: (-0.46 * phase.sin(), 0.15 + 0.55 * phase.cos().max(0.0)),
                off: Vec2::new(-0.3 * phase.sin(), 0.9),
                coat: 0.35,
            }
        }
        EnemyState::MeleeWindup { timer } => {
            let gone = f32::from(e.windup_total.saturating_sub(timer));
            let t = ease((gone / 16.0).min(1.0));
            let going = (1.0 - f32::from(timer) / 8.0).max(0.0);
            hold(match f.act {
                Act::Slam => Pose {
                    lean: -0.26 * t + 0.62 * going,
                    crouch: -1.5 * t + 6.0 * going,
                    front: (0.34, 0.15 + 0.4 * going),
                    back: (-0.40, 0.15 + 0.4 * going),
                    off: Vec2::new(0.2, -0.95 * t + 1.2 * going),
                    coat: 0.2 + 0.6 * going,
                },
                Act::Near => Pose {
                    lean: -0.22 * t + 0.56 * going,
                    crouch: 1.0 + 2.5 * going,
                    front: (0.50, 0.35 + 0.3 * going),
                    back: (-0.46, 0.20),
                    off: Vec2::new(0.75, 0.2),
                    coat: 0.2 + 0.6 * going,
                },
                Act::Far => Pose {
                    lean: -0.10 + 0.04 * (f.weapon.x * 0.2).sin() + 0.42 * going,
                    crouch: 1.5,
                    front: (0.46, 0.35),
                    back: (-0.46, 0.25),
                    off: Vec2::new(0.8, 0.05),
                    coat: 0.35 + 0.4 * going,
                },
            })
        }
        EnemyState::Attacking => hold(Pose {
            lean: 0.46,
            crouch: if f.act == Act::Slam { 6.0 } else { 3.0 },
            front: (0.62, 0.7),
            back: (-0.52, 0.2),
            off: Vec2::new(-0.5, 0.5),
            coat: 0.8,
        }),
        EnemyState::Cooldown { .. } => hold(Pose {
            lean: 0.26 + breath * 0.05,
            crouch: 3.0,
            front: (0.44, 0.5),
            back: (-0.38, 0.3),
            ..stand
        }),
        EnemyState::Staggered { .. } => Pose {
            lean: -0.34 + (time * 5.0).sin() * 0.05,
            crouch: 4.0,
            front: (0.85, 0.6),
            back: (-0.15, 0.95),
            off: Vec2::new(-0.85, -0.35 + (time * 9.0).sin() * 0.15),
            coat: 0.5,
        },
        _ => hold(stand),
    }
}

//? A limb of two parts from `a` to `b`, bent the way `out` points.
fn bent(a: Vec2, b: Vec2, part: f32, out: f32) -> Vec2 {
    let d = b - a;
    let half = d.length() * 0.5;
    let up = (part * part - half * half).max(0.0).sqrt();
    let n = d.normalize_or(Vec2::Y);
    a + d * 0.5 + Vec2::new(-n.y, n.x) * up * out
}

//? Returns where the chain leaves his fist, on the canvas.
fn rasterise(
    c: &mut Canvas,
    p: &Pose,
    pull: Vec2,
    rope: Option<f32>,
    grip: Option<Vec2>,
    kneels: bool,
) -> Vec2 {
    let hip = ORIGIN + Vec2::new(0.0, HIP + p.crouch);
    let neck = hip + rotate(Vec2::new(0.0, -BACK), p.lean);
    let fwd = rotate(Vec2::X, p.lean);
    let up = rotate(Vec2::new(0.0, -1.0), p.lean);
    let leg = |root: Vec2, (a, b): (f32, f32)| {
        let knee = root + angle_vec(a) * LEG;
        (knee, knee + angle_vec(a - b) * LEG)
    };
    let floor = ORIGIN.y - 1.0;
    let down = |q: Vec2| Vec2::new(q.x, q.y.min(floor));

    //? The free arm, behind him: coat sleeve, linen at the wrist, a fist. On the great bell
    //? it is the rope he has hold of.
    let far = neck - fwd * 6.0 + Vec2::new(0.0, 4.0);
    let far_hand = match rope {
        Some(x) => {
            let high = if kneels { 33.0 } else { 55.0 };
            let d = Vec2::new(ORIGIN.x + x, ORIGIN.y - high) - far;
            far + d.clamp_length_max(ARM * 1.95)
        }
        None => match grip {
            Some(at) => far + (at - far).clamp_length_max(ARM * 1.95),
            None => far + p.off.clamp_length_max(1.0) * ARM * 1.9,
        },
    };
    let elbow = bent(far, far_hand, ARM, 1.0);
    line(c, far, elbow, 6.4, COAT_HI);
    line(c, far, elbow, 4.4, COAT);
    let wrist = elbow + (far_hand - elbow) * 0.45;
    line(c, elbow, wrist, 5.6, COAT);
    line(c, wrist, far_hand, 4.0, SKIN);
    line(c, wrist, wrist + (far_hand - wrist) * 0.4, 4.6, WRAP_DARK);
    disc(c, far_hand, 2.9, SKIN);
    disc(c, far_hand + Vec2::new(0.8, 0.8), 1.5, SKIN_DARK);

    //? The back half of the coat, to the calves, blown out behind him.
    let tail = Vec2::new(-5.0 - 15.0 * p.coat, 17.0 - 7.0 * p.coat);
    let coat = [
        neck - fwd * 9.5 + Vec2::new(0.0, 1.0),
        neck + fwd * 3.0,
        down(hip + Vec2::new(2.0, if kneels { 8.0 } else { 13.0 })),
        down(hip + tail + Vec2::new(-2.0, 2.0)),
        down(hip + tail * 0.6 + Vec2::new(-6.0, 0.0)),
    ];
    fill_polygon(c, &coat, COAT_DARK);

    //* Folds in the tail of it.
    for k in [0.25, 0.5, 0.75] {
        let top = coat[0] + (hip - coat[0]) * 0.75 + fwd * (6.0 * k);
        let foot = coat[3] + (coat[2] - coat[3]) * k;
        hair(c, top, foot, scale(COAT_DARK, 1.5));
    }

    //? Legs.
    for (root, angles, dark) in [(-3.0, p.back, 0.7), (3.0, p.front, 1.0)] {
        let root = hip + Vec2::new(root, 0.0);
        let (knee, foot) = leg(root, angles);
        let (knee, foot) = (down(knee), down(foot));
        let cloth = scale(rgb(84, 68, 58), dark);
        line(c, root, knee, 8.0, cloth);
        line(c, knee, foot, 6.4, cloth);
        line(
            c,
            foot - Vec2::new(1.0, 1.0),
            foot + Vec2::new(4.5, -1.0),
            4.4,
            scale(BOOTS, 1.3 * dark),
        );
        //* An iron cap on the toe, a strap at the ankle, a seam down the shin.
        let toe = foot + Vec2::new(5.0, -0.6);
        line(
            c,
            toe,
            toe + Vec2::new(1.2, 0.0),
            2.4,
            scale(IRON, 1.2 * dark),
        );
        hair(
            c,
            foot + Vec2::new(-3.0, -3.6),
            foot + Vec2::new(3.4, -3.6),
            scale(HIDE, 0.8 * dark),
        );
        hair(c, knee, foot - Vec2::new(0.0, 4.0), scale(cloth, 0.7));
    }

    //? The trunk: broad, the coat open over an apron.
    let body = [
        neck - fwd * 10.5 + up * 0.5,
        neck + fwd * 9.5 + up * 0.5,
        hip + fwd * 8.5,
        hip - fwd * 8.5 + Vec2::new(0.0, 2.0),
    ];
    fill_polygon(c, &body, COAT);
    line(c, body[0], body[3], 1.6, COAT_HI);
    //* The back of the coat: a seam, two folds, a patch sewn on.
    for (k, dark) in [(0.22, 0.75), (0.42, 0.7)] {
        let a = body[0] + (body[1] - body[0]) * k - up * 4.0;
        let b = body[3] + (body[2] - body[3]) * (k + 0.06);
        hair(c, a, b, scale(COAT, dark));
    }
    let patch = hip - fwd * 5.5 + up * 8.0;
    fill_polygon(
        c,
        &[
            patch,
            patch + fwd * 3.6,
            patch + fwd * 3.4 - up * 4.0,
            patch - fwd * 0.2 - up * 3.8,
        ],
        mix(COAT, HIDE, 0.35),
    );
    let long = if kneels { 3.0 } else { 11.0 };
    let apron = [
        neck + fwd * 1.0 - up * 5.0,
        neck + fwd * 9.0 - up * 5.0,
        hip + fwd * 9.5,
        down(hip + Vec2::new(8.0 + 3.0 * p.coat, long)),
        down(hip + Vec2::new(-1.0, long + 1.0)),
        hip - fwd * 1.0,
    ];
    fill_polygon(c, &apron, HIDE);
    line(c, apron[0], apron[5], 1.0, APRON_DARK);
    line(c, apron[5], apron[4], 1.0, APRON_DARK);
    line(c, apron[4], apron[3], 1.4, APRON_DARK);
    //* Scorched by what it has kept off him.
    for (x, d, r, dark) in [
        (3.0, 9.0, 1.1, 0.5),
        (6.2, 13.0, 0.8, 0.42),
        (2.2, 16.0, 0.7, 0.55),
        (6.0, 19.0, 1.2, 0.5),
    ] {
        disc(c, neck + fwd * x - up * d, r, scale(HIDE, dark + 0.16));
        disc(c, neck + fwd * x - up * d, r * 0.5, scale(HIDE, dark));
    }
    hair(c, apron[1], apron[2], mix(HIDE, HOT, 0.25));
    //* The strap the arm hangs from, buckled across him.
    let (a, b) = (neck - fwd * 8.0 - up * 1.0, hip + fwd * 7.0 + up * 3.0);
    line(c, a, b, 2.4, scale(APRON_DARK, 0.8));
    hair(c, a + up * 0.9, b + up * 0.9, HIDE);
    let buckle = a + (b - a) * 0.56;
    line(c, buckle - fwd * 1.0, buckle + fwd * 1.0, 2.8, BRONZE_DARK);
    line(c, buckle - fwd * 0.5, buckle + fwd * 0.5, 1.4, BRONZE_HI);
    //* A belt, and a ring of keys on it.
    line(
        c,
        hip - fwd * 8.5 - up * -0.5,
        hip + fwd * 9.0,
        2.6,
        APRON_DARK,
    );
    line(c, hip + fwd * 3.0, hip + fwd * 6.0, 2.6, BRONZE);
    line(
        c,
        hip - fwd * 4.0 + Vec2::new(0.0, 2.0),
        hip - fwd * 4.0 + Vec2::new(0.0, 6.0),
        1.4,
        BRONZE_HI,
    );

    //? The head: bald, the linen round it, the beard.
    let head = neck + up * 7.5 + fwd * 2.5;
    line(c, neck + up * 1.0, head, 8.0, SKIN_DARK);
    disc(c, head, 6.2, SKIN);
    disc(c, head + Vec2::new(-1.5, -2.2), 3.4, mix(SKIN, HOT, 0.28));
    let beard = [
        head + fwd * 5.2 - up * 0.5,
        head + fwd * 5.8 - up * 4.5,
        head + fwd * 3.0 - up * 14.0,
        head - fwd * 0.5 - up * 11.0,
        head - fwd * 2.5 - up * 3.0,
    ];
    fill_polygon(c, &beard, BEARD);
    line(c, beard[4], beard[3], 1.2, BEARD_DARK);
    for k in 0..4 {
        let x = -1.6 + 1.9 * k as f32;
        let long = 8.0 + 2.6 * (1.5 - (k as f32 - 2.0).abs());
        hair(
            c,
            head + fwd * x - up * (3.0 + 0.5 * k as f32),
            head + fwd * (x * 0.6 + 0.8) - up * long,
            BEARD_DARK,
        );
    }
    //* Moustache, nose, the lines in his forehead.
    line(
        c,
        head + fwd * 3.0 - up * 2.4,
        head + fwd * 6.0 - up * 3.2,
        1.4,
        mix(BEARD, HOT, 0.3),
    );
    line(
        c,
        head + fwd * 5.8 + up * 0.4,
        head + fwd * 6.8 - up * 1.4,
        1.5,
        SKIN,
    );
    for d in [3.2, 4.4] {
        hair(
            c,
            head + fwd * 1.8 + up * d,
            head + fwd * 4.6 + up * (d - 0.6),
            SKIN_DARK,
        );
    }
    //* Brow and eye, and the wraps over his ears.
    line(
        c,
        head + fwd * 2.6 + up * 1.2,
        head + fwd * 5.4 + up * 1.0,
        1.4,
        scale(SKIN_DARK, 0.5),
    );
    line(
        c,
        head - fwd * 5.4 - up * 0.2,
        head + fwd * 1.0 + up * 1.2,
        3.6,
        WRAP,
    );
    line(
        c,
        head - fwd * 5.2 - up * 1.6,
        head + fwd * 0.6 - up * 0.2,
        1.0,
        WRAP_DARK,
    );
    line(
        c,
        head - fwd * 5.5 - up * 0.5,
        head - fwd * 8.5 - up * 5.0 + Vec2::new(-2.0 * p.coat, 0.0),
        1.6,
        WRAP_DARK,
    );

    //? The arm in bronze, over everything, reaching after the chain.
    let near = neck + fwd * 4.0 + Vec2::new(0.0, 4.5);
    let reach = if kneels {
        //* Both arms round it.
        let d = Vec2::new(ORIGIN.x + rope.unwrap_or(0.0) + 1.0, ORIGIN.y - 25.0) - near;
        (d / (ARM * 2.0)).clamp_length_max(0.98)
    } else {
        let d = pull - near;
        d.normalize_or(Vec2::Y) * (d.length() / (ARM * 2.4)).clamp(0.55, 0.98)
    };
    let hand = near + reach * ARM * 2.0;
    let elbow = bent(near, hand, ARM, 1.0);
    line(c, near, elbow, 8.4, BRONZE_DARK);
    line(c, near, elbow, 5.4, BRONZE);
    line(c, elbow, hand, 7.4, BRONZE_DARK);
    line(c, elbow, hand, 4.6, BRONZE);
    let along = (hand - elbow).normalize_or(Vec2::Y);
    let across = Vec2::new(-along.y, along.x);
    for d in [2.5, 8.0] {
        let q = elbow + along * d;
        line(c, q - across * 2.6, q + across * 2.6, 1.2, BRONZE_HI);
    }
    //* Rivets down the plates, and leather where they part at the elbow.
    disc(c, elbow, 2.6, APRON_DARK);
    disc(c, elbow, 1.4, BRONZE_DARK);
    for t in [0.35, 0.6, 0.85] {
        let q = elbow + (hand - elbow) * t - across * 1.4;
        hair(c, q, q, BRONZE_HI);
    }
    disc(c, near, 5.2, BRONZE_DARK);
    disc(c, near + up * 0.9 - fwd * 0.3, 4.2, BRONZE);
    disc(c, near + up * 2.2 - fwd * 1.2, 1.5, BRONZE_HI);
    for a in [0.6f32, 1.9, 3.2, 4.5, 5.6] {
        let q = near + Vec2::new(a.cos(), a.sin()) * 4.5;
        hair(c, q, q, BRONZE_HI);
    }
    disc(c, hand, 3.8, BRONZE_DARK);
    disc(c, hand + up * 0.6, 2.6, BRONZE);
    for k in [-1.4, 0.0, 1.4] {
        let q = hand + across * k + along * 0.6;
        hair(c, q, q + along * 2.2, BRONZE_DARK);
    }
    hand
}

//? The iron bar he turns the wheel with: its middle, and which way it lies.
pub fn draw_bar(ctx: &mut Context<JourneyAction>, mid: Vec2, angle: f32) {
    const HALF: f32 = 21.0;
    let n = Vec2::new(angle.cos(), angle.sin());
    for (grow, col) in [(1.0, OUTLINE), (0.0, rgb(138, 122, 108))] {
        let mut d = -HALF;
        while d <= HALF {
            let p = (mid + n * d).round() - Vec2::ONE - Vec2::splat(grow);
            let size = Vec2::splat(2.0 + grow * 2.0);
            //* Bright at the end that has been in the teeth.
            let col = if grow == 0.0 && d > HALF - 7.0 {
                rgb(206, 186, 156)
            } else {
                col
            };
            ctx.draw_rect_layer(RenderLayer::World, p, size, linear(col, 1.0));
            d += 1.0;
        }
    }
}

//? The bell on his chain, hanging off it mouth outward.
fn draw_weapon(
    ctx: &mut Context<JourneyAction>,
    hand: Vec2,
    bell: Vec2,
    heat: f32,
    flying: bool,
    cracks: u8,
) {
    let d = bell - hand;
    let long = d.length().max(1.0);
    let n = d / long;
    //* Slack hangs; thrown, it is a straight line.
    let sag = if flying {
        0.0
    } else {
        (46.0 - long).max(0.0) * 0.5
    };
    let links = (long / 5.0).ceil() as i32;
    for k in 0..=links {
        let t = k as f32 / links as f32;
        let p = hand + d * t + Vec2::new(0.0, sag * 4.0 * t * (1.0 - t));
        let (w, h, lit) = if k % 2 == 0 {
            (5.0, 3.0, 2.0)
        } else {
            (2.0, 5.0, 1.3)
        };
        let at = (p - Vec2::new(w, h) * 0.5).round();
        ctx.draw_rect_layer(
            RenderLayer::World,
            at - Vec2::ONE,
            Vec2::new(w + 2.0, h + 2.0),
            linear(rgb(14, 11, 14), 1.0),
        );
        ctx.draw_rect_layer(
            RenderLayer::World,
            at,
            Vec2::new(w, h),
            linear(scale(IRON, lit), 1.0),
        );
    }
    let (along, across) = (n, Vec2::new(-n.y, n.x));
    let half = |u: f32| -> Option<f32> {
        let u = u / K;
        let t = (u + 9.0) / 19.0;
        (0.0..1.0)
            .contains(&t)
            .then(|| K * (5.2 * (t / 0.16).min(1.0).sqrt() + 1.8 * t + 5.0 * t.powi(4)))
    };
    for y in -24..=24 {
        for x in -24..=24 {
            let q = Vec2::new(x as f32, y as f32);
            let (u, v) = (q.dot(along), q.dot(across));
            let within = |u: f32, v: f32| half(u).is_some_and(|h| v.abs() <= h);
            let col = if within(u, v) {
                let edge = !within(u - 1.2, v)
                    || !within(u + 1.2, v)
                    || !within(u, v - 1.2)
                    || !within(u, v + 1.2);
                let lit = q.x * -0.5 + q.y * -0.6;
                if edge {
                    mix(OUTLINE, TELL, heat)
                } else if cracks > 1 && (v - 1.0 - (u * 1.1).sin() * 2.0).abs() < 1.0 && u > -5.0 {
                    OUTLINE
                } else if (5.0..7.5).contains(&u) || (-6.0..-4.5).contains(&u) {
                    BRONZE_DARK
                } else if lit > 5.0 {
                    mix(BRONZE_HI, HOT, heat * 0.8)
                } else if lit > -5.0 {
                    mix(BRONZE, HOT, heat * 0.6)
                } else {
                    BRONZE_DARK
                }
            } else {
                continue;
            };
            ctx.draw_rect_layer(
                RenderLayer::World,
                (bell + q).round(),
                Vec2::ONE,
                linear(col, 1.0),
            );
        }
    }
}

//? Him, standing, as a picture.
pub(super) fn portrait() -> Canvas {
    let mut c = Canvas::new(CANVAS, CANVAS);
    let e = Enemy::new(Vec2::ZERO, crate::enemy::EnemyType::Warden);
    let f = Founder::new(Vec2::new(40.0, 10.0));
    let p = pose(&e, &f, 0.4);
    rasterise(&mut c, &p, f.weapon / K + ORIGIN, None, None, false);
    outline(&mut c);
    c
}

pub fn draw(ctx: &mut Context<JourneyAction>, e: &Enemy, f: &Founder, time: f32) {
    let mut c = Canvas::new(CANVAS, CANVAS);
    let side = if e.entity.facing_right { 1.0 } else { -1.0 };
    let beside = if e.is_kneeling() { -14.0 * side } else { 0.0 };
    let feet = (e.entity.position + Vec2::new(beside, 16.0)).round();
    let pull = (f.weapon - feet) * Vec2::new(side, 1.0) / K + ORIGIN;
    let p = pose(e, f, time);
    //* Where the rope is from him, while he has hold of it. Beaten, he is up against it.
    let rope = match (f.stage, e.state) {
        (Stage::Rope, _) => Some(9.0),
        (_, EnemyState::Staggered { .. }) => None,
        (Stage::Bell, _) if f.along.abs() < 24.0 => Some(-f.along * side / K - 2.0),
        _ => None,
    };
    let grip = f
        .grip
        .map(|g| (g - feet) * Vec2::new(side, 1.0) / K + ORIGIN);
    let hand = rasterise(&mut c, &p, pull, rope, grip, e.is_kneeling());
    outline(&mut c);

    let left = match e.state {
        EnemyState::MeleeWindup { .. } => e.hit_in(),
        _ => None,
    };
    let heat = match left {
        Some(_) if e.glints() => 1.0,
        Some(_) => 0.25,
        None => 0.0,
    };
    let flash = match e.state {
        EnemyState::Staggered { timer } => {
            let t = 1.0 - f32::from(timer) / f32::from(e.stagger_total.max(1));
            (1.0 - t / 0.1).max(0.0)
        }
        _ => 0.0,
    };
    for y in 0..CANVAS as i32 {
        let mut x = 0;
        while x < CANVAS as i32 {
            let Some((col, a)) = c.get(x, y) else { break };
            let mut end = x + 1;
            while c.get(end, y).is_some_and(|n| n == (col, a)) {
                end += 1;
            }
            if a > 0.0 {
                let from = if side > 0.0 {
                    x as f32 - FEET.x
                } else {
                    FEET.x - end as f32
                };
                let col = if col == OUTLINE {
                    mix(OUTLINE, TELL, heat)
                } else {
                    col
                };
                ctx.draw_rect_layer(
                    RenderLayer::World,
                    feet + Vec2::new(from, y as f32 - FEET.y),
                    Vec2::new((end - x) as f32, 1.0),
                    linear(mix(col, rgb(255, 250, 235), flash), 1.0),
                );
            }
            x = end;
        }
    }

    if e.is_kneeling() {
        return;
    }
    let hand = feet + (hand - ORIGIN) * Vec2::new(side, 1.0) * K;
    let flying = f.act == Act::Far
        && matches!(
            e.state,
            EnemyState::MeleeWindup { .. } | EnemyState::Attacking
        );
    draw_weapon(ctx, hand, f.weapon, heat, flying, e.cracks);

    //? The blow that is meant glints.
    if e.glints() {
        let g = f.weapon.round();
        let arm = if f.act == Act::Slam { 22.0 } else { 16.0 };
        for (w, col, layer) in [
            (3.0, [0.01, 0.005, 0.01, 1.0], RenderLayer::World),
            (1.0, [1.0, 0.9, 0.6, 1.0], RenderLayer::Effects),
        ] {
            let off = (w - 1.0) * 0.5;
            for (o, s) in [
                (Vec2::new(-arm, -off), Vec2::new(arm * 2.0 + 1.0, w)),
                (Vec2::new(-off, -arm), Vec2::new(w, arm * 2.0 + 1.0)),
            ] {
                ctx.draw_rect_layer(layer, g + o, s, col);
            }
        }
        //* Where a thrown one will come down.
        if f.act == Act::Far {
            let t = left.unwrap_or(0) as f32 / crate::duel::GLINT as f32;
            let r = 9.0 + 16.0 * t;
            let n = (r * 3.0) as i32;
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let q = f.aim + Vec2::new(a.cos(), a.sin()) * r;
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    q.round(),
                    Vec2::ONE,
                    [1.0, 0.75, 0.4, 0.8 * (1.0 - t)],
                );
            }
        }
    }
    //? Open: the bronze on him rings.
    if let EnemyState::Staggered { .. } = e.state {
        let chest = feet - Vec2::new(0.0, 54.0);
        for k in 0..3 {
            let phase = (time * 2.2 + k as f32 / 3.0).fract();
            let r = 18.0 + 36.0 * phase;
            let n = (r * 4.0) as i32;
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let q = chest + Vec2::new(a.cos(), a.sin()) * r;
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    q.round(),
                    Vec2::ONE,
                    [1.0, 0.78, 0.45, 0.55 * (1.0 - phase)],
                );
            }
        }
    }
}
