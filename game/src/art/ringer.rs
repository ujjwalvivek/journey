/**--------------------------------------------------------------------------------
 *!  The Ringer, drawn in code (step 5, CAST.md).
 *?  A stocky foundry worker: head wrapped against the noise, bare sooty arms, a
 *?  cast-bronze breastplate under a leather apron, a long-handled hammer. Its tell
 *?  is the hammer rising overhead over one beat (at rest it hangs low); parried, it
 *?  is thrown back, flashes and its armour rings. Drawn the same way as the tuner: a
 *?  posed rig rasterised with an outline. The Warden is the same rig half again as
 *?  big, in dark iron with a bell-shaped bronze helm and a cloak, swinging a bell on a
 *?  chain; its bell shows a crack for each blow it has taken.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, rgb, scale};
use super::tuner::{OUTLINE, angle_vec, disc, ease, fill_polygon, line, linear, outline, rotate};
use super::workers;
use crate::combat::moves::MoveDatabase;
use crate::enemy::{Enemy, EnemyState, EnemyType};
use crate::entrance::Held;
use crate::input::JourneyAction;
use engine::{Context, RenderLayer, Vec2};

pub(super) const SKIN: Rgb = rgb(150, 104, 80);
pub(super) const SKIN_DARK: Rgb = rgb(104, 70, 54);
pub(super) const WRAP: Rgb = rgb(186, 176, 156);
pub(super) const WRAP_DARK: Rgb = rgb(132, 122, 104);
pub(super) const SLIT: Rgb = rgb(30, 22, 20);
pub(super) const APRON: Rgb = rgb(78, 54, 38);
pub(super) const APRON_DARK: Rgb = rgb(54, 36, 26);
pub(super) const BRONZE: Rgb = rgb(170, 118, 60);
pub(super) const BRONZE_HI: Rgb = rgb(226, 176, 102);
pub(super) const BRONZE_DARK: Rgb = rgb(96, 62, 32);
pub(super) const TROUSERS: Rgb = rgb(62, 50, 44);
pub(super) const BOOTS: Rgb = rgb(30, 24, 24);
pub(super) const HANDLE: Rgb = rgb(122, 88, 54);
pub(super) const IRON: Rgb = rgb(78, 76, 82);
pub(super) const IRON_HI: Rgb = rgb(150, 148, 156);
//? Bronze rings when its armour is struck by a parry.
const RING: [f32; 3] = [1.0, 0.78, 0.45];
const TUNER_BLUE: [f32; 3] = [0.62, 0.80, 1.0];

const CANVAS: u32 = 104;
pub(super) const ORIGIN: Vec2 = Vec2::new(52.0, 90.0);
//? The Warden's colours.
pub(super) const PLATE: Rgb = rgb(70, 70, 82);
pub(super) const PLATE_HI: Rgb = rgb(132, 132, 148);
pub(super) const PLATE_DARK: Rgb = rgb(38, 38, 46);
pub(super) const CLOAK: Rgb = rgb(84, 30, 28);
pub(super) const CLOAK_DARK: Rgb = rgb(50, 18, 18);
//? The tell heats its outline toward this.
const TELL: Rgb = rgb(255, 150, 60);
const HIP_Y: f32 = -13.0;
const SHOULDER_Y: f32 = -24.0;
const LEG: f32 = 6.5;
const ARM: f32 = 9.0;
const HANDLE_LEN: f32 = 13.0;

struct Pose {
    lean: f32,
    crouch: f32,
    //* Hammer angle from straight down, forward positive.
    hammer: f32,
    //* How far the hands are from the shoulder (0..1 of an arm).
    reach: f32,
    front_leg: (f32, f32),
    back_leg: (f32, f32),
}

pub struct Look {
    pub pos: Vec2,
    pub facing_right: bool,
    pub state: EnemyState,
    pub windup_t: f32,
    pub attack_t: f32,
    pub walking: bool,
    pub targeted: bool,
    pub dead_fade: f32,
    //? A Warden, and the cracks in its bell.
    pub kind: EnemyType,
    pub warden: bool,
    //? A Bearer's bell still shivering from a blow, 1 to 0.
    pub ring: f32,
    //? Rigger: its chain's bolt, its length, and how far out it has swung.
    pub hang: Option<(Vec2, f32, f32)>,
    //? How fast it swings (radians a second).
    pub speed: f32,
    pub cracks: u8,
    //? How far into its stagger it is, 0..1.
    pub stagger_t: f32,
    //? Moulder: how far into a false drop it is, and whether the real blow is on its way.
    pub dip: f32,
    pub glints: bool,
    //? Moulder: still in its mould.
    pub mould: bool,
    //? On its way in (entrance.rs): how dark it is still, and a hand on its bell.
    pub shade: f32,
    pub held: Option<Held>,
}

impl Look {
    pub fn from_enemy(enemy: &Enemy, move_db: &MoveDatabase, targeted: bool) -> Self {
        let windup_t = match enemy.state {
            EnemyState::MeleeWindup { timer } | EnemyState::Aim { timer } => {
                1.0 - timer as f32 / enemy.windup_total.max(1) as f32
            }
            _ => 0.0,
        };
        let attack_t = enemy
            .entity
            .combat
            .current_move
            .map(|m| {
                enemy.entity.combat.frame_timer as f32 / move_db.get(m).total_frames().max(1) as f32
            })
            .unwrap_or(0.0);
        Self {
            pos: enemy.entity.position,
            facing_right: enemy.entity.facing_right,
            state: enemy.state,
            windup_t: windup_t.clamp(0.0, 1.0),
            attack_t: attack_t.clamp(0.0, 1.0),
            walking: enemy.entity.velocity.x.abs() > 5.0,
            targeted,
            dead_fade: 1.0 - (enemy.death_flash_timer as f32 / 6.0).clamp(0.0, 1.0),
            kind: enemy.enemy_type,
            warden: enemy.enemy_type == EnemyType::Warden,
            hang: enemy.hang.map(|h| (h.bolt, h.len, h.angle)),
            speed: enemy.hang.map_or(0.0, |h| h.speed),
            ring: (1.0 - f32::from(enemy.rung_for) / 24.0).max(0.0),
            cracks: enemy.cracks,
            dip: enemy.dip(),
            glints: enemy.glints(),
            mould: enemy.mould,
            shade: enemy.shade(),
            held: enemy.held(),
            stagger_t: match enemy.state {
                EnemyState::Staggered { timer } => {
                    1.0 - timer as f32 / enemy.stagger_total.max(1) as f32
                }
                _ => 0.0,
            },
        }
    }
}

fn pose(look: &Look, time: f32) -> Pose {
    //? At rest the hammer hangs low and forward: only the tell ever raises it.
    let rest = Pose {
        lean: 0.05,
        crouch: 0.0,
        hammer: 0.35,
        reach: 0.55,
        front_leg: (0.2, 0.1),
        back_leg: (-0.2, 0.1),
    };
    let stride = |phase: f32, lean: f32, hammer: f32| Pose {
        lean,
        crouch: phase.sin().abs() * 0.8,
        hammer,
        reach: 0.6,
        front_leg: (0.5 * phase.sin(), 0.2 + 0.6 * (-phase.cos()).max(0.0)),
        back_leg: (-0.5 * phase.sin(), 0.2 + 0.6 * phase.cos().max(0.0)),
    };
    let pace = if look.warden { 0.75 } else { 1.0 };
    if let Some(h) = look.held {
        return Pose {
            hammer: h.arm,
            reach: 0.55 + 0.45 * (h.arm / 1.6).clamp(0.0, 1.0),
            crouch: (time * 1.8).sin() * 0.4,
            ..rest
        };
    }
    match look.state {
        //? Walking its stretch: an easy stride, the hammer swinging at its side.
        EnemyState::Patrol { .. } if look.walking => {
            let phase = time * 5.0 * pace;
            stride(phase, 0.06, 0.3 + 0.15 * phase.sin())
        }
        //? Coming for her: a longer, leaning stride, the hammer carried low in front.
        EnemyState::Approach if look.walking => {
            let phase = time * 9.0 * pace;
            stride(phase, 0.2, 0.9 + 0.08 * phase.sin())
        }
        //? In reach, waiting for its beat: a low guard, the hammer across the knees.
        EnemyState::Ready { .. } => Pose {
            lean: 0.12,
            crouch: 1.5,
            hammer: 0.7,
            reach: 0.75,
            front_leg: (0.35, 0.4),
            back_leg: (-0.35, 0.4),
        },
        EnemyState::MeleeWindup { .. } => {
            //? The tell: the hammer climbs overhead and back, the body arches, then holds.
            let t = ease((look.windup_t / 0.75).min(1.0));
            let tremble = if look.windup_t > 0.8 {
                (time * 60.0).sin() * 0.04
            } else {
                0.0
            };
            Pose {
                lean: 0.12 - 0.40 * t,
                crouch: 1.5 - 1.0 * t,
                hammer: 0.7 - 3.6 * t + tremble,
                reach: 0.75 + 0.25 * t,
                front_leg: (0.45, 0.3),
                back_leg: (-0.45, 0.25),
            }
        }
        //? The blow: over the top and down in front (angles keep turning the same way).
        EnemyState::Attacking => {
            let t = ease((look.attack_t / 0.35).min(1.0));
            Pose {
                lean: -0.28 + 0.7 * t,
                crouch: 0.5 + 1.5 * t,
                hammer: -2.9 - 2.6 * t,
                reach: 1.0,
                front_leg: (0.6, 0.5),
                back_leg: (-0.5, 0.2),
            }
        }
        //? Follow-through: bent over, the hammer head down at the floor in front.
        EnemyState::Cooldown { .. } => Pose {
            lean: 0.42,
            crouch: 2.0,
            hammer: 0.75,
            reach: 1.0,
            front_leg: (0.6, 0.6),
            back_leg: (-0.4, 0.3),
        },
        EnemyState::Staggered { .. } => Pose {
            lean: -0.38,
            crouch: 1.0,
            hammer: -1.4 + (time * 5.0).sin() * 0.1,
            reach: 0.9,
            front_leg: (0.7, 0.3),
            back_leg: (-0.1, 0.9),
        },
        //? A beaten Warden: down on one knee, head bowed, breathing hard.
        EnemyState::Kneeling => Pose {
            lean: 0.5 + (time * 2.2).sin() * 0.03,
            crouch: 8.0,
            hammer: 0.9,
            reach: 0.9,
            front_leg: (1.45, 1.45),
            back_leg: (-0.2, 1.3),
        },
        EnemyState::Dead => Pose {
            lean: 0.8,
            crouch: 6.0,
            hammer: 2.6,
            reach: 1.0,
            front_leg: (1.2, 2.0),
            back_leg: (0.8, 1.8),
        },
        _ => Pose {
            crouch: (time * 1.8).sin() * 0.4,
            ..rest
        },
    }
}

//? Draw the Ringer (or Warden) back to front. Returns the weapon's head centre in canvas space.
fn rasterise(c: &mut Canvas, p: &Pose, look: &Look) -> Vec2 {
    //? The Warden: half again as big.
    let k = if look.warden { 1.5 } else { 1.0 };
    let hip = ORIGIN + Vec2::new(0.0, HIP_Y * k + p.crouch);
    let shoulder = hip + rotate(Vec2::new(0.0, (SHOULDER_Y - HIP_Y) * k), p.lean);
    let head = shoulder + rotate(Vec2::new(1.0, -4.0 * k), p.lean);
    let lean_dir = rotate(Vec2::new(1.0, 0.0), p.lean);
    let (leg_len, arm_len) = (LEG * k, ARM * k);

    let leg = |root: Vec2, (a, b): (f32, f32)| {
        let knee = root + angle_vec(a) * leg_len;
        (knee, knee + angle_vec(a - b) * (leg_len + 0.5))
    };
    //? Weapon and hands: both hands on the handle, along the weapon's angle.
    let dir = angle_vec(p.hammer);
    let hands = shoulder + Vec2::new(0.5, 1.0) + dir * (arm_len * p.reach);
    //* In his entrance the bell hangs from his hand by its own weight.
    let hung = look.held.map(|h| h.bell);
    let dir = hung.flatten().map_or(dir, angle_vec);
    let handle_len = if look.warden { 9.0 } else { HANDLE_LEN };
    let handle_end = hands + dir * (handle_len - 3.0);
    let handle_start = hands - dir * 3.0;

    //? The Warden's cloak, behind everything: from the shoulders to the calves.
    if look.warden {
        let swing = (look.pos.x * 0.15).sin() * 1.5;
        let cloak = [
            shoulder - lean_dir * 4.5 * k,
            shoulder + lean_dir * 1.0 * k,
            hip + Vec2::new(-2.0 * k, 11.0 * k),
            hip + Vec2::new(-9.0 * k + swing, 10.0 * k),
        ];
        //* On its knees the cloak pools on the floor.
        let cloak = cloak.map(|q| Vec2::new(q.x, q.y.min(ORIGIN.y - 1.0)));
        fill_polygon(c, &cloak, CLOAK);
        line(c, cloak[0], cloak[3], 1.4, CLOAK_DARK);
    }
    let (plate, plate_hi, plate_dark) = if look.warden {
        (PLATE, PLATE_HI, PLATE_DARK)
    } else {
        (BRONZE, BRONZE_HI, BRONZE_DARK)
    };

    //? Back leg and back arm.
    let back_hip = hip + Vec2::new(-1.5, 0.0);
    let (bk, bf) = leg(back_hip, p.back_leg);
    line(c, back_hip, bk, 3.0 * k, scale(TROUSERS, 0.75));
    line(c, bk, bf, 2.6 * k, scale(TROUSERS, 0.75));
    line(c, bf, bf + Vec2::new(2.0, 0.0), 2.0, BOOTS);
    line(
        c,
        shoulder - lean_dir * 2.0,
        hands - dir * 1.5,
        2.4 * k,
        if look.warden { PLATE_DARK } else { SKIN_DARK },
    );

    //? Body: bronze breastplate, leather apron to the knees.
    let waist = hip + rotate(Vec2::new(0.0, -2.0), p.lean);
    let torso = [
        shoulder - lean_dir * 3.6 * k,
        shoulder + lean_dir * 3.4 * k,
        waist + lean_dir * 3.0 * k,
        waist - lean_dir * 3.2 * k,
    ];
    fill_polygon(c, &torso, plate);
    //? Plate shading: lit front, dark back, a bright ridge.
    line(c, torso[0], torso[3], 1.2, plate_dark);
    line(
        c,
        torso[1] - lean_dir * 1.0,
        torso[2] - lean_dir * 1.0,
        1.0,
        plate_hi,
    );
    if look.warden {
        //? Bronze trim across the iron, and a belt.
        line(
            c,
            torso[0] + Vec2::new(0.0, 4.0),
            torso[1] + Vec2::new(0.0, 4.0),
            1.0,
            BRONZE,
        );
        line(c, torso[3], torso[2], 1.6, BRONZE_DARK);
    }
    let apron = [
        waist - lean_dir * 3.0 * k,
        waist + lean_dir * 3.4 * k,
        hip + Vec2::new(4.0 * k, 8.0 * k),
        hip + Vec2::new(-3.0 * k, 8.0 * k),
    ];
    fill_polygon(c, &apron, APRON);
    line(c, apron[3], apron[2], 1.0, APRON_DARK);

    //? Front leg.
    let front_hip = hip + Vec2::new(1.5, 0.0);
    let (fk, ff) = leg(front_hip, p.front_leg);
    line(c, front_hip, fk, 3.0 * k, TROUSERS);
    line(c, fk, ff, 2.6 * k, TROUSERS);
    line(c, ff, ff + Vec2::new(2.2 * k, 0.0), 2.0 * k, BOOTS);

    if look.warden {
        //? A helm cast like a small bell: round crown, flared rim, a dark slit.
        disc(c, head, 3.4 * k, BRONZE);
        let rim = [
            head + Vec2::new(-4.6 * k, 2.6 * k),
            head + Vec2::new(4.6 * k, 2.6 * k),
            head + Vec2::new(3.4 * k, -0.5 * k),
            head + Vec2::new(-3.4 * k, -0.5 * k),
        ];
        fill_polygon(c, &rim, BRONZE);
        line(c, rim[0], rim[1], 1.2, BRONZE_DARK);
        line(
            c,
            head + Vec2::new(-1.5 * k, -2.6 * k),
            head + Vec2::new(-2.6 * k, 1.0 * k),
            1.0,
            BRONZE_HI,
        );
        line(
            c,
            head + Vec2::new(0.6 * k, 0.6 * k),
            head + Vec2::new(3.8 * k, 0.6 * k),
            1.2,
            SLIT,
        );
        disc(c, head + Vec2::new(0.0, -3.8 * k), 1.0 * k, BRONZE_DARK);
    }

    //? Head: wrapped in cloth against the noise; a shadowed slit where the eyes are.
    if !look.warden {
        disc(c, head, 3.6 * k, WRAP);
        line(
            c,
            head + Vec2::new(-3.0, -1.5),
            head + Vec2::new(-2.0, 2.5),
            1.0,
            WRAP_DARK,
        );
        line(
            c,
            head + Vec2::new(0.5, -0.2),
            head + Vec2::new(3.2, -0.2),
            1.0,
            SLIT,
        );
        line(
            c,
            head + Vec2::new(-3.6, 0.5),
            head + Vec2::new(-5.5, 2.5),
            1.0,
            WRAP_DARK,
        );
    }

    let side = Vec2::new(-dir.y, dir.x);
    let weapon_head = if look.warden {
        //? Pauldrons on both shoulders.
        disc(c, shoulder - lean_dir * 3.6 * k, 2.6 * k, PLATE_DARK);
        disc(c, shoulder + lean_dir * 3.4 * k, 2.8 * k, PLATE);
        line(
            c,
            shoulder + lean_dir * 2.0 * k - Vec2::new(0.0, 2.0 * k),
            shoulder + lean_dir * 5.0 * k - Vec2::new(0.0, 1.0 * k),
            1.0,
            PLATE_HI,
        );
        if hung == Some(None) {
            hands
        } else {
            flail(c, handle_start, handle_end, dir, look.cracks)
        }
    } else {
        //? Hammer: handle, then the head across its end.
        line(c, handle_start, handle_end, 1.4, HANDLE);
        let head_poly = [
            handle_end + side * 3.2 - dir * 1.0,
            handle_end + side * 3.2 + dir * 3.0,
            handle_end - side * 3.2 + dir * 3.0,
            handle_end - side * 3.2 - dir * 1.0,
        ];
        fill_polygon(c, &head_poly, IRON);
        line(c, head_poly[0], head_poly[1], 1.0, IRON_HI);
        handle_end + dir * 1.0
    };

    //? Front arm over the handle.
    let arm = if look.warden { PLATE } else { SKIN };
    line(c, shoulder + lean_dir * 2.0, hands, 2.6 * k, arm);
    disc(
        c,
        hands,
        1.3 * k,
        if look.warden { PLATE_DARK } else { SKIN },
    );
    weapon_head
}

//? The flail: a short haft, a chain, and a bell on its end (cracked, or gone). Returns the
//? middle of the bell.
fn flail(c: &mut Canvas, handle_start: Vec2, handle_end: Vec2, dir: Vec2, cracks: u8) -> Vec2 {
    let side = Vec2::new(-dir.y, dir.x);
    line(c, handle_start, handle_end, 2.2, HANDLE);
    let chain_end = handle_end + dir * 12.0;
    let links = 6;
    for i in 0..=links {
        let q = handle_end + (chain_end - handle_end) * (i as f32 / links as f32);
        c.set(
            q.x as i32,
            q.y as i32,
            if i % 2 == 0 { IRON_HI } else { IRON },
            1.0,
        );
    }
    if cracks < 3 {
        //? The bell hangs along the chain: crown at the chain, mouth away from it.
        //? A bell's profile: round crown, narrow waist, then the flare to a thick lip.
        const PROFILE: [(f32, f32); 8] = [
            (0.0, 1.6),
            (0.8, 2.8),
            (2.5, 3.0),
            (5.0, 3.2),
            (7.0, 4.0),
            (8.6, 5.2),
            (9.6, 5.6),
            (10.2, 5.2),
        ];
        let at = |t: f32, w: f32| chain_end + dir * t * 1.4 + side * w * 1.4;
        let mut body: Vec<Vec2> = PROFILE.iter().map(|&(t, w)| at(t, w)).collect();
        body.extend(PROFILE.iter().rev().map(|&(t, w)| at(t, -w)));
        fill_polygon(c, &body, BRONZE_DARK);
        //? The lit half, and a highlight down it.
        let mut lit: Vec<Vec2> = PROFILE.iter().map(|&(t, w)| at(t, w)).collect();
        lit.extend(PROFILE.iter().rev().map(|&(t, w)| at(t, w * 0.1)));
        fill_polygon(c, &lit, BRONZE);
        line(c, at(1.2, 2.0), at(8.4, 3.8), 0.8, BRONZE_HI);
        //? The lip band and the dark mouth.
        line(c, at(9.4, 5.2), at(9.4, -5.2), 1.0, BRONZE_DARK);
        line(c, at(10.4, 4.6), at(10.4, -4.6), 0.9, SLIT);
        let mouth = chain_end + dir * 14.3;
        //? Cracks: dark lines down from the crown.
        for n in 0..cracks {
            let off = if n == 0 { 0.8 } else { -1.6 };
            line(
                c,
                at(1.0, off),
                mouth + side * (off * 2.2) - dir * 1.5,
                0.8,
                SLIT,
            );
        }
        chain_end + dir * 7.0
    } else {
        chain_end
    }
}

//? The tower Warden's bell on its hook, before he takes it: an iron post with an arm to it.
//? `foot`: where he stands; `side`: which way the post is.
pub fn draw_stand(ctx: &mut Context<JourneyAction>, foot: Vec2, side: f32, full: bool, high: f32) {
    let mut c = Canvas::new(CANVAS, CANVAS);
    let hook = ORIGIN + Vec2::new(15.0, -42.0);
    let post = ORIGIN + Vec2::new(30.0, 0.0);
    let top = Vec2::new(post.x, hook.y - 5.0);
    line(
        &mut c,
        post - Vec2::new(6.0, 1.0),
        post + Vec2::new(6.0, -1.0),
        2.0,
        PLATE_DARK,
    );
    line(&mut c, post, top, 2.4, PLATE);
    line(
        &mut c,
        post - Vec2::new(0.8, 0.0),
        top - Vec2::new(0.8, 0.0),
        0.8,
        PLATE_HI,
    );
    line(&mut c, top, Vec2::new(hook.x, top.y), 2.0, PLATE);
    line(
        &mut c,
        top + Vec2::new(0.0, 12.0),
        top - Vec2::new(11.0, 0.0),
        1.2,
        PLATE_DARK,
    );
    line(&mut c, Vec2::new(hook.x, top.y), hook, 1.0, IRON_HI);
    line(&mut c, hook, hook + Vec2::new(-2.0, 1.0), 1.0, IRON_HI);
    if full {
        flail(&mut c, hook, hook + Vec2::new(0.0, 8.0), Vec2::Y, 0);
    }
    outline(&mut c);
    //? A bell has come down on it: as high as there is room for, bent out from under the lip.
    if high < 1.0 {
        let mut bent = Canvas::new(CANVAS, CANVAS);
        for up in 0..(52.0 * high) as i32 {
            let from = (up as f32 / high) as i32;
            let part = from as f32 / 48.0;
            let out = (1.0 - high) * (12.0 + 9.0 * (part * 5.0).sin());
            for x in 0..CANVAS as i32 {
                if let Some((col, a)) = c.get(x, ORIGIN.y as i32 - from).filter(|p| p.1 > 0.0) {
                    bent.set(x + out as i32, ORIGIN.y as i32 - up, col, a);
                }
            }
        }
        c = bent;
    }
    if side < 0.0 {
        c = c.flipped();
    }
    let left = if side < 0.0 {
        CANVAS as f32 - ORIGIN.x
    } else {
        ORIGIN.x
    };
    blit(
        ctx,
        &c,
        foot - Vec2::new(left, ORIGIN.y),
        RenderLayer::World,
    );
}

//? A worker up in the tower at the end: wraps off and round the neck, no weapon, both hands
//? on a bell rope.
pub struct Freed {
    pub warden: bool,
    //? How far the rope is pulled down, 0 to 1.
    pub pull: f32,
    //? Which of them it is, for hair and build.
    pub look: usize,
}

//? Height of their hands over the floor when the rope is up.
pub const FREED_HANDS: f32 = 31.0;

pub fn draw_freed(ctx: &mut Context<JourneyAction>, feet: Vec2, f: &Freed) {
    const HAIR: [Rgb; 4] = [
        rgb(52, 40, 34),
        rgb(128, 122, 118),
        rgb(96, 60, 38),
        rgb(34, 30, 34),
    ];
    let mut c = Canvas::new(CANVAS, CANVAS);
    let k = if f.warden { 1.35 } else { 1.0 };
    let bend = f.pull * 2.0;
    let hip = ORIGIN + Vec2::new(0.0, HIP_Y * k + bend);
    let shoulder = hip + Vec2::new(1.0 + f.pull, (SHOULDER_Y - HIP_Y) * k);
    let head = shoulder + Vec2::new(0.6, -4.2 * k);
    let hands = ORIGIN + Vec2::new(9.0 * k, -FREED_HANDS * k + f.pull * 5.0);
    let (plate, plate_hi, plate_dark) = if f.warden {
        (PLATE, PLATE_HI, PLATE_DARK)
    } else {
        (BRONZE, BRONZE_HI, BRONZE_DARK)
    };
    for (x, tone) in [(-2.0, 0.75), (2.0, 1.0)] {
        let knee = hip + Vec2::new(x * k + 0.8, 6.0 * k - bend * 0.5);
        let foot = ORIGIN + Vec2::new(x * 1.3 * k, -1.0);
        line(
            &mut c,
            hip + Vec2::new(x * 0.7, 0.0),
            knee,
            2.8 * k,
            scale(TROUSERS, tone),
        );
        line(&mut c, knee, foot, 2.4 * k, scale(TROUSERS, tone));
        line(&mut c, foot, foot + Vec2::new(2.0 * k, 0.0), 2.0, BOOTS);
    }
    line(
        &mut c,
        shoulder - Vec2::new(2.0, 0.0),
        hands + Vec2::new(0.0, 3.0),
        2.2 * k,
        SKIN_DARK,
    );
    let waist = hip - Vec2::new(0.0, 2.0);
    let side = Vec2::new(3.4 * k, 0.0);
    fill_polygon(
        &mut c,
        &[shoulder - side, shoulder + side, waist + side, waist - side],
        plate,
    );
    line(&mut c, shoulder - side, waist - side, 1.2, plate_dark);
    line(
        &mut c,
        shoulder + side * 0.7,
        waist + side * 0.6,
        1.0,
        plate_hi,
    );
    let hem = Vec2::new(0.0, 8.0 * k);
    fill_polygon(
        &mut c,
        &[
            waist - side,
            waist + side,
            hip + side * 1.15 + hem,
            hip - side + hem,
        ],
        APRON,
    );
    //? The wraps, loose round the neck; a bare head, looking up at the bell.
    disc(&mut c, head, 3.2 * k, SKIN);
    let hair = HAIR[f.look % HAIR.len()];
    disc(&mut c, head + Vec2::new(-1.2, -1.2) * k, 2.6 * k, hair);
    line(
        &mut c,
        head + Vec2::new(-2.0, -2.6) * k,
        head + Vec2::new(1.6, -2.8) * k,
        1.4 * k,
        hair,
    );
    line(
        &mut c,
        shoulder + Vec2::new(-2.4, -1.0) * k,
        shoulder + Vec2::new(3.0, -1.0) * k,
        2.0,
        WRAP,
    );
    line(
        &mut c,
        shoulder + Vec2::new(-2.4, -0.6) * k,
        shoulder + Vec2::new(-4.4, 4.0) * k,
        1.0,
        WRAP_DARK,
    );
    line(&mut c, shoulder + Vec2::new(2.0, 0.5), hands, 2.4 * k, SKIN);
    disc(&mut c, hands, 1.2 * k, SKIN);
    outline(&mut c);
    blit(ctx, &c, feet - ORIGIN, RenderLayer::Debug);
}

//? Draw a small canvas as rects, its top left at `at`: rows of equal pixels become one each.
pub(super) fn blit(ctx: &mut Context<JourneyAction>, c: &Canvas, at: Vec2, layer: RenderLayer) {
    for y in 0..c.h as i32 {
        let mut x = 0;
        while let Some((col, a)) = c.get(x, y) {
            let mut end = x + 1;
            while c.get(end, y) == Some((col, a)) {
                end += 1;
            }
            if a > 0.0 {
                ctx.draw_rect_layer(
                    layer,
                    at.round() + Vec2::new(x as f32, y as f32),
                    Vec2::new((end - x) as f32, 1.0),
                    linear(col, 1.0),
                );
            }
            x = end;
        }
    }
}

//? One worker as a picture, for looking at poses without playing (examples/poses.rs).
pub fn picture(look: &Look, time: f32) -> Canvas {
    let mut c = Canvas::new(CANVAS, CANVAS);
    match look.kind {
        EnemyType::Caster => workers::caster(&mut c, look, time),
        EnemyType::Bearer => workers::bearer(&mut c, look, time),
        EnemyType::Stoker => workers::stoker(&mut c, look, time),
        EnemyType::Moulder => workers::moulder(&mut c, look, time),
        EnemyType::Rigger => workers::rigger(&mut c, look, time),
        EnemyType::Warden if look.hang.is_some() => workers::shaft_warden(&mut c, look, time),
        _ => rasterise(&mut c, &pose(look, time), look),
    };
    outline(&mut c);
    c
}

//? The Caster's pot and a full ladle light the air round them: where, how wide, how strong.
pub fn lights(look: &Look, time: f32) -> Vec<(Vec2, f32, f32)> {
    if look.warden && look.hang.is_some() && matches!(look.state, EnemyState::Aim { .. }) {
        //* Fire in its bell, and more of it by the moment.
        let side = if look.facing_right { 1.0 } else { -1.0 };
        let bell = workers::shaft_warden(&mut Canvas::new(1, 1), look, time) - ORIGIN;
        let at = look.pos + Vec2::new(bell.x * side, 16.0 + bell.y);
        return vec![(at, 18.0 + 26.0 * look.windup_t, 0.35 + 0.5 * look.windup_t)];
    }
    if look.kind == EnemyType::Stoker && look.state != EnemyState::Dead {
        //* The door: banked while it walks, white before it opens, out once the lid is down.
        let side = if look.facing_right { 1.0 } else { -1.0 };
        let at = look.pos + Vec2::new(8.0 * side, 2.0);
        let flick = 0.85 + 0.15 * (time * 11.0 + look.pos.x).sin();
        return match look.state {
            EnemyState::MeleeWindup { .. } => {
                vec![(at, 20.0 + 26.0 * look.windup_t, 0.3 + 0.6 * look.windup_t)]
            }
            EnemyState::Aim { .. } => vec![(at, 54.0, 0.9 * flick)],
            EnemyState::Staggered { .. } => Vec::new(),
            _ => vec![(at, 18.0, 0.3 * flick)],
        };
    }
    if look.kind != EnemyType::Caster || look.state == EnemyState::Dead {
        return Vec::new();
    }
    let side = if look.facing_right { 1.0 } else { -1.0 };
    let at = |q: Vec2| look.pos + Vec2::new(q.x * side, 16.0 + q.y);
    let flick = 0.85 + 0.15 * (time * 9.0 + look.pos.x).sin();
    let mut out = vec![(at(workers::POT - Vec2::new(0.0, 3.0)), 22.0, 0.4 * flick)];
    if matches!(look.state, EnemyState::MeleeWindup { .. }) && look.windup_t > 0.4 {
        let up = (look.windup_t - 0.4) / 0.6;
        let ladle = workers::caster(&mut Canvas::new(1, 1), look, time) - ORIGIN;
        out.push((at(ladle), 12.0 + 8.0 * up, 0.3 + 0.35 * up));
    }
    out
}

//? The chain a Rigger hangs on, from its bolt to its upper hand.
fn draw_chain(ctx: &mut Context<JourneyAction>, look: &Look) {
    let Some((bolt, len, angle)) = look.hang else {
        return;
    };
    let along = Vec2::new(angle.sin(), angle.cos());
    let side = Vec2::new(along.y, -along.x);
    let hand = if look.warden {
        workers::WARDEN_HAND
    } else {
        workers::RIGGER_HAND
    };
    let length = (len - hand).max(0.0) as i32;
    for i in 0..length {
        let p = bolt + along * i as f32;
        //* Links face-on and edge-on by turns.
        let (wide, lit) = (i % 8 < 5, if i % 8 < 5 { 1.5 } else { 2.0 });
        //* A Warden's chain is twice the iron.
        let spots: &[f32] = match (wide, look.warden) {
            (true, false) => &[-1.0, 1.0],
            (false, false) => &[0.0],
            (true, true) => &[-2.0, -1.0, 1.0, 2.0],
            (false, true) => &[-1.0, 0.0, 1.0],
        };
        for s in spots {
            ctx.draw_rect_layer(
                RenderLayer::World,
                (p + side * *s).round(),
                Vec2::ONE,
                linear(scale(IRON, if *s < 0.0 { lit } else { lit * 0.7 }), 1.0),
            );
        }
    }
}

pub fn draw(ctx: &mut Context<JourneyAction>, look: &Look, time: f32) {
    let mut c = Canvas::new(CANVAS, CANVAS);
    let p = pose(look, time);
    let hammer_head = match look.kind {
        EnemyType::Caster => workers::caster(&mut c, look, time),
        EnemyType::Bearer => workers::bearer(&mut c, look, time),
        EnemyType::Stoker => workers::stoker(&mut c, look, time),
        EnemyType::Moulder => workers::moulder(&mut c, look, time),
        EnemyType::Rigger => {
            draw_chain(ctx, look);
            workers::rigger(&mut c, look, time)
        }
        EnemyType::Warden if look.hang.is_some() => {
            draw_chain(ctx, look);
            workers::shaft_warden(&mut c, look, time)
        }
        _ => rasterise(&mut c, &p, look),
    };
    outline(&mut c);

    //? Feet sit at the bottom of the hitbox.
    let feet = Vec2::new(look.pos.x.round(), (look.pos.y + 16.0).round());
    let to_world = |q: Vec2| {
        let lx = q.x - ORIGIN.x;
        Vec2::new(
            feet.x + if look.facing_right { lx } else { -lx },
            feet.y + q.y - ORIGIN.y,
        )
    };
    let alpha = if look.state == EnemyState::Dead {
        1.0 - look.dead_fade
    } else {
        //* Out of the dark: a shape first.
        (1.0 - look.shade) * 2.2
    }
    .min(1.0);
    if alpha <= 0.0 {
        return;
    }

    let heat = match look.state {
        //* A Moulder's outline only burns once it means it.
        EnemyState::MeleeWindup { .. } if look.kind == EnemyType::Moulder => {
            if look.glints {
                1.0
            } else {
                0.25
            }
        }
        EnemyState::MeleeWindup { .. } | EnemyState::Aim { .. } => 0.35 + 0.65 * look.windup_t,
        _ => 0.0,
    };
    let flash = match look.state {
        EnemyState::Staggered { .. } if look.stagger_t < 0.1 => 1.0 - look.stagger_t / 0.1,
        _ => 0.0,
    };
    //? Rows of equal pixels become one rect each.
    for y in 0..CANVAS as i32 {
        let mut x = 0;
        while x < CANVAS as i32 {
            let Some((col, a)) = c.get(x, y) else { break };
            if a == 0.0 {
                x += 1;
                continue;
            }
            let mut end = x + 1;
            while let Some((next, na)) = c.get(end, y) {
                if na == 0.0 || next != col {
                    break;
                }
                end += 1;
            }
            let local_x = if look.facing_right {
                x as f32 - ORIGIN.x
            } else {
                ORIGIN.x - end as f32
            };
            //? Her grapple target: its outline turns the tuner's blue. During the tell the
            //? outline heats up; just parried, the whole body flashes white.
            let colour = if flash > 0.0 {
                linear(super::canvas::mix(col, rgb(255, 250, 235), flash), alpha)
            } else if look.targeted && col == OUTLINE {
                [TUNER_BLUE[0], TUNER_BLUE[1], TUNER_BLUE[2], alpha]
            } else if heat > 0.0 && col == OUTLINE {
                linear(super::canvas::mix(OUTLINE, TELL, heat), alpha)
            } else if look.shade > 0.0 {
                linear(scale(col, 0.12 + 0.88 * (1.0 - look.shade)), alpha)
            } else {
                linear(col, alpha)
            };
            ctx.draw_rect_layer(
                RenderLayer::World,
                feet + Vec2::new(local_x, y as f32 - ORIGIN.y),
                Vec2::new((end - x) as f32, 1.0),
                colour,
            );
            x = end;
        }
    }

    let chest = to_world(ORIGIN + Vec2::new(0.0, (HIP_Y + SHOULDER_Y) * 0.5 + p.crouch));
    //? The tell: a flash on the weapon as it starts to rise, a growing glint at the top.
    if matches!(look.state, EnemyState::MeleeWindup { .. }) {
        let g = to_world(hammer_head).round();
        let (size, a) = if look.kind == EnemyType::Moulder {
            (if look.glints { 9.0 } else { 0.0 }, 1.0)
        } else if look.windup_t < 0.15 {
            (3.0 + 6.0 * (1.0 - look.windup_t / 0.15), 0.9)
        } else if look.windup_t > 0.6 {
            (2.0 + 5.0 * (look.windup_t - 0.6) / 0.4, 0.85)
        } else {
            (0.0, 0.0)
        };
        if size > 0.0 {
            let arm = size.round();
            //* Dark behind it, or it is lost against the great bell.
            if look.kind == EnemyType::Moulder {
                for (o, s) in [
                    (Vec2::new(-arm - 1.0, -1.0), Vec2::new(arm * 2.0 + 3.0, 3.0)),
                    (Vec2::new(-1.0, -arm - 1.0), Vec2::new(3.0, arm * 2.0 + 3.0)),
                ] {
                    ctx.draw_rect_layer(RenderLayer::World, g + o, s, [0.01, 0.005, 0.01, 1.0]);
                }
            }
            for (o, s) in [
                (Vec2::new(-arm, 0.0), Vec2::new(arm * 2.0 + 1.0, 1.0)),
                (Vec2::new(0.0, -arm), Vec2::new(1.0, arm * 2.0 + 1.0)),
            ] {
                ctx.draw_rect_additive_layer(RenderLayer::Effects, g + o, s, [1.0, 0.85, 0.55, a]);
            }
            ctx.draw_rect_additive_layer(
                RenderLayer::Effects,
                g - Vec2::ONE,
                Vec2::splat(3.0),
                [1.0, 0.95, 0.8, a],
            );
        }
    }
    //? Parried: the armour rings, bronze circles spreading from the chest.
    if matches!(look.state, EnemyState::Staggered { .. }) {
        //? A burst as it is parried, then rings for as long as it reels.
        let t = (time * 2.5).fract();
        let burst = (1.0 - look.stagger_t / 0.2).max(0.0);
        for (k, r0) in [(0.0f32, 4.0f32), (0.33, 8.0), (0.66, 12.0)] {
            let phase = (t + k).fract();
            let r = r0 + phase * 12.0 + burst * 10.0;
            let a = (0.5 * (1.0 - phase) + 0.5 * burst).min(1.0);
            let n = (r * 5.0) as i32;
            for i in 0..n {
                let ang = i as f32 / n as f32 * std::f32::consts::TAU;
                let q = chest + Vec2::new(ang.cos(), ang.sin()) * r;
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    Vec2::new(q.x.round(), q.y.round()),
                    Vec2::ONE,
                    [RING[0], RING[1], RING[2], a],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tell_raises_the_hammer_overhead() {
        let look = |state, windup_t| Look {
            pos: Vec2::ZERO,
            facing_right: true,
            state,
            windup_t,
            attack_t: 0.0,
            walking: false,
            targeted: false,
            dead_fade: 0.0,
            kind: EnemyType::Ringer,
            warden: false,
            hang: None,
            speed: 0.0,
            ring: 0.0,
            cracks: 0,
            stagger_t: 0.0,
            dip: 0.0,
            glints: false,
            mould: true,
            shade: 0.0,
            held: None,
        };
        let mut c = Canvas::new(CANVAS, CANVAS);
        let (l0, l1) = (
            look(EnemyState::MeleeWindup { timer: 30 }, 0.0),
            look(EnemyState::MeleeWindup { timer: 1 }, 1.0),
        );
        let start = rasterise(&mut c, &pose(&l0, 0.0), &l0);
        let top = rasterise(&mut c, &pose(&l1, 0.0), &l1);
        //? At the top of the tell the hammer head is above the Ringer's head, behind it.
        assert!(top.y < ORIGIN.y + SHOULDER_Y - 4.0, "hammer at {top:?}");
        assert!(top.x < ORIGIN.x, "hammer at {top:?}");
        assert!(start.y > top.y);
    }
}
