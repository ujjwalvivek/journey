/**--------------------------------------------------------------------------------
 *!  The tuner, drawn in code (step 4, CAST.md).
 *?  A small skeleton (head, torso, arms, legs) is posed from the player's state
 *?  every frame, rasterised into a pixel canvas with a dark outline, and drawn
 *?  as merged one-pixel-high rects. The coat's back hem and her braid are little
 *?  verlet chains that trail when running, lift when falling and swing on turns.
 *?  Colours: the steel blue coat is the one cool colour in a warm world.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, mix, rgb, scale};
use crate::combat::fsm::CombatPhase;
use crate::input::JourneyAction;
use crate::player::{Player, PlayerState};
use engine::{Context, RenderLayer, Vec2};

const COAT_HI: Rgb = rgb(178, 206, 232);
const COAT: Rgb = rgb(126, 158, 194);
const COAT_DARK: Rgb = rgb(78, 100, 136);
const HAIR: Rgb = rgb(52, 50, 62);
const HAIR_HI: Rgb = rgb(104, 104, 122);
const SKIN: Rgb = rgb(198, 164, 136);
const WRAP: Rgb = rgb(216, 208, 188);
const WRAP_DARK: Rgb = rgb(150, 142, 124);
const PANTS: Rgb = rgb(56, 52, 64);
const PANTS_DARK: Rgb = rgb(38, 35, 44);
const BOOTS: Rgb = rgb(30, 26, 30);
const BELT: Rgb = rgb(74, 50, 34);
const HOOK: Rgb = rgb(160, 166, 178);
const ROD: Rgb = rgb(196, 204, 218);
const ROD_DARK: Rgb = rgb(118, 126, 146);
pub(super) const OUTLINE: Rgb = rgb(12, 10, 16);
const MANTLE: Rgb = rgb(38, 58, 118);
const MANTLE_HI: Rgb = rgb(132, 166, 228);
const TRIM: Rgb = rgb(202, 216, 234);
const BRASS: Rgb = rgb(228, 178, 92);
const DUST: [f32; 3] = [0.55, 0.50, 0.46];
//? Her grapple line: braided hemp, gone dark with handling, and an iron hook.
const ROPE_LIGHT: Rgb = rgb(190, 152, 102);
const ROPE_MID: Rgb = rgb(142, 106, 68);
const ROPE_DARK: Rgb = rgb(62, 44, 32);
const HOOK_DARK: Rgb = rgb(74, 78, 90);
//? Sound and speed effects, in the tuner's blue.
const RING: [f32; 3] = [0.70, 0.86, 1.0];

//? The Listener (duel.rs) was the tuner before her: the same figure in the same coat, gone
//? the colour of ash, the mantle the red the Wardens wear, the hair grey.
fn ashen(c: Rgb) -> Rgb {
    const TO: [(Rgb, Rgb); 13] = [
        (COAT_HI, rgb(232, 224, 206)),
        (COAT, rgb(184, 174, 156)),
        (COAT_DARK, rgb(116, 108, 98)),
        (HAIR, rgb(150, 144, 136)),
        (HAIR_HI, rgb(206, 200, 190)),
        (MANTLE, rgb(104, 34, 30)),
        (MANTLE_HI, rgb(196, 92, 66)),
        (TRIM, rgb(228, 178, 92)),
        (ROD, rgb(240, 206, 132)),
        (ROD_DARK, rgb(160, 112, 58)),
        (PANTS, rgb(64, 54, 48)),
        (PANTS_DARK, rgb(44, 38, 34)),
        (HOOK, rgb(170, 160, 146)),
    ];
    for (from, to) in TO {
        if c == from {
            return to;
        }
    }
    if c == scale(TRIM, 0.8).map(f32::round) {
        return rgb(176, 136, 70);
    }
    if c == scale(MANTLE, 0.8).map(f32::round) {
        return rgb(78, 24, 22);
    }
    //* Any blue left over, in a fold or a shadow, is ash as well.
    if c[2] > c[0] + 8.0 {
        let grey = (c[0] + c[1] + c[2]) / 3.0;
        return scale(rgb(255, 244, 224), grey / 255.0).map(f32::round);
    }
    c
}
const BRASS_RING: [f32; 3] = [1.0, 0.78, 0.42];

const CANVAS: u32 = 64;
//? Feet sit at this canvas pixel; x is the body's centre line.
const ORIGIN: Vec2 = Vec2::new(32.0, 52.0);
const HIP_Y: f32 = -11.0;
const SHOULDER_Y: f32 = -19.0;
const LIMB: f32 = 5.5;
const ROD_LEN: f32 = 8.5;
const CLOTH_POINTS: usize = 4;
const CLOTH_SEG: f32 = 2.6;
const BRAID_POINTS: usize = 4;
const BRAID_SEG: f32 = 1.9;

//? A hanging chain of points (coat hem, braid), in local space relative to its anchor.
struct Chain<const N: usize> {
    pts: [Vec2; N],
    prev: [Vec2; N],
    seg: f32,
    //* How far forward the chain may swing (it hangs behind the body).
    max_x: f32,
}

impl<const N: usize> Chain<N> {
    fn new(seg: f32, max_x: f32) -> Self {
        let pts = std::array::from_fn(|i| Vec2::new(-0.5, (i + 1) as f32 * seg));
        Self {
            pts,
            prev: pts,
            seg,
            max_x,
        }
    }

    //? Turning: mirror so the chain swings round to the new back.
    fn mirror(&mut self) {
        for (p, q) in self.pts.iter_mut().zip(self.prev.iter_mut()) {
            p.x = -p.x;
            q.x = -q.x * 0.6;
        }
    }

    fn step(&mut self, force: Vec2, damping: f32) {
        for _ in 0..2 {
            for i in 0..N {
                let p = self.pts[i];
                let v = (p - self.prev[i]) * damping;
                self.prev[i] = p;
                self.pts[i] = p + v + force * 0.35;
            }
            let mut anchor = Vec2::ZERO;
            for i in 0..N {
                let d = self.pts[i] - anchor;
                let len = d.length().max(0.001);
                self.pts[i] = anchor + d / len * self.seg;
                self.pts[i].x = self.pts[i].x.min(self.max_x);
                anchor = self.pts[i];
            }
        }
    }
}

//? A pose: angles in radians. Limbs: 0 hangs straight down, positive swings forward.
#[derive(Clone, Copy, Default)]
struct Pose {
    lean: f32,
    crouch: f32,
    bob: f32,
    front_arm: (f32, f32),
    back_arm: (f32, f32),
    front_leg: (f32, f32),
    back_leg: (f32, f32),
    //* Extra angle of the rod relative to the forearm; negative tips it up.
    rod: f32,
}

//? What the tuner needs to know about the player this frame.
pub struct Look {
    pub pos: Vec2,
    pub facing_right: bool,
    pub velocity: Vec2,
    pub grounded: bool,
    pub state: PlayerState,
    //* Progress 0..1 through the current move, and whether it is in its active frames.
    pub move_t: f32,
    pub move_active: bool,
    pub grapple_target: Option<Vec2>,
    //? Ticks since the hook was thrown.
    pub hook_age: u16,
    //? What the sling has on its hook, and ticks since it went out.
    pub sling: Option<(Vec2, u16)>,
    pub dead: bool,
    //? The chain hook on her belt shows once she has it (gear tied to moves, CAST.md).
    pub hook: bool,
    pub cape: bool,
    //? Parrying or striking with one hand on the rope.
    pub guard: bool,
    pub slash: bool,
    //? The Listener: the same figure, not her.
    pub ashen: bool,
    //? Their free hand with a fork in it, or just without (entrance.rs).
    pub listens: Option<(f32, bool)>,
    //? Going slowly along the rack: how far into a step.
    pub strolls: Option<f32>,
    //? Their rod going up for a blow (0 to 1), and how far it has come down again.
    pub tell: Option<(f32, f32)>,
    pub reels: bool,
    pub kneels: bool,
    //? Heat of their outline, 0 to 1, and a white flash.
    pub heat: f32,
    pub flash: f32,
    pub glints: bool,
}

impl Look {
    pub fn from_listener(e: &crate::enemy::Enemy) -> Self {
        use crate::enemy::EnemyState as E;
        let duel = e.duel.unwrap_or_default();
        let raised = match e.state {
            E::MeleeWindup { timer } => {
                let gone = e.windup_total.saturating_sub(timer);
                Some(((f32::from(gone) / 12.0).min(1.0), e.dip()))
            }
            _ => None,
        };
        let walks = e.entity.velocity.x.abs() > 8.0;
        let caught = duel.caught < 9;
        let (state, move_t) = match e.state {
            E::Attacking => (
                PlayerState::AttackHorizontal,
                0.30 + 0.07 * f32::from(4 - e.out.min(4)),
            ),
            E::Cooldown { .. } if duel.slip > 0 => (PlayerState::Dash, 0.5),
            _ if caught && raised.is_none() => (PlayerState::Parry, 0.2),
            _ if walks => (PlayerState::Run, 0.0),
            _ => (PlayerState::Idle, 0.0),
        };
        Self {
            pos: e.entity.position + Vec2::new(0.0, 4.0),
            facing_right: e.entity.facing_right,
            velocity: e.entity.velocity,
            grounded: true,
            state,
            move_t,
            move_active: caught,
            grapple_target: None,
            hook_age: 0,
            sling: None,
            dead: false,
            hook: false,
            cape: true,
            guard: false,
            slash: false,
            ashen: true,
            listens: e.listens(),
            strolls: e.strolls(),
            tell: raised,
            reels: e.is_staggered(),
            kneels: e.is_kneeling(),
            heat: match (raised, e.glints()) {
                (Some(_), true) => 1.0,
                (Some(_), false) => 0.25,
                _ => 0.0,
            },
            flash: match e.state {
                E::Staggered { timer } => {
                    let t = 1.0 - f32::from(timer) / f32::from(e.stagger_total.max(1));
                    (1.0 - t / 0.1).max(0.0)
                }
                _ => 0.0,
            },
            glints: e.glints(),
        }
    }

    fn ring(&self) -> [f32; 3] {
        if self.ashen { BRASS_RING } else { RING }
    }

    pub fn from_player(player: &Player, pos: Vec2) -> Self {
        let combat = &player.entity.combat;
        let move_t = combat
            .current_move
            .map(|m| {
                let total = player.move_db.get(m).total_frames().max(1) as f32;
                (combat.frame_timer as f32 / total).clamp(0.0, 1.0)
            })
            .unwrap_or(0.0);
        let move_t = match player.state {
            PlayerState::Through | PlayerState::Cut => player.through(),
            _ => player.note_held().unwrap_or(move_t),
        };
        Self {
            pos,
            facing_right: player.facing_right(),
            velocity: player.entity.velocity,
            grounded: player.is_grounded(),
            state: player.state,
            move_t,
            move_active: combat.phase == CombatPhase::Active,
            grapple_target: player.grapple_target,
            hook_age: player.hook_age,
            sling: None,
            dead: player.is_dead || player.state == PlayerState::Death,
            hook: player.abilities.hook,
            cape: player.abilities.swing,
            guard: player.state == PlayerState::Swing
                && combat.current_move == Some(crate::combat::moves::MoveId::Parry),
            slash: player.state == PlayerState::Swing
                && matches!(
                    combat.current_move,
                    Some(
                        crate::combat::moves::MoveId::AttackHorizontal
                            | crate::combat::moves::MoveId::AttackUp
                    )
                ),
            ashen: false,
            listens: None,
            strolls: None,
            tell: None,
            reels: false,
            kneels: false,
            heat: 0.0,
            flash: 0.0,
            glints: false,
        }
    }
}

pub struct Tuner {
    //? Her front hand on the canvas, where the rope starts.
    hand: Vec2,
    run_phase: f32,
    //* Coat hem, relative to the back of the hip; braid, relative to the back of the head.
    coat: Chain<CLOTH_POINTS>,
    braid: Chain<BRAID_POINTS>,
    facing_right: bool,
    last_time: f32,
    //* Recent positions for dash afterimages.
    trail: Vec<Vec2>,
    death_fade: f32,
    //* Short shoulder mantle, hanging from the back shoulder.
    mantle: Chain<4>,
    //* The long cape, once she has it.
    cape: Chain<9>,
    //* Landing squash (1 = full) and turn skid, both decaying.
    squash: f32,
    skid: f32,
    was_grounded: bool,
    last_vy: f32,
    //* Dust puffs: position, velocity, age in seconds.
    dust: Vec<(Vec2, Vec2, f32)>,
    //* Recent shoulder and rod tip positions in world space during a strike.
    smear: Vec<(Vec2, Vec2)>,
    canvas: Canvas,
}

impl Default for Tuner {
    fn default() -> Self {
        Self::new()
    }
}

impl Tuner {
    pub fn new() -> Self {
        Self {
            hand: Vec2::ZERO,
            run_phase: 0.0,
            coat: Chain::new(CLOTH_SEG, 1.0),
            braid: Chain::new(BRAID_SEG, 0.5),
            facing_right: true,
            last_time: 0.0,
            trail: Vec::new(),
            death_fade: 0.0,
            mantle: Chain::new(2.7, 0.0),
            cape: Chain::new(2.5, -0.5),
            squash: 0.0,
            skid: 0.0,
            was_grounded: true,
            last_vy: 0.0,
            dust: Vec::new(),
            smear: Vec::new(),
            canvas: Canvas::new(CANVAS, CANVAS),
        }
    }

    //? Advance the run cycle, the coat and the afterimages; then draw.
    pub fn draw(&mut self, ctx: &mut Context<JourneyAction>, look: &Look, time: f32) {
        let dt = (time - self.last_time).clamp(0.0, 0.05);
        self.last_time = time;
        //? No time passed (paused): the braid and coat hold still too.
        if dt > 0.0 {
            self.step(look, dt);
        }

        let pose = self.pose(look, time);
        self.canvas = Canvas::new(CANVAS, CANVAS);
        let (rod_tip, shoulder) = self.rasterise(&pose, look);
        outline(&mut self.canvas);
        let striking = matches!(
            look.state,
            PlayerState::AttackHorizontal | PlayerState::AttackUp | PlayerState::AttackDown
        ) || look.slash
            || look.state == PlayerState::Through;
        if striking && look.move_t > 0.12 && look.move_t < 0.6 {
            self.smear
                .push((to_world(look, shoulder), to_world(look, rod_tip)));
            if self.smear.len() > 5 {
                self.smear.remove(0);
            }
        } else {
            self.smear.clear();
        }

        let alpha = if look.dead {
            (1.0 - self.death_fade).max(0.0)
        } else {
            1.0
        };
        if look.dead && self.death_fade < 1.0 {
            //? A white flash as the strike lands, then the figure fades.
            let flash = (1.0 - self.death_fade * 3.0).max(0.0);
            self.emit(
                ctx,
                look.pos,
                look.facing_right,
                |_| [1.0, 1.0, 1.0, flash],
                true,
            );
        }
        //? The spin flickers round: she is seen from both sides in turn. Every other figure of
        //? her left behind stays a while, bright.
        let spins = look.state == PlayerState::Through;
        if spins || look.state == PlayerState::Cut {
            //* Apart from each other and from her, or they run together into a cloud.
            let mut last = look.pos;
            let mut left = Vec::new();
            for &old in self.trail.iter().rev() {
                if (old - last).length() >= 15.0 && left.len() < 4 {
                    left.push(old);
                    last = old;
                }
            }
            for (i, old) in left.into_iter().enumerate().rev() {
                let a = 0.50 - i as f32 * 0.11;
                let side = look.facing_right ^ (spins && i % 2 == 0);
                let ring = look.ring();
                let c = |_| [ring[0] * 0.55, ring[1] * 0.7, ring[2], a];
                self.emit(ctx, old, side, c, false);
            }
        }
        if alpha > 0.0 {
            //? Dash afterimages in the tuner's blue.
            if matches!(look.state, PlayerState::Dash | PlayerState::AirDash) {
                for (i, &old) in self
                    .trail
                    .iter()
                    .rev()
                    .skip(3)
                    .step_by(4)
                    .take(2)
                    .enumerate()
                {
                    let a = 0.13 - i as f32 * 0.05;
                    self.emit(
                        ctx,
                        old,
                        look.facing_right,
                        |_| [look.ring()[0], look.ring()[1], look.ring()[2], a],
                        true,
                    );
                }
            }
            self.emit(
                ctx,
                look.pos,
                look.facing_right,
                |c| {
                    if !look.ashen {
                        return linear(c, alpha);
                    }
                    let c = if c == OUTLINE {
                        mix(OUTLINE, rgb(255, 150, 60), look.heat)
                    } else {
                        ashen(c)
                    };
                    linear(mix(c, rgb(255, 250, 235), look.flash), alpha)
                },
                false,
            );
        }
        self.draw_effects(ctx, look, rod_tip, time);
    }

    fn step(&mut self, look: &Look, dt: f32) {
        //? Turning: mirror the coat and braid so they swing round to the new back.
        if look.facing_right != self.facing_right {
            self.facing_right = look.facing_right;
            self.coat.mirror();
            self.braid.mirror();
            self.mantle.mirror();
            self.cape.mirror();
        }
        let feet = Vec2::new(look.pos.x, look.pos.y + 12.0);
        //? Landing: squash by how hard she came down, and puff dust both ways.
        if look.grounded && !self.was_grounded && self.last_vy > 120.0 && !look.dead {
            self.squash = (self.last_vy / 520.0).clamp(0.35, 1.0);
            for k in 0..6 {
                let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
                let v = Vec2::new(dir * (25.0 + k as f32 * 9.0), -8.0 - k as f32 * 3.0);
                self.dust.push((feet + Vec2::new(dir * 2.0, -1.0), v, 0.0));
            }
        }
        self.was_grounded = look.grounded;
        self.last_vy = look.velocity.y;
        self.squash = (self.squash - dt * 4.5).max(0.0);
        //? Skid: still sliding the old way after turning to run the other.
        let toward = if look.facing_right { 1.0 } else { -1.0 };
        if look.grounded
            && matches!(look.state, PlayerState::Run | PlayerState::Idle)
            && look.velocity.x * toward < -40.0
        {
            self.skid = 1.0;
            if (self.last_time * 30.0) as i32 % 2 == 0 {
                self.dust.push((
                    feet + Vec2::new(toward * 3.0, -1.0),
                    Vec2::new(look.velocity.x * 0.15, -12.0),
                    0.0,
                ));
            }
        } else {
            self.skid = (self.skid - dt * 8.0).max(0.0);
        }
        for d in &mut self.dust {
            d.0 += d.1 * dt;
            d.1 *= 0.9;
            d.2 += dt;
        }
        self.dust.retain(|d| d.2 < 0.4);
        let speed = look.velocity.x.abs();
        if look.grounded && speed > 10.0 {
            self.run_phase += dt * speed / 16.0;
        } else if look.grounded {
            self.run_phase *= 0.9;
        }

        //? Air pushes cloth and hair back from the direction of travel.
        let forward = if look.facing_right { 1.0 } else { -1.0 };
        let wind = Vec2::new(-look.velocity.x * forward * 0.020, -look.velocity.y * 0.012);
        let flutter = (self.last_time * 13.0).sin() * (speed / 300.0).min(1.0) * 0.35;
        self.coat.step(Vec2::new(0.0, 1.2 + flutter) + wind, 0.86);
        self.mantle
            .step(Vec2::new(0.0, 1.0 + flutter * 0.8) + wind * 1.1, 0.84);
        self.cape
            .step(Vec2::new(0.0, 0.95 + flutter) + wind * 1.35, 0.88);
        let sway = (self.last_time * 1.7).sin() * 0.05;
        //? Hair is heavier than the air pushing it up: only half the vertical push.
        let braid_wind = Vec2::new(wind.x * 1.3, wind.y * 0.5);
        self.braid
            .step(Vec2::new(sway, 1.3 + flutter * 0.6) + braid_wind, 0.82);

        if look.dead {
            self.death_fade = (self.death_fade + dt * 1.6).min(1.0);
        } else {
            self.death_fade = 0.0;
        }
        self.trail.push(look.pos);
        if self.trail.len() > 12 {
            self.trail.remove(0);
        }
    }

    fn pose(&self, look: &Look, time: f32) -> Pose {
        use PlayerState as S;
        let t = look.move_t;
        let phase = self.run_phase * std::f32::consts::TAU;
        //? Ready: feet apart, weight back, rod held low and forward.
        let rest = Pose {
            lean: 0.06,
            crouch: 0.5,
            bob: (time * 2.2).sin() * 0.4,
            //? Arm hanging with a slight bend, hand at the hip, rod carried forward and a little down.
            front_arm: (0.15, 0.45),
            back_arm: (-0.1, 0.3),
            front_leg: (0.34, 0.14),
            back_leg: (-0.34, 0.22),
            rod: -0.6,
        };
        let mut pose = match look.state {
            S::Idle => rest,
            //? Running: low and long, the rod arm trailing with the fork pointing back.
            S::Run => Pose {
                lean: 0.34,
                crouch: 0.8,
                bob: -(phase.sin().abs()) * 1.2,
                front_arm: (-0.95 + 0.15 * phase.sin(), 0.55),
                back_arm: (0.85 * phase.sin(), 1.1),
                front_leg: (0.95 * phase.sin(), 0.3 + 1.15 * (-phase.cos()).max(0.0)),
                back_leg: (-0.95 * phase.sin(), 0.3 + 1.15 * phase.cos().max(0.0)),
                rod: -0.75,
            },
            S::Jump | S::GrappleSlingshot => Pose {
                lean: 0.12,
                front_arm: (0.9, 0.7),
                back_arm: (-1.4, 0.4),
                front_leg: (0.9, 1.4),
                back_leg: (-0.1, 1.0),
                bob: 0.0,
                ..rest
            },
            S::Fall => Pose {
                lean: -0.05,
                front_arm: (1.3, 0.3),
                back_arm: (-1.2, 0.3),
                front_leg: (0.35, 0.45),
                back_leg: (-0.3, 0.7),
                bob: 0.0,
                ..rest
            },
            S::WallGrab | S::WallSlide => Pose {
                lean: -0.12,
                front_arm: (2.7, 0.3),
                back_arm: (0.4, 0.8),
                front_leg: (0.9, 1.5),
                back_leg: (0.3, 1.1),
                bob: 0.0,
                ..rest
            },
            S::Dash | S::AirDash => Pose {
                lean: 0.75,
                front_arm: (1.1, 0.2),
                back_arm: (-1.4, 0.2),
                front_leg: (0.5, 0.9),
                back_leg: (-1.1, 0.3),
                bob: 1.0,
                rod: 0.1,
                ..rest
            },
            S::AttackHorizontal => {
                //? Wind up overhead and behind, then a wide sweep down through the front,
                //? most of it inside the active frames.
                let swing = ease(((t - 0.12) / 0.3).clamp(0.0, 1.0));
                Pose {
                    lean: 0.08 + 0.3 * swing,
                    front_arm: (-2.7 + 4.6 * swing, 0.15),
                    back_arm: (-0.4 - 0.6 * swing, 0.7),
                    front_leg: (0.55, 0.4),
                    back_leg: (-0.45, 0.3),
                    rod: 0.0,
                    bob: 0.6,
                    ..rest
                }
            }
            S::AttackUp => {
                let swing = ease(((t - 0.1) / 0.45).clamp(0.0, 1.0));
                Pose {
                    lean: -0.05,
                    front_arm: (1.2 + 1.9 * swing, 0.1),
                    back_arm: (-0.6, 0.5),
                    front_leg: (0.3, 0.3),
                    back_leg: (-0.3, 0.3),
                    rod: 0.0,
                    ..rest
                }
            }
            S::AttackDown => {
                //* Point down at once: it can meet something three ticks in.
                let swing = ease((t / 0.14).clamp(0.0, 1.0));
                Pose {
                    lean: 0.15,
                    front_arm: (0.9 - 0.85 * swing, 0.5 - 0.5 * swing),
                    back_arm: (-1.0 + 0.9 * swing, 0.3),
                    front_leg: (1.2, 1.7),
                    back_leg: (0.5, 1.7),
                    rod: -0.9 * (1.0 - swing),
                    ..rest
                }
            }
            S::Parry => Pose {
                //? Rod held upright in front, body braced.
                lean: -0.04,
                crouch: 1.0,
                front_arm: (1.25, -1.25),
                back_arm: (0.5, 1.0),
                front_leg: (0.45, 0.5),
                back_leg: (-0.4, 0.4),
                rod: 0.0,
                bob: 0.0,
            },
            //? Down on the rod with both hands, trembling as it fills; then up with it.
            //? Round on her heel, low, the rod straight out and coming round with her.
            S::Through => {
                let turn = (t * std::f32::consts::TAU).sin();
                Pose {
                    lean: 0.35 * (1.0 - t),
                    crouch: 2.8 * (1.0 - t * t),
                    front_arm: (1.5 + 0.5 * turn, 0.0),
                    back_arm: (-1.5 + 0.4 * turn, 0.1),
                    front_leg: (1.0 - 0.5 * t, 0.9),
                    back_leg: (-1.1 + 0.5 * t, 0.5),
                    rod: 0.0,
                    bob: 0.0,
                }
            }
            //? All of her behind the point of it.
            S::Cut => Pose {
                lean: 0.85,
                crouch: 1.6,
                front_arm: (1.62, 0.0),
                back_arm: (-1.5, 0.0),
                front_leg: (0.9, 0.8),
                back_leg: (-1.25, 0.1),
                rod: 0.0,
                bob: 0.0,
            },
            S::Note if t <= 1.0 => {
                let down = ease((t * 6.0).min(1.0));
                let shake = (time * 55.0).sin() * 0.05 * t;
                Pose {
                    lean: 0.10 + 0.22 * down + shake,
                    crouch: 2.6 * down,
                    front_arm: (0.95 + shake, -0.85),
                    back_arm: (0.95 + shake, -0.35),
                    front_leg: (0.95, 1.15),
                    back_leg: (-0.45, 0.85),
                    rod: 0.0,
                    bob: 0.0,
                }
            }
            S::Note => {
                let up = ease(((t - 1.0) * 3.0).min(1.0));
                Pose {
                    lean: -0.16 * up,
                    crouch: 1.2,
                    front_arm: (0.9 + 1.3 * up, -0.5 + 0.5 * up),
                    back_arm: (-0.9 * up, 0.4),
                    front_leg: (0.7, 0.45),
                    back_leg: (-0.6, 0.3),
                    rod: 0.0,
                    bob: 0.0,
                }
            }
            //? One hand high on the chain, feet on the yoke.
            S::ChainHang => Pose {
                lean: 0.06,
                crouch: 0.0,
                front_arm: (2.8, 0.1),
                back_arm: (-0.3, 0.5),
                front_leg: (0.15, 0.2),
                back_leg: (-0.2, 0.2),
                rod: 0.0,
                bob: 0.0,
            },
            //? Hanging: both hands on the rope, her body in line with it, legs trailing behind
            //? the way she moves.
            S::Swing => {
                let side = if look.facing_right { 1.0 } else { -1.0 };
                let up = look
                    .grapple_target
                    .map_or(Vec2::NEG_Y, |t| t - (look.pos - Vec2::new(0.0, 4.0)));
                let tilt = (up.x * side).atan2(-up.y).clamp(-1.2, 1.2);
                let reach = std::f32::consts::PI - tilt;
                let trail = (look.velocity.x * side * 0.0016).clamp(-0.6, 0.6);
                Pose {
                    lean: tilt * 0.75,
                    front_arm: if look.slash {
                        let cut = ease(((t - 0.12) / 0.3).clamp(0.0, 1.0));
                        (-2.6 + 4.8 * cut, 0.15)
                    } else if look.guard {
                        (1.75, 0.35)
                    } else {
                        (reach, 0.0)
                    },
                    back_arm: if look.guard || look.slash {
                        (reach, 0.0)
                    } else {
                        (reach - 0.25, 0.35)
                    },
                    front_leg: (-tilt * 0.6 - trail + 0.2, 0.5),
                    back_leg: (-tilt * 0.6 - trail - 0.15, 0.8),
                    rod: 0.0,
                    bob: 0.0,
                    ..rest
                }
            }
            S::GrapplePull => {
                //? Reach toward the anchor.
                let aim = look
                    .grapple_target
                    .map(|target| {
                        let d = target - (look.pos + Vec2::new(0.0, -4.0));
                        let fx = if look.facing_right { d.x } else { -d.x };
                        //? Angle from straight down, forward positive.
                        fx.atan2(d.y)
                    })
                    .unwrap_or(2.0);
                Pose {
                    lean: 0.35,
                    front_arm: (aim, 0.0),
                    back_arm: (-1.0, 0.4),
                    front_leg: (0.2, 0.9),
                    back_leg: (-0.6, 0.6),
                    rod: 0.6,
                    bob: 0.0,
                    ..rest
                }
            }
            S::Death => Pose {
                lean: 0.6,
                crouch: 5.0,
                front_arm: (0.4, 0.6),
                back_arm: (0.2, 0.4),
                front_leg: (1.3, 2.2),
                back_leg: (0.9, 2.0),
                rod: 1.4,
                bob: 0.0,
            },
        };
        //? Whirling what is on the hook: the arm goes round with it, her weight against it.
        if let Some((at, _)) = look.sling {
            let d = at - (look.pos + Vec2::new(0.0, -4.0));
            let fx = if look.facing_right { d.x } else { -d.x };
            let aim = fx.atan2(d.y);
            pose.front_arm = (aim, 0.0);
            pose.back_arm = (aim * 0.5 - 0.9, 0.4);
            pose.lean = -0.22 * aim.sin();
            pose.crouch += 1.2;
        }
        //? The Listener's blow going up behind the head, and starting down too soon.
        if let Some((up, dip)) = look.tell {
            let up = ease(up);
            pose.front_arm = (0.15 - 2.95 * up + 1.7 * dip, 0.45 - 0.3 * up);
            pose.back_arm = (-0.1 + 1.1 * up - 0.6 * dip, 0.5);
            pose.rod = -0.6 * (1.0 - up);
            pose.lean = 0.06 - 0.20 * up + 0.34 * dip;
            pose.crouch = 0.5 + 1.0 * up + 1.4 * dip;
            if matches!(look.state, S::Idle) {
                pose.front_leg = (0.5, 0.35);
                pose.back_leg = (-0.45, 0.3);
            }
        }
        if let Some(p) = look.strolls {
            let (s, c) = p.sin_cos();
            pose.front_leg = (0.36 * s, 0.12 + 0.45 * (-c).max(0.0));
            pose.back_leg = (-0.36 * s, 0.12 + 0.45 * c.max(0.0));
            pose.bob = -s.abs() * 0.6;
        }
        //? A fork at the ear, then up on the rack, then the hand down again.
        if let Some((k, _)) = look.listens {
            let mix = |a: (f32, f32), b: (f32, f32), t: f32| {
                (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
            };
            let (ear, rack) = ((1.25, 1.75), (1.85, 0.15));
            pose.back_arm = if k < 1.0 {
                mix(ear, rack, k)
            } else {
                mix(rack, pose.back_arm, k - 1.0)
            };
            pose.lean = 0.10;
        }
        if look.reels {
            pose = Pose {
                lean: -0.34,
                crouch: 1.6,
                bob: 0.0,
                front_arm: (-0.7 + (time * 6.0).sin() * 0.08, 0.2),
                back_arm: (0.9, 0.3),
                front_leg: (0.65, 0.3),
                back_leg: (-0.1, 0.9),
                rod: 0.5,
            };
        }
        if look.kneels {
            pose = Pose {
                lean: 0.42 + (time * 2.0).sin() * 0.02,
                crouch: 5.2,
                bob: 0.0,
                front_arm: (0.7, 0.3),
                back_arm: (0.3, 0.5),
                front_leg: (1.45, 1.45),
                back_leg: (-0.2, 1.3),
                rod: 0.4,
            };
        }
        //? Skid: lean back against the slide, front foot planted.
        if self.skid > 0.0 && matches!(look.state, S::Run | S::Idle) {
            pose = Pose {
                lean: -0.3,
                crouch: 1.8,
                bob: 0.0,
                front_arm: (-0.5, 0.5),
                back_arm: (0.9, 0.6),
                front_leg: (0.95, 0.2),
                back_leg: (-0.15, 1.0),
                rod: -0.3,
            };
        }
        //? Landing squash: knees give, body drops, then springs back.
        if self.squash > 0.0 {
            let k = self.squash;
            pose.crouch += 4.5 * k;
            pose.lean += 0.2 * k;
            pose.front_leg.1 += 1.2 * k;
            pose.back_leg.1 += 1.2 * k;
            pose.front_leg.0 += 0.3 * k;
        }
        pose
    }

    //? Draw the figure into the canvas, back to front.
    //? Returns the rod tip and the front shoulder in canvas space.
    fn rasterise(&mut self, p: &Pose, look: &Look) -> (Vec2, Vec2) {
        let c = &mut self.canvas;
        let hip = ORIGIN + Vec2::new(0.0, HIP_Y + p.crouch + p.bob * 0.5);
        let shoulder = hip + rotate(Vec2::new(0.0, SHOULDER_Y - HIP_Y), p.lean);
        let neck = shoulder + rotate(Vec2::new(0.0, -1.5), p.lean);
        let head = neck + rotate(Vec2::new(0.6, -2.6), p.lean);

        let limb = |root: Vec2, (a, b): (f32, f32)| {
            let knee = root + angle_vec(a) * LIMB;
            let end = knee + angle_vec(a + b) * LIMB;
            (knee, end)
        };
        //? Legs bend at the knee backwards, arms at the elbow forwards.
        let leg = |root: Vec2, (a, b): (f32, f32)| {
            let knee = root + angle_vec(a) * LIMB;
            let foot = knee + angle_vec(a - b) * (LIMB + 0.5);
            (knee, foot)
        };

        //? The long cape, behind all of her: from the shoulders to her heels, its trailing edge
        //? caught by the air, the near edge falling straighter.
        if look.cape {
            let root = shoulder + rotate(Vec2::new(-1.6, 0.0), p.lean);
            //* It brushes the ground and goes no further.
            let ground = |q: Vec2| Vec2::new(q.x, q.y.min(ORIGIN.y - 1.5));
            let outer: Vec<Vec2> = self.cape.pts.iter().map(|q| ground(root + *q)).collect();
            let inner: Vec<Vec2> = outer
                .iter()
                .enumerate()
                .map(|(i, q)| {
                    let straight = root + Vec2::new(2.4, (i + 1) as f32 * 2.3);
                    ground(q.lerp(straight, 0.62) + Vec2::new(1.4, 0.0))
                })
                .collect();
            let mut cloth = vec![root + Vec2::new(2.6, -0.5), root + Vec2::new(-0.4, -0.5)];
            cloth.extend(&outer);
            cloth.extend(inner.iter().rev());
            fill_polygon(c, &cloth, scale(MANTLE, 0.8));
            for w in outer.windows(2) {
                line(c, w[0], w[1], 0.9, MANTLE);
            }
            if let (Some(a), Some(b)) = (outer.last(), inner.last()) {
                line(c, *a, *b, 1.0, MANTLE_HI);
            }
        }

        //? Back limbs, in darker cloth.
        let back_shoulder = shoulder + Vec2::new(-0.7, 0.5);
        let (be, bh) = limb(back_shoulder, p.back_arm);
        line(c, back_shoulder, be, 1.6, COAT_DARK);
        line(c, be, bh, 1.4, WRAP_DARK);
        if let Some((_, true)) = look.listens {
            super::casting::fork(c, bh.round() - Vec2::new(0.0, 1.0), 6, true);
        }
        let (bk, bf) = leg(hip + Vec2::new(-0.8, 0.0), p.back_leg);
        line(c, hip + Vec2::new(-0.8, 0.0), bk, 2.0, PANTS_DARK);
        line(c, bk, bf, 1.8, PANTS_DARK);
        line(c, bf, bf + Vec2::new(1.4, 0.0), 1.6, BOOTS);

        //? The coat: body from shoulders to hip, skirt down to the hem, back edge from the cloth.
        let lean_dir = rotate(Vec2::new(1.0, 0.0), p.lean);
        let front_hem = hip + Vec2::new(2.6, 0.0) + rotate(Vec2::new(0.8, 7.5), p.lean * 0.4);
        let back_hip = hip + Vec2::new(-2.2, 0.0);
        let waist = hip + rotate(Vec2::new(0.0, -2.5), p.lean);
        let mut skirt = vec![
            shoulder + lean_dir * 1.8,
            waist + lean_dir * 1.5,
            hip + Vec2::new(2.4, 0.0),
            front_hem,
        ];
        let hem: Vec<Vec2> = self.coat.pts.iter().map(|&q| back_hip + q).collect();
        skirt.push(*hem.last().unwrap_or(&back_hip));
        for q in hem.iter().rev().skip(1) {
            skirt.push(*q + Vec2::new(-0.3, 0.0));
        }
        skirt.push(back_hip);
        skirt.push(waist - lean_dir * 1.6);
        skirt.push(shoulder - lean_dir * 1.6);
        fill_polygon(c, &skirt, COAT);
        //? Light from above and in front; the back half of the coat in shade.
        shade(c, &skirt, |x, y| {
            let rel = Vec2::new(x - hip.x, y - shoulder.y);
            if rel.x < -0.8 {
                Some(COAT_DARK)
            } else if rel.x > 1.2 && rel.y < 5.0 {
                Some(COAT_HI)
            } else {
                None
            }
        });
        //? Pale trim down the coat's front edge and along the hem.
        line(c, waist + lean_dir * 1.5, front_hem, 1.0, TRIM);
        line(
            c,
            front_hem,
            *hem.last().unwrap_or(&back_hip),
            1.0,
            scale(TRIM, 0.8),
        );
        //? Belt and hook.
        line(
            c,
            hip + Vec2::new(-2.2, -0.5),
            hip + Vec2::new(2.6, -0.5),
            1.0,
            BELT,
        );
        if look.hook {
            set(c, hip + Vec2::new(-2.0, 0.6), HOOK);
            set(c, hip + Vec2::new(-2.0, 1.6), HOOK);
        }

        //? Two small tuning forks on the belt, swinging with her movement.
        let facing = if look.facing_right { 1.0 } else { -1.0 };
        let swing = (-look.velocity.x * facing * 0.006).clamp(-1.5, 1.5);
        for (dx, len) in [(1.2, 3.0), (2.4, 2.4)] {
            let top = hip + Vec2::new(dx, 0.4);
            line(c, top, top + Vec2::new(swing, len), 0.6, TRIM);
        }

        //? Front leg.
        let (fk, ff) = leg(hip + Vec2::new(0.8, 0.0), p.front_leg);
        line(c, hip + Vec2::new(0.8, 0.0), fk, 2.0, PANTS);
        line(c, fk, ff, 1.8, PANTS);
        line(c, ff, ff + Vec2::new(1.6, 0.0), 1.6, BOOTS);

        //? Shoulder mantle: indigo over both shoulders, its back edge fluttering, a high collar.
        let mantle_root = shoulder - lean_dir * 1.2;
        let mut mantle = vec![
            shoulder + lean_dir * 2.0 + Vec2::new(0.0, -0.5),
            shoulder + lean_dir * 2.2 + Vec2::new(0.0, 3.0),
        ];
        for q in self.mantle.pts.iter().rev() {
            mantle.push(mantle_root + *q + Vec2::new(0.0, 1.0));
        }
        mantle.push(mantle_root + Vec2::new(-0.8, -0.5));
        fill_polygon(c, &mantle, MANTLE);
        for edge in mantle[1..mantle.len() - 1].windows(2) {
            line(c, edge[0], edge[1], 1.0, MANTLE_HI);
        }
        line(
            c,
            neck + Vec2::new(-1.6, 0.4),
            neck + Vec2::new(-1.9, -2.0),
            1.2,
            MANTLE_HI,
        );

        //? Braid: from the back of the head, tied off at the end.
        let braid_root = head + Vec2::new(-2.2, -0.5);
        let mut prev = braid_root;
        for (i, q) in self.braid.pts.iter().enumerate() {
            let p = braid_root + *q;
            line(
                c,
                prev,
                p,
                if i < 2 { 1.6 } else { 1.2 },
                if i % 2 == 0 { HAIR } else { HAIR_HI },
            );
            prev = p;
        }
        set(c, prev, BELT);

        //? Head: hair to the jaw, a lit crown; no face, only the skin of the face side.
        disc(c, head, 2.9, HAIR);
        line(
            c,
            head + Vec2::new(-2.4, 0.0),
            head + Vec2::new(-1.8, 3.2),
            1.2,
            HAIR,
        );
        for d in [(-1.0, -2.0), (0.0, -2.0), (1.0, -2.0), (-2.0, -1.0)] {
            set(c, head + Vec2::new(d.0, d.1), HAIR_HI);
        }
        //? The face side: skin, no features; a fringe of hair across the top of it.
        for d in [(1.0, 0.0), (2.0, 0.0), (1.0, 1.0), (2.0, 1.0), (1.0, 2.0)] {
            set(c, head + Vec2::new(d.0, d.1), SKIN);
        }
        set(c, head + Vec2::new(2.0, -1.0), HAIR);
        //? A brass ear piece: a tuner works by ear.
        set(c, head + Vec2::new(-0.4, 0.6), BRASS);

        //? Front arm with wrapped forearm, and the rod.
        let front_shoulder = shoulder + Vec2::new(0.7, 0.5);
        let (fe, fh) = limb(front_shoulder, p.front_arm);
        line(c, front_shoulder, fe, 1.6, COAT);
        line(c, fe, fh, 1.4, WRAP);
        //? Bronze bracer on the rod arm.
        let bracer = (fh - fe).normalize_or(Vec2::new(0.0, 1.0));
        line(c, fh - bracer * 3.0, fh - bracer * 0.8, 1.6, BRASS);
        let forearm = (fh - fe).normalize_or(Vec2::new(0.0, 1.0));
        let rod_dir = rotate(forearm, p.rod);
        let tip = fh + rod_dir * ROD_LEN;
        self.hand = if look.guard || look.slash { bh } else { fh };
        //? With the rope in her hands the rod rides across her back.
        if matches!(look.state, PlayerState::GrapplePull | PlayerState::Swing)
            && !look.guard
            && !look.slash
        {
            let top = shoulder + lean_dir * -2.6 + Vec2::new(0.0, -1.0);
            line(
                c,
                top,
                hip + lean_dir * -3.4 + Vec2::new(0.0, 3.0),
                1.0,
                ROD,
            );
            return (top, front_shoulder);
        }
        line(c, fh - rod_dir * 1.5, tip - rod_dir * 3.0, 1.0, ROD);
        //? Fork: two prongs at the tip.
        let side = Vec2::new(-rod_dir.y, rod_dir.x);
        let fork = tip - rod_dir * 3.0;
        line(c, fork + side * 0.9, tip + side * 0.9, 0.6, ROD);
        line(c, fork - side * 0.9, tip - side * 0.9, 0.6, ROD_DARK);
        set(c, fh, ROD_DARK);

        (tip, front_shoulder)
    }

    //? Draw the canvas into the world, one rect per run of equal pixels.
    fn emit(
        &self,
        ctx: &mut Context<JourneyAction>,
        pos: Vec2,
        facing_right: bool,
        colour: impl Fn(Rgb) -> [f32; 4],
        additive: bool,
    ) {
        //? `pos` is the hitbox centre; feet are 12 px below it.
        let feet = Vec2::new(pos.x.round(), (pos.y + 12.0).round());
        for y in 0..CANVAS as i32 {
            let mut x = 0;
            while x < CANVAS as i32 {
                let Some((col, a)) = self.canvas.get(x, y) else {
                    break;
                };
                if a == 0.0 {
                    x += 1;
                    continue;
                }
                let mut end = x + 1;
                while let Some((next, na)) = self.canvas.get(end, y) {
                    if na == 0.0 || next != col {
                        break;
                    }
                    end += 1;
                }
                let run = (end - x) as f32;
                let local_x = if facing_right {
                    x as f32 - ORIGIN.x
                } else {
                    ORIGIN.x - end as f32
                };
                let p = feet + Vec2::new(local_x, y as f32 - ORIGIN.y);
                let size = Vec2::new(run, 1.0);
                if additive {
                    ctx.draw_rect_additive_layer(RenderLayer::World, p, size, colour(col));
                } else {
                    ctx.draw_rect_layer(RenderLayer::World, p, size, colour(col));
                }
                x = end;
            }
        }
    }

    fn draw_effects(
        &self,
        ctx: &mut Context<JourneyAction>,
        look: &Look,
        rod_tip: Vec2,
        time: f32,
    ) {
        let feet = Vec2::new(look.pos.x.round(), (look.pos.y + 12.0).round());
        let to_world = |p: Vec2| {
            let lx = p.x - ORIGIN.x;
            Vec2::new(
                feet.x + if look.facing_right { lx } else { -lx },
                feet.y + p.y - ORIGIN.y,
            )
        };
        let tip = to_world(rod_tip);
        let ring = look.ring();
        //? The real blow, and only that, shows at the fork.
        if look.glints {
            let g = tip.round();
            for (o, s) in [
                (Vec2::new(-8.0, -1.0), Vec2::new(17.0, 3.0)),
                (Vec2::new(-1.0, -8.0), Vec2::new(3.0, 17.0)),
            ] {
                ctx.draw_rect_layer(RenderLayer::World, g + o, s, [0.01, 0.005, 0.01, 1.0]);
            }
            for (o, s) in [
                (Vec2::new(-7.0, 0.0), Vec2::new(15.0, 1.0)),
                (Vec2::new(0.0, -7.0), Vec2::new(1.0, 15.0)),
                (Vec2::splat(-1.0), Vec2::splat(3.0)),
            ] {
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    g + o,
                    s,
                    [1.0, 0.88, 0.6, 0.95],
                );
            }
        }

        //? Swing smear: fill the sector the rod swept over recent frames, brightest at the edge.
        let mut painted = std::collections::HashSet::new();
        for (age, pair) in self.smear.windows(2).rev().take(3).enumerate() {
            let ((_, t0), (s1, t1)) = (pair[0], pair[1]);
            let radius = (t1 - s1).length();
            let a0 = (t0 - s1).y.atan2((t0 - s1).x);
            let mut a1 = (t1 - s1).y.atan2((t1 - s1).x);
            while a1 - a0 > std::f32::consts::PI {
                a1 -= std::f32::consts::TAU;
            }
            while a0 - a1 > std::f32::consts::PI {
                a1 += std::f32::consts::TAU;
            }
            let fade = 1.0 - age as f32 / 3.0;
            let mut r = radius * 0.62;
            while r <= radius + 0.5 {
                let steps = ((a1 - a0).abs() * r * 1.6).ceil().max(1.0) as i32;
                for k in 0..=steps {
                    let a = a0 + (a1 - a0) * k as f32 / steps as f32;
                    let p = s1 + Vec2::new(a.cos(), a.sin()) * r;
                    let key = (p.x.round() as i32, p.y.round() as i32);
                    if !painted.insert(key) {
                        continue;
                    }
                    let edge = r > radius - 1.0;
                    let a = if edge {
                        0.6
                    } else {
                        0.08 + 0.22 * (r / radius)
                    } * fade;
                    ctx.draw_rect_additive_layer(
                        RenderLayer::Effects,
                        Vec2::new(key.0 as f32, key.1 as f32),
                        Vec2::ONE,
                        [ring[0], ring[1], ring[2], a],
                    );
                }
                r += 1.0;
            }
        }

        //? The rod hums: a faint blue glow at the fork, always.
        if !look.dead {
            let hum = 0.22 + 0.10 * (time * 3.1).sin();
            ctx.draw_rect_additive_layer(
                RenderLayer::Effects,
                Vec2::new(tip.x.round() - 1.0, tip.y.round() - 1.0),
                Vec2::splat(3.0),
                [ring[0], ring[1], ring[2], hum],
            );
            ctx.draw_rect_additive_layer(
                RenderLayer::Effects,
                Vec2::new(tip.x.round(), tip.y.round()),
                Vec2::ONE,
                [ring[0], ring[1], ring[2], hum + 0.3],
            );
        }

        //? Dust puffs from landings and skids.
        for (pos, _, age) in &self.dust {
            let a = 0.5 * (1.0 - age / 0.4);
            let size = if *age < 0.15 { 2.0 } else { 1.0 };
            ctx.draw_rect_layer(
                RenderLayer::World,
                Vec2::new(pos.x.round(), pos.y.round()),
                Vec2::splat(size),
                [DUST[0], DUST[1], DUST[2], a],
            );
        }

        //? Parry: the strike note, rings spreading from the rod.
        if (look.state == PlayerState::Parry || look.guard) && look.move_active {
            let t = (time * 3.0).fract();
            for (k, r0) in [(0.0f32, 3.0f32), (0.5, 7.0)] {
                let r = r0 + ((t + k).fract()) * 9.0;
                let a = 0.55 * (1.0 - (t + k).fract());
                let n = (r * 5.0) as i32;
                for i in 0..n {
                    let ang = i as f32 / n as f32 * std::f32::consts::TAU;
                    let p = tip + Vec2::new(ang.cos(), ang.sin()) * r;
                    ctx.draw_rect_additive_layer(
                        RenderLayer::Effects,
                        Vec2::new(p.x.round(), p.y.round()),
                        Vec2::ONE,
                        [ring[0], ring[1], ring[2], a],
                    );
                }
            }
        }

        if matches!(look.state, PlayerState::GrapplePull | PlayerState::Swing)
            && let Some(target) = look.grapple_target
        {
            draw_rope(ctx, to_world(self.hand), target, look);
        }
        if let Some((at, age)) = look.sling {
            let look = Look {
                hook_age: age,
                ..*look
            };
            draw_rope(ctx, to_world(self.hand), at, &look);
        }
    }
}

//? Her line from `hand` to the hook. For its first few ticks the hook is still flying and
//? the rope runs out behind it in a wave; then it is in, and the rope is straight.
fn draw_rope(ctx: &mut Context<JourneyAction>, hand: Vec2, target: Vec2, look: &Look) {
    const FLIGHT: f32 = 5.0;
    let out = (look.hook_age as f32 / FLIGHT).min(1.0);
    let hook = hand + (target - hand) * out;
    let d = hook - hand;
    let length = d.length();
    let dir = d.normalize_or(Vec2::NEG_Y);
    let side = Vec2::new(-dir.y, dir.x);
    let dot = |ctx: &mut Context<JourneyAction>, p: Vec2, col: Rgb| {
        ctx.draw_rect_layer(RenderLayer::World, p.round(), Vec2::ONE, linear(col, 1.0));
    };
    //? Two strands laid round each other: the light one crosses over every few pixels.
    let strand = |ctx: &mut Context<JourneyAction>, p: Vec2, side: Vec2, i: i32| {
        let (a, b) = match i.rem_euclid(6) {
            0 | 1 => (ROPE_LIGHT, ROPE_MID),
            2 => (ROPE_MID, ROPE_LIGHT),
            3 | 4 => (ROPE_MID, ROPE_LIGHT),
            _ => (ROPE_DARK, ROPE_MID),
        };
        dot(ctx, p - side, ROPE_DARK);
        dot(ctx, p, a);
        dot(ctx, p + side, b);
    };
    let steps = (length * 1.2) as i32;
    for i in 0..steps {
        let t = i as f32 / steps.max(1) as f32;
        let slack = (1.0 - out) * 7.0 * (t * std::f32::consts::PI).sin();
        let wave = (t * 9.0 + look.hook_age as f32).sin() * slack;
        strand(ctx, hand + d * t + side * wave, side, i);
    }
    //? The end of it hangs loose below her hands, blown back as she swings.
    let mut p = hand;
    let mut fall = (-dir + Vec2::new(-look.velocity.x * 0.002, 0.6)).normalize_or(Vec2::Y);
    for i in 0..15 {
        p += fall;
        fall = (fall + Vec2::new(-look.velocity.x * 0.0003, 0.05)).normalize_or(Vec2::Y);
        strand(ctx, p, Vec2::new(-fall.y, fall.x), i);
    }
    //? The hook: an eye, a shank, and a barb bent back over the lip it has caught.
    let at = |x: f32, y: f32| hook + side * x + dir * y;
    for (x, y, col) in [
        (0.0, -3.0, HOOK_DARK),
        (1.0, -3.0, HOOK),
        (0.0, -2.0, HOOK),
        (0.0, -1.0, HOOK),
        (1.0, -1.0, HOOK_DARK),
        (0.0, 0.0, HOOK),
        (1.0, 0.0, HOOK_DARK),
        (0.0, 1.0, HOOK),
        (0.0, 2.0, HOOK),
        (-1.0, 3.0, HOOK),
        (0.0, 3.0, HOOK_DARK),
        (-2.0, 3.0, HOOK),
        (-3.0, 2.0, HOOK),
        (-3.0, 1.0, HOOK),
        (-2.0, 2.0, HOOK_DARK),
    ] {
        dot(ctx, at(x, y), col);
    }
}

//? Canvas position to world position for this frame's look.
fn to_world(look: &Look, p: Vec2) -> Vec2 {
    let feet = Vec2::new(look.pos.x.round(), (look.pos.y + 12.0).round());
    let lx = p.x - ORIGIN.x;
    Vec2::new(
        feet.x + if look.facing_right { lx } else { -lx },
        feet.y + p.y - ORIGIN.y,
    )
}

//? One of the two standing still, as a picture: her, or the Listener.
pub(super) fn portrait(listener: bool) -> Canvas {
    let look = if listener {
        let mut e = crate::enemy::Enemy::new(Vec2::ZERO, crate::enemy::EnemyType::Warden);
        e.duel = Some(crate::duel::Duel::new());
        e.entity.facing_right = true;
        Look::from_listener(&e)
    } else {
        let mut look = Look::from_player(&Player::new(Vec2::ZERO), Vec2::ZERO);
        (look.grounded, look.facing_right, look.cape) = (true, true, true);
        look
    };
    let mut tuner = Tuner::new();
    for _ in 0..90 {
        tuner.step(&look, 1.0 / 60.0);
    }
    let pose = tuner.pose(&look, 0.4);
    tuner.rasterise(&pose, &look);
    outline(&mut tuner.canvas);
    tuner.canvas
}

pub fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

//? A direction from an angle measured from straight down, forward positive (canvas: +x forward, +y down).
pub(super) fn angle_vec(a: f32) -> Vec2 {
    Vec2::new(a.sin(), a.cos())
}

//? Rotate a vector forward by `a` (leaning forward tips the top toward +x).
pub(super) fn rotate(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

//? sRGB 0..255 to the renderer's linear colour.
pub(super) fn linear(c: Rgb, alpha: f32) -> [f32; 4] {
    let f = |v: f32| (v / 255.0).powf(2.2);
    [f(c[0]), f(c[1]), f(c[2]), alpha]
}

pub(super) fn set(c: &mut Canvas, p: Vec2, col: Rgb) {
    c.set(p.x.floor() as i32, p.y.floor() as i32, col, 1.0);
}

pub(super) fn disc(c: &mut Canvas, centre: Vec2, r: f32, col: Rgb) {
    for y in (centre.y - r).floor() as i32..=(centre.y + r).ceil() as i32 {
        for x in (centre.x - r).floor() as i32..=(centre.x + r).ceil() as i32 {
            let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - centre;
            if d.length() <= r {
                c.set(x, y, col, 1.0);
            }
        }
    }
}

//? A thick line: stamp squares of side `w` along it.
pub(super) fn line(c: &mut Canvas, a: Vec2, b: Vec2, w: f32, col: Rgb) {
    let steps = ((b - a).length() * 2.0).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let p = a + (b - a) * (i as f32 / steps as f32);
        let half = w / 2.0;
        for y in
            (p.y - half).round() as i32..(p.y + half).round().max((p.y - half).round() + 1.0) as i32
        {
            for x in (p.x - half).round() as i32
                ..(p.x + half).round().max((p.x - half).round() + 1.0) as i32
            {
                c.set(x, y, col, 1.0);
            }
        }
    }
}

//? Even-odd scanline fill of a simple polygon.
pub(super) fn fill_polygon(c: &mut Canvas, pts: &[Vec2], col: Rgb) {
    let min_y = pts.iter().map(|p| p.y).fold(f32::MAX, f32::min).floor() as i32;
    let max_y = pts.iter().map(|p| p.y).fold(f32::MIN, f32::max).ceil() as i32;
    for y in min_y..=max_y {
        let sy = y as f32 + 0.5;
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            if (a.y <= sy && b.y > sy) || (b.y <= sy && a.y > sy) {
                xs.push(a.x + (sy - a.y) / (b.y - a.y) * (b.x - a.x));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for pair in xs.chunks(2) {
            if let [x0, x1] = pair {
                for x in x0.round() as i32..x1.round() as i32 {
                    c.set(x, y, col, 1.0);
                }
            }
        }
    }
}

//? Recolour pixels inside a polygon's bounds that are already painted, by a rule.
fn shade(c: &mut Canvas, pts: &[Vec2], rule: impl Fn(f32, f32) -> Option<Rgb>) {
    let min = pts.iter().fold(Vec2::splat(f32::MAX), |m, p| m.min(*p));
    let max = pts.iter().fold(Vec2::splat(f32::MIN), |m, p| m.max(*p));
    for y in min.y.floor() as i32..=max.y.ceil() as i32 {
        for x in min.x.floor() as i32..=max.x.ceil() as i32 {
            if let Some((col, a)) = c.get(x, y)
                && a > 0.0
                && col == COAT
                && let Some(new) = rule(x as f32 + 0.5, y as f32 + 0.5)
            {
                c.set(x, y, mix(new, col, 0.15), 1.0);
            }
        }
    }
}

//? A one-pixel dark outline around everything painted.
pub(super) fn outline(c: &mut Canvas) {
    let snapshot = c.clone();
    for y in 0..c.h as i32 {
        for x in 0..c.w as i32 {
            if snapshot.get(x, y).is_some_and(|(_, a)| a > 0.0) {
                continue;
            }
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| snapshot.get(x + dx, y + dy).is_some_and(|(_, a)| a > 0.0));
            if near {
                c.set(x, y, scale(OUTLINE, 1.0), 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(state: PlayerState) -> Look {
        Look {
            pos: Vec2::new(100.0, 100.0),
            facing_right: true,
            velocity: Vec2::ZERO,
            grounded: true,
            state,
            move_t: 0.5,
            move_active: true,
            grapple_target: Some(Vec2::new(160.0, 40.0)),
            hook_age: 20,
            sling: None,
            dead: false,
            hook: true,
            cape: true,
            guard: false,
            slash: false,
            ashen: false,
            listens: None,
            strolls: None,
            tell: None,
            reels: false,
            kneels: false,
            heat: 0.0,
            flash: 0.0,
            glints: false,
        }
    }

    #[test]
    fn every_state_draws_a_figure_of_the_right_height() {
        use PlayerState as S;
        for state in [
            S::Idle,
            S::Run,
            S::Jump,
            S::Fall,
            S::Dash,
            S::AirDash,
            S::Parry,
            S::AttackHorizontal,
            S::AttackUp,
            S::AttackDown,
            S::WallGrab,
            S::WallSlide,
            S::GrapplePull,
            S::GrappleSlingshot,
            S::ChainHang,
            S::Swing,
            S::Death,
        ] {
            let mut tuner = Tuner::new();
            let l = look(state);
            let pose = tuner.pose(&l, 0.0);
            tuner.canvas = Canvas::new(CANVAS, CANVAS);
            tuner.rasterise(&pose, &l);
            let rows: Vec<i32> = (0..CANVAS as i32)
                .filter(|&y| {
                    (0..CANVAS as i32).any(|x| tuner.canvas.get(x, y).is_some_and(|(_, a)| a > 0.0))
                })
                .collect();
            let height = rows.last().unwrap() - rows.first().unwrap() + 1;
            //? About 26 px standing; a rod raised overhead adds up to ~18.
            assert!((14..=46).contains(&height), "{state:?}: {height} px tall");
        }
    }

    #[test]
    fn standing_figure_stands_on_its_feet() {
        let mut tuner = Tuner::new();
        let l = look(PlayerState::Idle);
        let pose = tuner.pose(&l, 0.0);
        tuner.canvas = Canvas::new(CANVAS, CANVAS);
        tuner.rasterise(&pose, &l);
        //? Something is painted within a pixel of the feet line, nothing far below it.
        let painted = |y: i32| {
            (0..CANVAS as i32).any(|x| tuner.canvas.get(x, y).is_some_and(|(_, a)| a > 0.0))
        };
        assert!(painted(ORIGIN.y as i32 - 1) || painted(ORIGIN.y as i32));
        assert!(!painted(ORIGIN.y as i32 + 3));
    }
}
