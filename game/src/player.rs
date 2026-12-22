/**--------------------------------------------------------------------------------
 *!  Player controller
 *?  State-machine-driven: each PlayerState handles its own movement,
 *?  transitions, coyote timings, jump buffering, and animations.
 *?  Combat FSM handles frame-data timing.
 *?  Uses Entity composition for shared physics/combat state.
 *?  Combat input is sampled per render frame but consumed in fixed_update()
 *?  via a tick-stamped CombatInputBuffer for deterministic FSM synchronization.
 *--------------------------------------------------------------------------------**/
use crate::audio::AudioEvent;
use crate::combat::fsm::{self, CombatPhase};
use crate::combat::input_buffer::CombatInputBuffer;
use crate::combat::moves::{MoveDatabase, MoveId};
use crate::config::{self, *};
use crate::entity::{self, Entity};
use crate::input::JourneyAction;
use engine::{AABB, Context, Vec2, math::move_towards};

//? The primary driver of movement behavior and animation.
//? Combat timing is still handled by the CombatState FSM inside entity.combat.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerState {
    Idle,
    Run,
    Jump,
    Fall,
    Dash,
    AirDash,
    Parry,
    AttackHorizontal,
    AttackUp,
    AttackDown,
    WallGrab,
    WallSlide,
    GrapplePull,
    GrappleSlingshot,
    //? Holding a great bell's chain: strike to cut it, jump to leave.
    ChainHang,
    //? Hanging from the hook on a taut chain, swinging under the anchor.
    Swing,
    //? Her rod planted, the long note gathering in it.
    Note,
    //? A blow has just missed her: she spins out of the dash behind it.
    Through,
    //? Back through whoever struck it, rod first.
    Cut,
    Death,
}

#[derive(Debug, Clone, Copy, Default)]
struct FrameInput {
    move_x: f32,
    move_y: f32,
    jump_down: bool,
    jump_held: bool,
    grapple_held: bool,
    note_held: bool,
}

//? Per-frame combat input snapshot -> sampled in update() -> consumed in fixed_update().
#[derive(Debug, Clone, Copy, Default)]
struct CombatInputSnapshot {
    attack_pressed: bool,
    block_pressed: bool,
    dash_pressed: bool,
    grapple_pressed: bool,
    note_pressed: bool,
}

//? Moves gained on the way down (LEVELS.md). A move she doesn't have yet does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Abilities {
    pub hook: bool,
    //? On the ground, and once in the air before she lands or touches a wall.
    pub dash: bool,
    pub down_strike: bool,
    //? Keep hold of the grapple and the hook holds her: she swings on it.
    pub swing: bool,
    //? Bought for what they are, not needed anywhere (PROGRESSION.md).
    pub through: bool,
    pub sling: bool,
    pub note: bool,
}

//? The uses of a move she holds, coming back one at a time.
#[derive(Debug, Clone, Copy)]
pub struct Charges {
    pub ready: u8,
    pub max: u8,
    recharge: u16,
    left: u16,
    //? Ticks since the last one came back, for the HUD's flash.
    pub since_ready: u16,
}

impl Charges {
    pub fn new(max: u8, recharge: u16) -> Self {
        Self {
            ready: max,
            max,
            recharge,
            left: 0,
            since_ready: u16::MAX,
        }
    }

    pub fn spend(&mut self) {
        if self.ready == self.max {
            self.left = self.recharge;
        }
        self.ready = self.ready.saturating_sub(1);
    }

    pub fn tick(&mut self) {
        self.since_ready = self.since_ready.saturating_add(1);
        if self.ready == self.max {
            return;
        }
        self.left = self.left.saturating_sub(1);
        if self.left == 0 {
            self.ready += 1;
            self.since_ready = 0;
            self.left = self.recharge;
        }
    }

    pub fn refill(&mut self) {
        if self.ready < self.max {
            self.since_ready = 0;
        }
        self.ready = self.max;
    }

    //? How far the next one has come back, 0 to 1.
    pub fn progress(&self) -> f32 {
        if self.ready == self.max {
            1.0
        } else {
            1.0 - self.left as f32 / self.recharge.max(1) as f32
        }
    }
}

//? A move gained from an Unlock in a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Hook,
    Dash,
    DownStrike,
    Swing,
    //? A dash through a blow gives itself back.
    Through,
    //? The hook takes flung metal out of the air and throws it back.
    Sling,
    //? The long note (ripple.rs).
    Note,
}

impl Move {
    pub const ALL: [Self; 7] = [
        Self::Hook,
        Self::Dash,
        Self::DownStrike,
        Self::Swing,
        Self::Through,
        Self::Sling,
        Self::Note,
    ];

    //? What it is a way of using: nothing without it.
    pub fn needs(self) -> Option<Self> {
        match self {
            Self::Swing | Self::Sling => Some(Self::Hook),
            Self::Through => Some(Self::Dash),
            _ => None,
        }
    }

    //? As in the maps and the save.
    pub fn name(self) -> &'static str {
        match self {
            Self::Hook => "Hook",
            Self::Dash => "Dash",
            Self::DownStrike => "DownStrike",
            Self::Swing => "Swing",
            Self::Through => "Through",
            Self::Sling => "Sling",
            Self::Note => "Note",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Hook" => Some(Self::Hook),
            "Dash" => Some(Self::Dash),
            "DownStrike" => Some(Self::DownStrike),
            "Swing" => Some(Self::Swing),
            "Through" => Some(Self::Through),
            "Sling" => Some(Self::Sling),
            "Note" => Some(Self::Note),
            _ => None,
        }
    }
}

impl Abilities {
    pub fn grant(&mut self, m: Move) {
        self.set(m, true);
    }

    pub fn set(&mut self, m: Move, on: bool) {
        match m {
            Move::Hook => self.hook = on,
            Move::Dash => self.dash = on,
            Move::DownStrike => self.down_strike = on,
            Move::Swing => self.swing = on,
            Move::Through => self.through = on,
            Move::Sling => self.sling = on,
            Move::Note => self.note = on,
        }
    }

    pub fn has(&self, m: Move) -> bool {
        match m {
            Move::Hook => self.hook,
            Move::Dash => self.dash,
            Move::DownStrike => self.down_strike,
            Move::Swing => self.swing,
            Move::Through => self.through,
            Move::Sling => self.sling,
            Move::Note => self.note,
        }
    }

    pub fn list(self) -> impl Iterator<Item = Move> {
        Move::ALL.into_iter().filter(move |m| self.has(*m))
    }

    pub const ALL: Self = Self {
        hook: true,
        dash: true,
        down_strike: true,
        swing: true,
        through: true,
        sling: true,
        note: true,
    };
    pub const NONE: Self = Self {
        hook: false,
        dash: false,
        down_strike: false,
        swing: false,
        through: false,
        sling: false,
        note: false,
    };
}

//? Whether a throw of the hook is turning into a swing.
enum Hold {
    No,
    Waiting,
    Caught,
}

//? Player controller wraps Entity with player-specific input and animation logic.
pub struct Player {
    pub entity: Entity,
    pub state: PlayerState,
    pub move_db: MoveDatabase,
    pub input_buffer: CombatInputBuffer,

    //? Stats and tunable parameters
    was_grounded: bool,
    stats: PhysicsConfig,
    frame_input: FrameInput,
    combat_snapshot: CombatInputSnapshot,
    pub by_bot: bool,
    //? The pointer is on the tuning panel: its clicks are not blows.
    pub mouse_is_taken: bool,
    pub current_tick: u64,
    jump_to_consume: bool,
    buffered_jump_usable: bool,
    ended_jump_early: bool,
    //? Thrown upward by something other than her legs: letting go of jump doesn't cut it short.
    launched: bool,
    //? Ticks the steam still has hold of her.
    steam: u16,
    //? How fast she may go sideways through the air: faster than a run after letting go of a
    //? swing, until she lands, touches a wall or turns against it.
    carry: f32,
    //? The chain's length while she swings, and how long the grapple has been held.
    pub rope: f32,
    grapple_hold: u16,
    paying_out: bool,
    caught_over: bool,
    //? How she was moving when she threw the hook: a swing starts with it.
    thrown_at: Vec2,
    //? Thrown from the ground: the hook lifts her before a swing can start.
    lifted: bool,
    coyote_usable: bool,
    //? None once spent, or if jump was never pressed.
    tick_jump_was_pressed: Option<u64>,
    tick_left_grounded: u64,
    pub dash_charge: Charges,
    pub grapple_charges: Charges,
    //? The long note: one, and only a shrine gives it back.
    pub note_charge: Charges,
    //? Ticks it has been gathering, then ticks since it was let go.
    note_t: u16,
    note_gone: u16,
    //? Ticks into the spin or the cut, how long the cut can still be had after a spin, and
    //? whether it was asked for during one.
    through_t: u16,
    cut_open: u16,
    cut_wanted: bool,
    //? Whose blow it was, and whether the cut has met them.
    pub cut_at: Option<usize>,
    pub cut_met: bool,
    //? How far it carries her.
    through_far: f32,
    //? Where the spin or the cut began.
    pub streak_from: Vec2,
    //? It was let go this tick (lib.rs sends the ripple).
    pub note_rung: bool,
    //? Flung metal within reach of the hook, and that the hook went out for it this tick.
    pub sling_target: Option<Vec2>,
    pub slung: bool,
    has_air_dashed: bool,
    //? Workers' bodies and blows pass through her while this runs: held up by a dash, then
    //? counting down while she slides clear of a body she ended in.
    pub phase_timer: u16,
    pub dash_direction: f32,
    wall_grab_timer: u16,
    wall_direction: f32,
    wall_jump_lock_timer: u16,
    wall_detach_timer: u16,
    last_wall_jump_dir: f32,
    wall_contact_lost_ticks: u16,
    grabbed_wall_bottom: f32,
    //? Ticks left in which a jump still counts as one off the wall she has just let go of.
    wall_coyote: u16,
    //? Ticks remaining after any wall-detach during which WallGrab re-entry is
    //? blocked. Prevents the player from latching onto air when their AABB still
    //? overlaps the top of a tile they just slid past the bottom of.
    wall_detach_cooldown: u16,

    //? Cached tuner values (synced each tick from PhysicsConfig)
    cached_wall_slide_speed: f32,
    cached_wall_jump_power_x: f32,
    cached_wall_jump_power_y: f32,
    cached_wall_grab_timeout: u16,
    cached_wall_jump_lock_ticks: u16,

    hitstop_timer: u16,
    hitstop_return_state: PlayerState,

    pub drop_through_timer: u16,
    pub grapple_target: Option<Vec2>,
    pub grapple_launch_dir: Vec2,
    grapple_slingshot_timer: u16,
    //? Set by lib.rs when the grapple target is a staggered enemy (not a static node).
    pub grapple_is_enemy_target: bool,
    //? The target is a great bell's chain: which bell, which chain.
    pub grapple_chain: Option<(usize, usize)>,
    //? The anchor she last slung off; skipped as a target until she lands, so chains go forward.
    pub last_anchor: Option<Vec2>,
    //? The same, for the bells at fixed anchors: which she is on or aims at, and the last.
    pub grapple_bell: Option<usize>,
    pub last_bell: Option<usize>,
    //? The same, for where the hook holds on the bell over the pit.
    pub grapple_great: Option<usize>,
    pub last_great: Option<usize>,
    pub grapple_worker: Option<usize>,
    pub last_worker: Option<usize>,
    //? The worker on the hook hangs from a chain itself: she can swing from it.
    pub worker_hangs: bool,
    //? What the rope did to her speed this tick: it does the opposite to the bell.
    pub tug: Vec2,
    //? Ticks since the hook left her hand, for drawing it fly out.
    pub hook_age: u16,
    //? Play tick of the last attack press, for the grapple execute.
    pub last_attack_press: Option<u64>,
    pub abilities: Abilities,
    //? Set by handle_grapple_movement when the player arrives at an enemy target.
    //? lib.rs reads this to decide execute (attack buffered) or bounce (no attack).
    pub grapple_arrived_at_enemy: bool,

    //? Previous physics position (for render-time interpolation at high refresh rates)
    prev_position: Vec2,

    pub is_dead: bool,

    tick_rate: u32,

    //? Audio events produced this tick, drained by lib.rs after fixed_update.
    pub pending_audio: Vec<AudioEvent>,
}

impl Player {
    pub fn new(start_pos: Vec2) -> Self {
        Self {
            entity: Entity::new(start_pos, Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT), 1.0),
            state: PlayerState::Idle,
            move_db: MoveDatabase::default(),
            input_buffer: CombatInputBuffer::default(),
            was_grounded: false,
            stats: PhysicsConfig::default(),
            frame_input: FrameInput::default(),
            combat_snapshot: CombatInputSnapshot::default(),
            by_bot: false,
            mouse_is_taken: false,
            current_tick: 0,
            jump_to_consume: false,
            buffered_jump_usable: false,
            ended_jump_early: false,
            launched: false,
            steam: 0,
            carry: 0.0,
            rope: 0.0,
            grapple_hold: 0,
            paying_out: false,
            caught_over: false,
            thrown_at: Vec2::ZERO,
            lifted: false,
            coyote_usable: false,
            tick_jump_was_pressed: None,
            tick_left_grounded: 0,
            dash_charge: Charges::new(1, DASH_COOLDOWN_TICKS),
            grapple_charges: Charges::new(GRAPPLE_CHARGES, GRAPPLE_RECHARGE_TICKS),
            note_charge: Charges::new(1, u16::MAX),
            note_t: 0,
            note_gone: 0,
            through_t: 0,
            cut_open: 0,
            cut_wanted: false,
            cut_at: None,
            cut_met: false,
            through_far: 0.0,
            streak_from: start_pos,
            note_rung: false,
            sling_target: None,
            slung: false,
            has_air_dashed: false,
            phase_timer: 0,
            dash_direction: 0.0,
            wall_grab_timer: 0,
            wall_direction: 0.0,
            wall_jump_lock_timer: 0,
            wall_coyote: 0,
            wall_detach_timer: 0,
            last_wall_jump_dir: 0.0,
            wall_contact_lost_ticks: 0,
            grabbed_wall_bottom: f32::INFINITY,
            wall_detach_cooldown: 0,
            cached_wall_slide_speed: WALL_SLIDE_SPEED,
            cached_wall_jump_power_x: WALL_JUMP_POWER_X,
            cached_wall_jump_power_y: WALL_JUMP_POWER_Y,
            cached_wall_grab_timeout: WALL_GRAB_TIMEOUT_TICKS,
            cached_wall_jump_lock_ticks: WALL_JUMP_LOCK_TICKS,
            hitstop_timer: 0,
            hitstop_return_state: PlayerState::Idle,
            drop_through_timer: 0,
            grapple_target: None,
            grapple_launch_dir: Vec2::ZERO,
            grapple_slingshot_timer: 0,
            grapple_is_enemy_target: false,
            grapple_chain: None,
            last_anchor: None,
            grapple_bell: None,
            last_bell: None,
            grapple_great: None,
            last_great: None,
            grapple_worker: None,
            last_worker: None,
            worker_hangs: false,
            tug: Vec2::ZERO,
            hook_age: 0,
            last_attack_press: None,
            abilities: Abilities::ALL,
            grapple_arrived_at_enemy: false,
            prev_position: start_pos,
            is_dead: false,
            tick_rate: 60,
            pending_audio: Vec::new(),
        }
    }

    pub fn position(&self) -> Vec2 {
        self.entity.position
    }
    //? Where she was at the start of this tick (for telling which side she came from).
    pub fn prev_position(&self) -> Vec2 {
        self.prev_position
    }

    pub fn set_position(&mut self, pos: Vec2) {
        self.entity.position = pos;
    }
    pub fn velocity(&self) -> Vec2 {
        self.entity.velocity
    }
    pub fn set_velocity(&mut self, vel: Vec2) {
        self.entity.velocity = vel;
    }
    pub fn facing_right(&self) -> bool {
        self.entity.facing_right
    }
    pub fn is_grounded(&self) -> bool {
        self.entity.is_grounded
    }
    pub fn has_air_dashed(&self) -> bool {
        self.has_air_dashed
    }
    pub fn wall_grab_timer(&self) -> u16 {
        self.wall_grab_timer
    }

    //? Nothing she was told to do counts any more, for as long as this is called.
    pub fn let_go(&mut self) {
        self.frame_input = FrameInput::default();
        self.combat_snapshot = CombatInputSnapshot::default();
        self.input_buffer.clear();
        self.jump_to_consume = false;
        self.tick_jump_was_pressed = None;
        self.last_attack_press = None;
    }

    pub fn gather_input(&mut self, ctx: &Context<JourneyAction>) {
        if self.state == PlayerState::Death {
            return;
        }
        if self.by_bot {
            return;
        }

        self.frame_input = FrameInput {
            move_x: ctx.input.get_move_x(),
            move_y: ctx.input.get_move_y(),
            //? Latched until a fixed tick consumes it, so a press on a frame with no
            //? fixed step (high refresh rates) is not lost.
            jump_down: self.frame_input.jump_down
                || ctx.input.is_action_just_pressed(JourneyAction::Jump),
            jump_held: ctx.input.is_action_pressed(JourneyAction::Jump),
            grapple_held: ctx.input.is_action_pressed(JourneyAction::Grapple),
            note_held: ctx.input.is_action_pressed(JourneyAction::Note),
        };

        //? Accumulate between fixed steps
        let clicked = |b| self.mouse_is_taken && ctx.input.is_mouse_just_pressed(b);
        self.combat_snapshot.attack_pressed |=
            ctx.input.is_action_just_pressed(JourneyAction::Attack)
                && !clicked(engine::MouseBinding::Left);
        self.combat_snapshot.block_pressed |=
            ctx.input.is_action_just_pressed(JourneyAction::Block)
                && !clicked(engine::MouseBinding::Right);
        self.combat_snapshot.dash_pressed |= ctx.input.is_action_just_pressed(JourneyAction::Dash);
        self.combat_snapshot.grapple_pressed |=
            ctx.input.is_action_just_pressed(JourneyAction::Grapple);
        self.combat_snapshot.note_pressed |= ctx.input.is_action_just_pressed(JourneyAction::Note);

        if ctx.input.is_action_just_pressed(JourneyAction::Jump) {
            self.jump_to_consume = true;
            self.tick_jump_was_pressed = Some(self.current_tick);
        }
    }

    //? Played by the bot (bot/play.rs): its buttons in place of anybody's, on their own tick.
    pub fn played(&mut self, keys: &crate::bot::play::Buttons) {
        use JourneyAction as A;
        self.by_bot = true;
        if self.state == PlayerState::Death {
            return;
        }
        let axis = |more, less| f32::from(keys.down(more)) - f32::from(keys.down(less));
        self.frame_input = FrameInput {
            move_x: axis(A::MoveRight, A::MoveLeft),
            move_y: axis(A::MoveDown, A::MoveUp),
            jump_down: self.frame_input.jump_down || keys.hit(A::Jump),
            jump_held: keys.down(A::Jump),
            grapple_held: keys.down(A::Grapple),
            note_held: keys.down(A::Note),
        };
        let c = &mut self.combat_snapshot;
        c.attack_pressed |= keys.hit(A::Attack);
        c.block_pressed |= keys.hit(A::Block);
        c.dash_pressed |= keys.hit(A::Dash);
        c.grapple_pressed |= keys.hit(A::Grapple);
        c.note_pressed |= keys.hit(A::Note);
        if keys.hit(A::Jump) {
            self.jump_to_consume = true;
            self.tick_jump_was_pressed = Some(self.current_tick);
        }
    }

    fn has_buffered_jump(&self) -> bool {
        self.buffered_jump_usable
            && self
                .tick_jump_was_pressed
                .is_some_and(|t| self.current_tick <= t + self.stats.jump_buffer_ticks as u64)
    }

    fn can_use_coyote(&self) -> bool {
        self.coyote_usable
            && !self.entity.is_grounded
            && self.current_tick <= self.tick_left_grounded + self.stats.coyote_ticks as u64
    }

    fn handle_jump(&mut self) {
        if self.entity.velocity.y >= 0.0 {
            self.launched = false;
        }
        if !self.ended_jump_early
            && !self.launched
            && !self.entity.is_grounded
            && !self.frame_input.jump_held
            && self.entity.velocity.y < 0.0
        {
            self.ended_jump_early = true;
        }

        if !self.jump_to_consume && !self.has_buffered_jump() {
            return;
        }

        if self.entity.is_grounded || self.can_use_coyote() {
            self.execute_jump();
        } else if self.jump_to_consume && self.wall_coyote > 0 {
            self.wall_jump();
        }

        self.jump_to_consume = false;
    }

    //? Off something she has struck on its chain, up and back the way she came, so a blow over
    //? a drop does not leave her in it.
    pub fn kick_off(&mut self, came_from: f32) {
        self.entity.velocity = Vec2::new(came_from * KICK_OFF.x, -KICK_OFF.y);
        //* As after a wall jump: the push carries before she can steer.
        self.wall_jump_lock_timer = config::scale_ticks(22, self.tick_rate);
        self.ended_jump_early = false;
        self.launched = true;
        self.has_air_dashed = false;
        self.state = PlayerState::Jump;
    }

    //? Straight up off a Bearer, all the way, whatever she is holding.
    pub fn launch(&mut self, speed: f32) {
        self.entity.velocity = Vec2::new(0.0, -speed);
        self.ended_jump_early = false;
        self.launched = true;
    }

    //? Off whatever her blade came down on: always the same height, jump held or not, and
    //? with her dash back, so the next thing below her can be reached.
    pub fn bounce(&mut self) {
        self.launch_keeping_pace(config::BOUNCE);
        self.entity.combat = crate::combat::CombatState::default();
        entity::despawn_hitbox(&mut self.entity);
        self.state = PlayerState::Jump;
        self.last_worker = None;
        self.last_bell = None;
        self.last_great = None;
        self.last_anchor = None;
    }

    //? Steam: higher than a jump, and her own way through the air kept.
    pub fn lift(&mut self) {
        self.launch_keeping_pace(0.0);
        self.steam = config::scale_ticks(config::STEAM_TICKS, self.tick_rate);
        if !self.is_combat_fsm_state() {
            self.state = PlayerState::Jump;
        }
    }

    pub fn on_steam(&self) -> bool {
        self.steam > 0
    }

    fn launch_keeping_pace(&mut self, speed: f32) {
        self.entity.velocity.y = -speed;
        self.entity.is_grounded = false;
        self.ended_jump_early = false;
        self.launched = true;
        self.steam = 0;
        self.coyote_usable = false;
        self.jump_to_consume = false;
        self.last_wall_jump_dir = 0.0;
        self.has_air_dashed = false;
        self.dash_charge.refill();
    }

    fn execute_jump(&mut self) {
        self.launched = false;
        log::debug!("jump at tick {}", self.current_tick);
        self.ended_jump_early = false;
        self.tick_jump_was_pressed = None;
        self.buffered_jump_usable = false;
        self.coyote_usable = false;
        self.entity.velocity.y = -self.stats.jump_power;
        self.state = PlayerState::Jump;
        self.pending_audio.push(AudioEvent::Jump);
    }

    fn handle_direction(&mut self, dt: f32) {
        //?Wall jump lock overrides directional input briefly
        if self.wall_jump_lock_timer > 0 {
            return;
        }

        if self.carry > self.stats.max_speed && !self.entity.is_grounded {
            //? Still flying from a swing: the air takes the speed back slowly, quicker if she
            //? pulls against it.
            let vx = self.entity.velocity.x;
            let against = self.frame_input.move_x * vx < 0.0;
            let drag = if against { FLING_BRAKE } else { FLING_DRAG };
            self.entity.velocity.x = move_towards(vx, 0.0, drag * dt);
            self.carry = self.entity.velocity.x.abs();
            return;
        }

        if self.frame_input.move_x == 0.0 {
            let decel = if self.entity.is_grounded {
                self.stats.ground_decel
            } else {
                self.stats.air_decel
            };
            self.entity.velocity.x = move_towards(self.entity.velocity.x, 0.0, decel * dt);
            return;
        }

        self.entity.velocity.x = move_towards(
            self.entity.velocity.x,
            self.frame_input.move_x * self.stats.max_speed,
            self.stats.acceleration * dt,
        );
    }

    fn handle_gravity(&mut self, dt: f32) {
        if self.steam > 0 {
            //* Slow off the grate, then faster and faster: no kick.
            let whole = f32::from(config::scale_ticks(config::STEAM_TICKS, self.tick_rate));
            let t = 1.0 - f32::from(self.steam - 1) / whole;
            self.steam -= 1;
            self.launched = true;
            self.entity.velocity.y = -config::STEAM_LIFT * (t * t * (3.0 - 2.0 * t)).max(0.05);
            //* It carries her first and gives the steering back as she rises, or holding on
            //* toward a ledge would put her into the wall under it.
            let most = self.stats.max_speed * (0.2 + 0.8 * t * t);
            self.entity.velocity.x = self.entity.velocity.x.clamp(-most, most);
            return;
        }
        if self.entity.is_grounded && self.entity.velocity.y >= 0.0 {
            self.entity.velocity.y = self.stats.grounding_force;
        } else {
            let mut gravity = self.stats.fall_acceleration;
            if self.ended_jump_early && self.entity.velocity.y < 0.0 {
                gravity *= self.stats.jump_end_early_gravity_mod;
            }
            self.entity.velocity.y = move_towards(
                self.entity.velocity.y,
                self.stats.max_fall_speed,
                gravity * dt,
            );
        }
    }

    pub(crate) fn can_dash(&self) -> bool {
        if self.dash_charge.ready == 0 {
            return false;
        }
        if !self.entity.is_grounded && self.has_air_dashed {
            return false;
        }
        !matches!(
            self.state,
            PlayerState::Death | PlayerState::Dash | PlayerState::AirDash
        )
    }

    fn enter_dash(&mut self) {
        self.dash_direction = if self.entity.facing_right { 1.0 } else { -1.0 };
        self.dash_charge.spend();
        self.phase_timer = config::scale_ticks(PHASE_TICKS, self.tick_rate);

        let is_air = !self.entity.is_grounded;
        if is_air {
            self.has_air_dashed = true;
            self.state = PlayerState::AirDash;
        } else {
            self.state = PlayerState::Dash;
        }

        //?Combat FSM tracks i-frame timing
        fsm::begin_move(&mut self.entity.combat, MoveId::Dash, &self.move_db);
        self.pending_audio.push(AudioEvent::Dash);
    }

    //? Same wall the player last jumped from, prevents single-wall climbing.
    fn is_wall_jump_blocked(&self) -> bool {
        self.last_wall_jump_dir != 0.0 && self.last_wall_jump_dir == self.wall_direction
    }

    fn wall_jump(&mut self) {
        if self.is_wall_jump_blocked() {
            self.jump_to_consume = false;
            return;
        }

        let away = -self.wall_direction;
        self.entity.velocity.x = self.cached_wall_jump_power_x * away;
        self.entity.velocity.y = -self.cached_wall_jump_power_y;
        self.wall_jump_lock_timer = self.cached_wall_jump_lock_ticks;
        self.last_wall_jump_dir = self.wall_direction;
        //?Snap facing toward the destination wall immediately
        self.entity.facing_right = away > 0.0;
        self.state = PlayerState::Jump;
        self.coyote_usable = false;
        self.ended_jump_early = false;
        //* As high for a tap as for a press held: off a wall a tap would not win back what the
        //* next catch loses.
        self.launched = true;
        self.wall_coyote = 0;
        self.jump_to_consume = false;
        self.tick_jump_was_pressed = None;
        self.pending_audio.push(AudioEvent::Jump);
    }

    //? Jump pressed now, or a moment before she caught the wall.
    fn wants_off_wall(&self) -> bool {
        let early = |t: u64| self.current_tick <= t + self.stats.jump_buffer_ticks as u64;
        self.jump_to_consume || self.tick_jump_was_pressed.is_some_and(early)
    }

    fn enter_wall_grab(&mut self) {
        let dir = if self.entity.touching_wall_left {
            -1.0
        } else {
            1.0
        };
        self.wall_direction = dir;
        self.wall_grab_timer = self.cached_wall_grab_timeout;
        self.wall_jump_lock_timer = 0; //* Arriving at a wall unlocks input
        self.has_air_dashed = false;
        self.state = PlayerState::WallGrab;
        self.pending_audio.push(AudioEvent::WallGrab);
    }

    pub fn enter_hitstop(&mut self, ticks: u16) {
        self.hitstop_timer = ticks;
        self.hitstop_return_state = self.state;
    }

    pub fn enter_death(&mut self) {
        //? Stop the run loop SFX if it was playing when death occurred.
        if self.state == PlayerState::Run {
            self.pending_audio.push(AudioEvent::RunStop);
        }
        self.is_dead = true;
        self.state = PlayerState::Death;
        self.entity.velocity = Vec2::ZERO;
        self.pending_audio.push(AudioEvent::Death);
    }

    pub fn respawn(&mut self, pos: Vec2) {
        self.is_dead = false;
        self.entity.position = pos;
        self.entity.velocity = Vec2::ZERO;
        self.entity.health = crate::combat::Health::new(1.0);
        self.entity.combat = crate::combat::CombatState::default();
        entity::despawn_hitbox(&mut self.entity);
        self.input_buffer.clear();
        self.combat_snapshot = CombatInputSnapshot::default();
        self.jump_to_consume = false;
        self.tick_jump_was_pressed = None;
        self.buffered_jump_usable = false;
        self.coyote_usable = false;
        self.state = PlayerState::Idle;
        self.dash_charge = Charges::new(1, DASH_COOLDOWN_TICKS);
        self.grapple_charges = Charges::new(GRAPPLE_CHARGES, GRAPPLE_RECHARGE_TICKS);
        self.note_charge = Charges::new(1, u16::MAX);
        self.note_t = 0;
        self.note_gone = 0;
        self.cut_open = 0;
        self.cut_wanted = false;
        self.cut_at = None;
        self.note_rung = false;
        self.sling_target = None;
        self.slung = false;
        self.has_air_dashed = false;
        self.phase_timer = 0;
        self.wall_jump_lock_timer = 0;
        self.wall_grab_timer = 0;
        self.wall_detach_timer = 0;
        self.wall_coyote = 0;
        self.last_wall_jump_dir = 0.0;
        self.grabbed_wall_bottom = f32::INFINITY;
        self.wall_detach_cooldown = 0;
        self.hitstop_timer = 0;
        self.hitstop_return_state = PlayerState::Idle;
        self.drop_through_timer = 0;
        self.grapple_target = None;
        self.grapple_launch_dir = Vec2::ZERO;
        self.grapple_slingshot_timer = 0;
        self.grapple_is_enemy_target = false;
        self.grapple_chain = None;
        self.grapple_arrived_at_enemy = false;
        self.prev_position = pos;
        self.pending_audio.clear();
        self.pending_audio.push(AudioEvent::Respawn);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fixed_update(
        &mut self,
        dt: f32,
        tick: u64,
        tick_rate: u32,
        solid_platforms: &[AABB],
        one_way_platforms: &[AABB],
        wall_platforms: &[AABB],
        physics_config: &PhysicsConfig,
    ) {
        self.fixed_update_inner(
            dt,
            tick,
            tick_rate,
            solid_platforms,
            one_way_platforms,
            wall_platforms,
            physics_config,
        );
        //? A latched press is seen by exactly one tick.
        self.frame_input.jump_down = false;
    }

    #[allow(clippy::too_many_arguments)]
    fn fixed_update_inner(
        &mut self,
        dt: f32,
        tick: u64,
        tick_rate: u32,
        solid_platforms: &[AABB],
        one_way_platforms: &[AABB],
        wall_platforms: &[AABB],
        physics_config: &PhysicsConfig,
    ) {
        self.current_tick = tick;
        self.tick_rate = tick_rate;

        //? This sync overwrites PhysicsConfig each tick so the
        //? egui Physics Tuner takes effect immediately without a recompile.
        self.stats.fall_acceleration = physics_config.gravity;
        self.stats.max_fall_speed = physics_config.max_fall_speed;
        self.stats.max_speed = physics_config.movement_speed;
        self.stats.grounding_force = physics_config.grounding_force;
        self.stats.acceleration = physics_config.acceleration;
        self.stats.ground_decel = physics_config.ground_decel;
        self.stats.air_decel = physics_config.air_decel;
        self.stats.jump_power = physics_config.jump_power;
        self.stats.jump_end_early_gravity_mod = physics_config.jump_end_early_gravity_mod;
        self.stats.coyote_ticks = config::scale_ticks(physics_config.coyote_ticks, tick_rate);
        self.stats.jump_buffer_ticks =
            config::scale_ticks(physics_config.jump_buffer_ticks, tick_rate);
        self.cached_wall_slide_speed = physics_config.wall_slide_speed;
        self.cached_wall_jump_power_x = physics_config.wall_jump_power_x;
        self.cached_wall_jump_power_y = physics_config.wall_jump_power_y;
        self.cached_wall_grab_timeout =
            config::scale_ticks(physics_config.wall_grab_timeout_ticks, tick_rate);
        self.cached_wall_jump_lock_ticks =
            config::scale_ticks(physics_config.wall_jump_lock_ticks, tick_rate);

        //? Save position for render interpolation (before any physics this step)
        self.prev_position = self.entity.position;

        self.dash_charge.tick();
        //* No throws come back while she hangs on one.
        if self.state != PlayerState::Swing {
            self.grapple_charges.tick();
        }
        self.wall_jump_lock_timer = self.wall_jump_lock_timer.saturating_sub(1);
        self.drop_through_timer = self.drop_through_timer.saturating_sub(1);
        self.wall_detach_cooldown = self.wall_detach_cooldown.saturating_sub(1);
        self.wall_coyote = self.wall_coyote.saturating_sub(1);

        //? Capture state before any this-tick changes to detect Run start/stop.
        let pre_step_state = self.state;

        //? HITSTOP: freeze all logic while timer is active
        if self.hitstop_timer > 0 {
            self.hitstop_timer -= 1;
            return;
        }

        //? DEATH: minimal physics only
        if self.state == PlayerState::Death {
            self.entity.velocity.x = 0.0;
            self.handle_gravity(dt);
            entity::integrate_and_collide_with_one_way(
                &mut self.entity,
                solid_platforms,
                one_way_platforms,
                dt,
            );
            return;
        }

        self.tug = Vec2::ZERO;
        self.hook_age = self.hook_age.saturating_add(1);

        //? 1. Push combat inputs into buffer
        self.push_combat_inputs(tick);

        //? 2. Try consume buffered input (start combat, dash, or parry)
        if !matches!(
            self.state,
            PlayerState::Dash
                | PlayerState::AirDash
                | PlayerState::WallSlide
                | PlayerState::WallGrab
                | PlayerState::GrapplePull
                | PlayerState::GrappleSlingshot
                | PlayerState::ChainHang
                | PlayerState::Through
                | PlayerState::Cut
        ) {
            let swinging = self.state == PlayerState::Swing;
            self.try_consume_combat_input(tick);
            //* A dash lets go of the rope.
            if swinging && self.state != PlayerState::Swing {
                self.drop_rope();
            }
        }

        //? 3. Advance combat FSM for timed states
        if self.is_combat_fsm_state() {
            self.advance_combat_state(tick);
        }

        //? 4. Expire old buffer entries
        self.input_buffer.expire(tick);

        //* Anything that takes her out of the air she rides takes her off the steam.
        if !matches!(
            self.state,
            PlayerState::Jump
                | PlayerState::Fall
                | PlayerState::Parry
                | PlayerState::AttackHorizontal
                | PlayerState::AttackUp
        ) {
            self.steam = 0;
        }

        //? 5. State-specific movement
        match self.state {
            PlayerState::Idle | PlayerState::Run => {
                self.handle_jump();
                self.handle_direction(dt);
                self.handle_gravity(dt);
            }
            PlayerState::Jump | PlayerState::Fall => {
                self.handle_jump();
                self.handle_direction(dt);
                self.handle_gravity(dt);
            }
            PlayerState::WallSlide => {
                self.handle_wall_slide_movement(dt);
            }
            PlayerState::WallGrab => {
                self.handle_wall_grab_movement();
            }
            PlayerState::Dash => {
                self.handle_dash_movement(physics_config.dash_speed);
            }
            PlayerState::AirDash => {
                self.handle_dash_movement(physics_config.dash_speed);
            }
            PlayerState::Parry => {
                self.handle_parry_movement(dt);
            }
            PlayerState::Note => self.handle_note(dt),
            PlayerState::Through | PlayerState::Cut => self.handle_through(),
            PlayerState::AttackHorizontal | PlayerState::AttackUp | PlayerState::AttackDown => {
                self.handle_combat_movement(dt);
            }
            PlayerState::GrapplePull => {
                self.handle_grapple_movement(
                    dt,
                    physics_config.grapple_pull_speed,
                    physics_config.grapple_slingshot_force,
                    config::scale_ticks(physics_config.grapple_slingshot_ticks, tick_rate),
                );
            }
            PlayerState::GrappleSlingshot => {
                self.handle_grapple_slingshot();
            }
            PlayerState::Swing => self.handle_swing(dt),
            PlayerState::ChainHang => {
                //? The game keeps her on the chain (it moves); here she can only let go.
                self.entity.velocity = Vec2::ZERO;
                if self.jump_to_consume {
                    self.jump_to_consume = false;
                    self.leave_chain();
                    self.execute_jump();
                } else if self.frame_input.move_y > 0.5 {
                    self.leave_chain();
                }
            }
            PlayerState::Death => {}
        }

        //? 6. Clamp horizontal velocity for non-override states
        if !matches!(
            self.state,
            PlayerState::Dash
                | PlayerState::AirDash
                | PlayerState::GrapplePull
                | PlayerState::GrappleSlingshot
                | PlayerState::Swing
                | PlayerState::Through
                | PlayerState::Cut
        ) {
            let most = self.stats.max_speed.max(self.carry);
            self.entity.velocity.x = self.entity.velocity.x.clamp(-most, most);
        }

        //? 7. Physics: integrate velocity + resolve collisions
        //* Grapple states collide with solids but ignore one-way platforms.
        self.was_grounded = self.entity.is_grounded;
        if self.entity.is_grounded {
            self.last_anchor = None;
            self.last_bell = None;
            self.last_great = None;
            self.last_worker = None;
        }
        if matches!(
            self.state,
            PlayerState::GrapplePull
                | PlayerState::GrappleSlingshot
                | PlayerState::ChainHang
                | PlayerState::Swing
        ) {
            entity::integrate_and_collide_with_one_way(&mut self.entity, solid_platforms, &[], dt);
        } else {
            let pre_collision_vx = self.entity.velocity.x;

            entity::integrate_and_collide_with_one_way(
                &mut self.entity,
                solid_platforms,
                if self.drop_through_timer > 0 {
                    &[]
                } else {
                    one_way_platforms
                },
                dt,
            );

            //? Remember which wall flags the collision resolver set
            let collision_wall_left = self.entity.touching_wall_left;
            let collision_wall_right = self.entity.touching_wall_right;

            //? 8. Filter wall flags: only count Wall-type platforms (not floor edges)
            self.filter_wall_contacts(wall_platforms);

            //? Dash states intentionally do NOT restore X here: they should stop on solids.
            if !matches!(self.state, PlayerState::Dash | PlayerState::AirDash)
                && ((collision_wall_left && !self.entity.touching_wall_left)
                    || (collision_wall_right && !self.entity.touching_wall_right))
            {
                self.entity.velocity.x = pre_collision_vx;
            }

            //? When touching a confirmed Wall while airborne, inject a small velocity
            //? toward the wall so contact persists next tick.
            //? Only when the player isn't actively pressing away from the wall.
            if !self.entity.is_grounded
                && matches!(self.state, PlayerState::Jump | PlayerState::Fall)
            {
                let pressing_away_left =
                    self.entity.touching_wall_left && self.frame_input.move_x > 0.1;
                let pressing_away_right =
                    self.entity.touching_wall_right && self.frame_input.move_x < -0.1;
                if self.entity.touching_wall_left && !pressing_away_left {
                    self.entity.velocity.x = self.entity.velocity.x.min(-15.0);
                } else if self.entity.touching_wall_right && !pressing_away_right {
                    self.entity.velocity.x = self.entity.velocity.x.max(15.0);
                }
            }
        }

        //? 9. Post-physics state transitions
        self.post_physics_transitions(wall_platforms);

        //? Emit run-loop start/stop when Run state is entered or exited this tick.
        match (pre_step_state, self.state) {
            (s, PlayerState::Run) if s != PlayerState::Run => {
                self.pending_audio.push(AudioEvent::Run);
            }
            (PlayerState::Run, s) if s != PlayerState::Run => {
                self.pending_audio.push(AudioEvent::RunStop);
            }
            _ => {}
        }
    }

    fn is_combat_fsm_state(&self) -> bool {
        //? GrapplePull is intentionally excluded. It has no fixed frame budget.
        //* It runs until the position-based arrival check fires the slingshot.
        matches!(
            self.state,
            PlayerState::Dash
                | PlayerState::AirDash
                | PlayerState::Parry
                | PlayerState::AttackHorizontal
                | PlayerState::AttackUp
                | PlayerState::AttackDown
        ) || (self.state == PlayerState::Swing && !self.entity.combat.is_idle())
    }

    //? Push combat input snapshot into buffer, then clear snapshot.
    fn push_combat_inputs(&mut self, tick: u64) {
        //? A strike out of the spin, or just after, is the cut.
        self.cut_open = self.cut_open.saturating_sub(1);
        if self.combat_snapshot.attack_pressed && self.cut_at.is_some() {
            let spins = self.state == PlayerState::Through;
            let free = matches!(
                self.state,
                PlayerState::Idle | PlayerState::Run | PlayerState::Jump | PlayerState::Fall
            );
            if spins || free && self.cut_open > 0 {
                self.combat_snapshot.attack_pressed = false;
                if spins {
                    self.cut_wanted = true;
                } else {
                    self.enter_cut();
                }
            }
        }
        if self.combat_snapshot.attack_pressed {
            //?Directional attacks based on vertical aim
            let move_id = if self.frame_input.move_y < -0.5 {
                MoveId::AttackUp
            } else if self.frame_input.move_y > 0.5
                && !self.entity.is_grounded
                && self.abilities.down_strike
            {
                MoveId::AttackDown
            } else {
                MoveId::AttackHorizontal
            };
            self.input_buffer.push(move_id, tick);
            self.last_attack_press = Some(tick);
        }
        if self.combat_snapshot.dash_pressed && self.abilities.dash && self.can_dash() {
            self.input_buffer.push(MoveId::Dash, tick);
        }
        if self.combat_snapshot.block_pressed {
            self.input_buffer.push(MoveId::Parry, tick);
        }
        if self.combat_snapshot.grapple_pressed && self.abilities.hook {
            self.input_buffer.push(MoveId::Grapple, tick);
        }
        if self.combat_snapshot.note_pressed
            && self.abilities.note
            && self.note_charge.ready > 0
            && self.entity.is_grounded
            && matches!(self.state, PlayerState::Idle | PlayerState::Run)
        {
            self.state = PlayerState::Note;
            self.note_t = 0;
            self.note_gone = 0;
        }

        //todo Drop-through: Down + Jump on one-way platform
        if self.frame_input.jump_down && self.frame_input.move_y > 0.5 && self.entity.is_grounded {
            self.drop_through_timer = config::scale_ticks(6, self.tick_rate);
            self.jump_to_consume = false;
        }

        self.combat_snapshot = CombatInputSnapshot::default();
    }

    //? Try to consume buffered input and start a move or dash.
    fn try_consume_combat_input(&mut self, tick: u64) {
        if let Some(move_id) = self
            .input_buffer
            .consume(&self.entity.combat, &self.move_db, tick)
        {
            self.start_combat_move(move_id);
        }
    }

    //? Single source of truth for entering any combat move from a MoveId.
    //? Called from both the normal input path and the recovery-cancel path.
    fn start_combat_move(&mut self, move_id: MoveId) {
        log::debug!("move {move_id:?} at {}", self.entity.position);
        match move_id {
            MoveId::Dash => self.enter_dash(),
            MoveId::Parry => {
                log::debug!("PLAY guard up, tick {}", self.current_tick);
                fsm::begin_move(&mut self.entity.combat, MoveId::Parry, &self.move_db);
                //* On the rope one hand is enough for the rod: she keeps swinging.
                if self.state != PlayerState::Swing {
                    self.state = PlayerState::Parry;
                }
            }
            MoveId::AttackHorizontal => {
                fsm::begin_move(
                    &mut self.entity.combat,
                    MoveId::AttackHorizontal,
                    &self.move_db,
                );
                //* From the rope too, one-handed, without letting go of it.
                if self.state != PlayerState::Swing {
                    self.state = PlayerState::AttackHorizontal;
                }
                self.pending_audio.push(AudioEvent::Swing);
            }
            MoveId::AttackUp => {
                fsm::begin_move(&mut self.entity.combat, MoveId::AttackUp, &self.move_db);
                if self.state != PlayerState::Swing {
                    self.state = PlayerState::AttackUp;
                }
                self.pending_audio.push(AudioEvent::Swing);
            }
            MoveId::AttackDown => {
                fsm::begin_move(&mut self.entity.combat, MoveId::AttackDown, &self.move_db);
                self.state = PlayerState::AttackDown;
                self.pending_audio.push(AudioEvent::Swing);
            }
            //? Metal in the air within reach: the hook goes for that, and she stays where she is.
            MoveId::Grapple if self.sling_target.is_some() && self.grapple_charges.ready > 0 => {
                self.sling_target = None;
                self.grapple_charges.spend();
                self.slung = true;
                self.pending_audio.push(AudioEvent::GrappleEnemy);
            }
            MoveId::Grapple => {
                //?Requires a valid target (populated in lib.rs each tick)
                if let Some(target) = self.grapple_target
                    && self.grapple_charges.ready > 0
                {
                    self.grapple_charges.spend();
                    self.grapple_hold = 0;
                    self.hook_age = 0;
                    self.thrown_at = self.entity.velocity;
                    self.lifted = self.entity.is_grounded;
                    let diff = target - self.entity.position;
                    let dist = diff.length();
                    self.grapple_launch_dir = if dist > 0.001 {
                        diff / dist
                    } else {
                        let face = if self.entity.facing_right { 1.0 } else { -1.0 };
                        Vec2::new(face, -0.3).normalize()
                    };
                    fsm::begin_move(&mut self.entity.combat, MoveId::Grapple, &self.move_db);
                    self.entity.combat.invincible = true;
                    self.state = PlayerState::GrapplePull;
                    if self.grapple_is_enemy_target {
                        self.pending_audio.push(AudioEvent::GrappleEnemy);
                    } else {
                        self.pending_audio.push(AudioEvent::GrappleStatic);
                    }
                }
            }
        }
    }

    //? Advance the combat FSM and handle phase transitions.
    fn advance_combat_state(&mut self, tick: u64) {
        let on_rope = self.state == PlayerState::Swing;
        let transition = fsm::advance_combat_fsm(&mut self.entity.combat, &self.move_db);

        if let Some(new_phase) = transition {
            match new_phase {
                CombatPhase::Idle => {
                    entity::despawn_hitbox(&mut self.entity);
                    self.entity.hit_landed = false;
                    //? Dashed off an edge: the time to jump starts when the dash ends.
                    if self.state == PlayerState::Dash && !self.entity.is_grounded {
                        self.tick_left_grounded = tick;
                    }
                    self.state = if self.entity.is_grounded {
                        PlayerState::Idle
                    } else {
                        PlayerState::Fall
                    };
                    if on_rope {
                        self.state = PlayerState::Swing;
                    }
                }
                CombatPhase::Active => {
                    entity::spawn_hitbox(&mut self.entity, &self.move_db);
                }
                CombatPhase::Startup => {}
                CombatPhase::Recovery => {
                    entity::despawn_hitbox(&mut self.entity);
                    //?On recovery, check buffer for queued cancel
                    if let Some(move_id) =
                        self.input_buffer
                            .consume(&self.entity.combat, &self.move_db, tick)
                    {
                        self.start_combat_move(move_id);
                        if on_rope && self.state != PlayerState::Swing {
                            self.drop_rope();
                        }
                    }
                }
            }
        }
    }

    fn handle_wall_slide_movement(&mut self, _dt: f32) {
        self.entity.velocity.y = self.cached_wall_slide_speed;
        //? Small push INTO the wall to maintain collision contact every tick.
        self.entity.velocity.x = self.wall_direction * 100.0;

        if self.wants_off_wall() {
            self.wall_jump();
            self.jump_to_consume = false;
            self.tick_jump_was_pressed = None;
            self.wall_detach_timer = 0;
            return;
        }

        let away = -self.wall_direction;
        if self.frame_input.move_x * away > 0.1 {
            self.wall_detach_timer += 1;
            let grace = config::scale_ticks(WALL_DETACH_GRACE_TICKS, self.tick_rate);
            if self.wall_detach_timer >= grace {
                self.push_off_wall();
            }
        } else {
            self.wall_detach_timer = 0;
        }
    }

    //? The stick held away from the wall: she steps off it, and does not catch the same wall
    //? again in the next moment.
    fn push_off_wall(&mut self) {
        self.wall_detach_timer = 0;
        self.wall_detach_cooldown = config::scale_ticks(8, self.tick_rate);
        self.wall_coyote = self.stats.coyote_ticks;
        self.entity.velocity.x = -self.wall_direction * 60.0;
        self.state = PlayerState::Fall;
    }

    fn handle_wall_grab_movement(&mut self) {
        self.entity.velocity.y = 0.0;
        self.entity.velocity.x = self.wall_direction * 100.0;

        //? Wall jump (always takes priority)
        if self.wants_off_wall() {
            self.wall_jump();
            self.jump_to_consume = false;
            self.tick_jump_was_pressed = None;
            self.wall_detach_timer = 0;
            return;
        }

        //? Move away → grace timer then fall
        let away = -self.wall_direction;
        if self.frame_input.move_x * away > 0.1 {
            self.wall_detach_timer += 1;
            let grace = config::scale_ticks(WALL_DETACH_GRACE_TICKS, self.tick_rate);
            if self.wall_detach_timer >= grace {
                self.push_off_wall();
            }
            return;
        } else {
            self.wall_detach_timer = 0;
        }

        //? Direction input never re-enters grab to avoid oscillation on held input.
        self.wall_grab_timer = self.wall_grab_timer.saturating_sub(1);
        if self.wall_grab_timer == 0 {
            self.state = PlayerState::WallSlide;
        }
    }

    fn handle_dash_movement(&mut self, dash_speed: f32) {
        self.entity.velocity.x = dash_speed * self.dash_direction;
        self.entity.velocity.y = if self.state == PlayerState::Dash {
            self.stats.grounding_force
        } else {
            0.0
        };
    }

    fn handle_parry_movement(&mut self, dt: f32) {
        self.entity.velocity.x = 0.0;
        self.handle_gravity(dt);
    }

    //? She stands still and it gathers. Let go too soon, or dash, strike, parry or jump, and
    //? it is only broken off, not spent.
    fn handle_note(&mut self, dt: f32) {
        self.entity.velocity.x = 0.0;
        self.handle_gravity(dt);
        if !self.entity.is_grounded || self.jump_to_consume {
            self.state = PlayerState::Idle;
            return;
        }
        if self.note_gone > 0 {
            self.note_gone += 1;
            if self.note_gone > NOTE_AFTER {
                self.state = PlayerState::Idle;
            }
            return;
        }
        let full = config::scale_ticks(NOTE_GATHERS, self.tick_rate);
        if self.note_t < full {
            //* Up the scale, each step sooner than the last.
            for (note, at) in NOTE_STEPS.into_iter().enumerate() {
                if self.note_t == (at * f32::from(full)) as u16 {
                    self.pending_audio.push(AudioEvent::ParryNote(note as u8));
                    self.pending_audio.push(AudioEvent::Beat);
                }
            }
            self.note_t += 1;
            if self.note_t == full {
                self.pending_audio.push(AudioEvent::ParryNote(7));
            }
        }
        if !self.frame_input.note_held {
            if self.note_t < full {
                self.state = PlayerState::Idle;
                return;
            }
            self.note_charge.ready = 0;
            self.note_rung = true;
            self.note_gone = 1;
        }
    }

    //? The note she holds: how far gathered (0 to 1), over 1 once it has been let go.
    pub fn note_held(&self) -> Option<f32> {
        let full = f32::from(config::scale_ticks(NOTE_GATHERS, self.tick_rate));
        (self.state == PlayerState::Note).then(|| {
            if self.note_gone > 0 {
                1.0 + f32::from(self.note_gone) / f32::from(NOTE_AFTER)
            } else {
                f32::from(self.note_t) / full
            }
        })
    }

    //? A blow came down on nothing as she dashed: the dash is hers again, and she spins out
    //? of it facing back. `by`: whose it was, and where they stand.
    pub fn go_through(&mut self, by: Option<(usize, f32)>) {
        self.dash_charge.refill();
        self.has_air_dashed = false;
        self.entity.combat = crate::combat::CombatState::default();
        self.entity.combat.invincible = true;
        entity::despawn_hitbox(&mut self.entity);
        self.input_buffer.clear();
        self.state = PlayerState::Through;
        self.through_t = 0;
        self.cut_wanted = false;
        self.cut_at = by.map(|b| b.0);
        self.cut_met = false;
        self.streak_from = self.entity.position;
        //* Always out on the far side of them.
        if let Some((_, x)) = by {
            let past = (self.entity.position.x - x) * self.dash_direction;
            self.through_far = (34.0 - past).clamp(16.0, 74.0);
        } else {
            self.through_far = 30.0;
        }
    }

    fn enter_cut(&mut self) {
        self.state = PlayerState::Cut;
        self.through_t = 0;
        self.cut_open = 0;
        self.cut_wanted = false;
        self.cut_met = false;
        self.entity.combat.invincible = true;
        self.entity.facing_right = self.dash_direction < 0.0;
        self.dash_direction = -self.dash_direction;
        self.streak_from = self.entity.position;
        self.through_far = CUT_FAR;
        self.pending_audio.push(AudioEvent::Dash);
        self.pending_audio.push(AudioEvent::Swing);
    }

    fn handle_through(&mut self) {
        let cut = self.state == PlayerState::Cut;
        let long = config::scale_ticks(if cut { CUT_TICKS } else { THROUGH_TICKS }, self.tick_rate);
        let t = f32::from(self.through_t) / f32::from(long);
        //* Fast out of it and slowing: the speeds add up to the whole way.
        let pace = 2.0 * (1.0 - t) * self.through_far / f32::from(long);
        self.entity.velocity.x = self.dash_direction * pace * self.tick_rate as f32;
        self.entity.velocity.y = 0.0;
        self.phase_timer = config::scale_ticks(PHASE_TICKS, self.tick_rate);
        self.through_t += 1;
        if !cut {
            self.entity.facing_right = self.dash_direction < 0.0;
            if self.cut_wanted && self.through_t * 2 > long {
                return self.enter_cut();
            }
        }
        if self.through_t >= long {
            self.entity.combat.invincible = false;
            self.entity.velocity.x = 0.0;
            self.cut_open = if cut {
                0
            } else {
                config::scale_ticks(CUT_OPEN, self.tick_rate)
            };
            if cut {
                self.cut_at = None;
            }
            self.state = if self.entity.is_grounded {
                PlayerState::Idle
            } else {
                PlayerState::Fall
            };
        }
    }

    //? How far through the spin or the cut she is, 0 to 1.
    pub fn through(&self) -> f32 {
        let long = if self.state == PlayerState::Cut {
            CUT_TICKS
        } else {
            THROUGH_TICKS
        };
        f32::from(self.through_t) / f32::from(config::scale_ticks(long, self.tick_rate))
    }

    fn handle_combat_movement(&mut self, dt: f32) {
        if self.state == PlayerState::AttackDown {
            //* She steers on the way down, and is done with it once her feet are on something.
            self.handle_direction(dt);
            self.handle_gravity(dt);
            if self.entity.is_grounded {
                self.entity.combat = crate::combat::CombatState::default();
                entity::despawn_hitbox(&mut self.entity);
                self.state = PlayerState::Idle;
            }
            return;
        }
        self.entity.velocity.x =
            move_towards(self.entity.velocity.x, 0.0, self.stats.ground_decel * dt);
        self.handle_gravity(dt);
    }

    fn handle_grapple_movement(
        &mut self,
        dt: f32,
        pull_speed: f32,
        slingshot_force: f32,
        slingshot_ticks: u16,
    ) {
        match self.catch_swing() {
            Hold::Caught => return self.handle_swing(dt),
            Hold::Waiting => return self.handle_gravity(dt),
            Hold::No => {}
        }
        if let Some(target) = self.grapple_target {
            let diff = target - self.entity.position;
            let dist = diff.length();

            let movement_step = pull_speed * dt;
            if dist <= movement_step {
                self.entity.position = target;

                if self.grapple_is_enemy_target {
                    self.entity.velocity = Vec2::ZERO;
                    self.grapple_arrived_at_enemy = true;
                    //* Don't clear grapple_target yet   lib.rs needs it for the check
                } else if self.grapple_chain.is_some() {
                    //? A great bell's chain: she catches hold and stays.
                    self.entity.velocity = Vec2::ZERO;
                    self.entity.combat = crate::combat::CombatState::default();
                    entity::despawn_hitbox(&mut self.entity);
                    self.state = PlayerState::ChainHang;
                } else if self.grapple_great == Some(crate::great_swing::CROWN) {
                    //? Up on the crown: she comes down on it, not past it.
                    self.last_great = self.grapple_great;
                    self.exit_grapple();
                    self.entity.velocity = Vec2::new(0.0, -90.0);
                } else {
                    //? Static node. The throw keeps the pull's direction, but held input
                    //? picks the side, so she can carry on to the next anchor.
                    //* Off the lip of the bell over the pit it is always up its side: the crown is
                    //* in reach from there, and the way she came may well be down.
                    let dir = if self.grapple_great.is_some() {
                        //* The whole height of it, whether she holds jump or not.
                        self.launched = true;
                        self.ended_jump_early = false;
                        Vec2::new(self.frame_input.move_x * 0.3, -1.25)
                    } else {
                        self.slingshot_dir()
                    };
                    self.entity.velocity = dir * slingshot_force;
                    self.last_anchor = Some(target);
                    self.last_bell = self.grapple_bell;
                    self.last_great = self.grapple_great;
                    self.grapple_target = None;
                    self.grapple_slingshot_timer = slingshot_ticks;
                    self.entity.combat = crate::combat::CombatState::default();
                    self.entity.combat.invincible = true;
                    entity::despawn_hitbox(&mut self.entity);
                    self.state = PlayerState::GrappleSlingshot;
                }
            } else {
                self.entity.velocity = self.grapple_launch_dir * pull_speed;
                self.tug = -self.grapple_launch_dir * PULL_TUG;
            }
        } else {
            self.exit_grapple();
        }
    }

    //? The grapple still held a moment after the throw: the chain goes taut where she is and
    //? she swings, with the speed she had across it. From above, she drops in under it.
    //? Until it is clear whether she taps or holds she flies on as she was, so the chain
    //? keeps its full length. From the ground the hook lifts her first, as a tap does.
    fn catch_swing(&mut self) -> Hold {
        let Some(anchor) = self.grapple_target else {
            return Hold::No;
        };
        let to_her = self.entity.position - anchor;
        if !self.frame_input.grapple_held
            || !self.abilities.swing
            || (self.grapple_is_enemy_target && !self.worker_hangs)
            || self.grapple_chain.is_some()
            || self.grapple_great == Some(crate::great_swing::CROWN)
        {
            self.grapple_hold = u16::MAX; //* a tap: this throw stays a pull
            return Hold::No;
        }
        if self.grapple_hold == u16::MAX {
            return Hold::No;
        }
        self.grapple_hold += 1;
        if self.grapple_hold < SWING_HOLD_TICKS {
            return if self.lifted { Hold::No } else { Hold::Waiting };
        }
        if self.entity.is_grounded {
            return Hold::No;
        }
        self.rope = to_her.length().clamp(SWING_SHORTEST, SWING_LONGEST);
        self.paying_out = self.rope < SWING_CATCH;
        self.caught_over = to_her.y < 0.0 || self.worker_hangs;
        let out = to_her.normalize_or(Vec2::Y);
        let v = if self.lifted {
            self.thrown_at
        } else {
            self.entity.velocity
        };
        self.entity.velocity = v - out * v.dot(out);
        self.entity.combat = crate::combat::CombatState::default();
        entity::despawn_hitbox(&mut self.entity);
        self.carry = 0.0;
        self.launched = false;
        self.ended_jump_early = false;
        self.state = PlayerState::Swing;
        log::debug!("swing on a chain of {:.0}", self.rope);
        Hold::Caught
    }

    //? A pendulum: gravity, a push along the arc from the stick, and a chain that never
    //? stretches. Up and down climb it. Letting go, or a jump, throws her off.
    fn handle_swing(&mut self, dt: f32) {
        let Some(anchor) = self.grapple_target else {
            self.drop_rope();
            self.state = PlayerState::Fall;
            return;
        };
        if self.entity.is_grounded {
            self.drop_rope();
            self.state = PlayerState::Run;
            return;
        }
        if !self.frame_input.grapple_held || self.jump_to_consume {
            self.jump_to_consume = false;
            let v = self.entity.velocity;
            self.drop_rope();
            //* A little more than she had, and up, so letting go always feels like a throw.
            self.entity.velocity = Vec2::new(v.x * FLING_BOOST, v.y - FLING_LIFT);
            self.carry = self.entity.velocity.x.abs();
            self.launched = true;
            self.state = PlayerState::Jump;
            self.pending_audio.push(AudioEvent::Jump);
            log::debug!("let go at {:.0}", self.entity.velocity);
            return;
        }
        //* Caught close under the bell, the rope runs through her hands to a length worth
        //* swinging on, taut all the way. Climbing stops it.
        if self.frame_input.move_y < -0.3 || self.rope >= SWING_CATCH {
            self.paying_out = false;
        } else if self.paying_out {
            self.rope += SWING_PAY_OUT * dt;
        }
        //* Caught from above there is too much rope out: she hauls herself in as she drops.
        if self.caught_over && self.rope > SWING_HAUL_TO {
            self.rope = (self.rope - SWING_HAUL * dt).max(SWING_HAUL_TO);
        }
        let climb = self.frame_input.move_y * SWING_CLIMB * dt;
        self.rope = (self.rope + climb).clamp(SWING_SHORTEST, SWING_LONGEST);

        let p = self.entity.position;
        let mut v = self.entity.velocity;
        v.y += self.stats.fall_acceleration * SWING_GRAVITY * dt;
        let out = (p - anchor).normalize_or(Vec2::Y);
        let along = Vec2::new(out.y, -out.x);
        //* The stick pushes with the swing, hardest at the bottom of the arc; against it, or
        //* at the end of it, it does nothing, so she never just hangs there leaning.
        let push = self.frame_input.move_x;
        let going = v.dot(along) * push.signum();
        if push.abs() > 0.1 && (going > 0.0 || out.y > 0.985) {
            v += along * (push * SWING_PUSH * out.y.max(0.0) * dt);
        }
        v *= 1.0 - SWING_DRAG * dt;
        let next = p + v * dt;
        let from_anchor = next - anchor;
        let on_arc = anchor + from_anchor.normalize_or(out) * self.rope;
        //* Slack only when she is inside the circle: the chain pulls, it never pushes.
        if from_anchor.length() >= self.rope {
            let taut = (on_arc - p) / dt;
            self.tug = v - taut;
            v = taut;
        }
        self.entity.velocity = v.clamp_length_max(SWING_FASTEST);
    }

    //? The hook is in something that moves: where it is now.
    pub fn follow_hook(&mut self, at: Vec2) {
        self.grapple_target = Some(at);
        if self.state == PlayerState::GrapplePull {
            self.grapple_launch_dir =
                (at - self.entity.position).normalize_or(self.grapple_launch_dir);
        }
    }

    //? The chain comes loose; the same anchor can't be taken again until she lands.
    fn drop_rope(&mut self) {
        self.last_anchor = self.grapple_target.take();
        self.last_bell = self.grapple_bell;
        self.last_great = self.grapple_great;
        self.last_worker = self.grapple_worker;
        self.grapple_is_enemy_target = false;
        self.grapple_hold = 0;
        self.rope = 0.0;
    }

    //? Slingshot coast: no gravity, velocity unchanged, decrement timer.
    fn handle_grapple_slingshot(&mut self) {
        self.grapple_slingshot_timer = self.grapple_slingshot_timer.saturating_sub(1);
        if self.grapple_slingshot_timer == 0 {
            self.entity.combat.invincible = false;
            self.state = PlayerState::Fall;
        }
    }

    //? Let go of a great bell's chain.
    pub fn leave_chain(&mut self) {
        self.grapple_chain = None;
        self.grapple_target = None;
        self.state = PlayerState::Fall;
    }

    //? Her strike as a held chain parts: a small hop, so there is time to reach the other.
    pub fn strike_from_chain(&mut self) {
        self.leave_chain();
        self.input_buffer.clear();
        self.last_attack_press = None;
        self.start_combat_move(MoveId::AttackHorizontal);
        self.entity.velocity.y = -160.0;
    }

    //? Safely exit grapple state: reset target, combat FSM, and transition to Idle/Fall.
    fn exit_grapple(&mut self) {
        self.grapple_target = None;
        self.entity.combat = crate::combat::CombatState::default();
        entity::despawn_hitbox(&mut self.entity);
        self.state = if self.entity.is_grounded {
            PlayerState::Idle
        } else {
            PlayerState::Fall
        };
    }

    fn post_physics_transitions(&mut self, wall_aabbs: &[AABB]) {
        if !self.was_grounded && self.entity.is_grounded {
            self.coyote_usable = true;
            self.buffered_jump_usable = true;
            self.ended_jump_early = false;
            self.has_air_dashed = false;
            self.last_wall_jump_dir = 0.0;
            self.wall_jump_lock_timer = 0;
            self.wall_detach_cooldown = 0;
            self.wall_coyote = 0;
            self.carry = 0.0;
            self.pending_audio.push(AudioEvent::Land);
        } else if self.was_grounded && !self.entity.is_grounded {
            self.tick_left_grounded = self.current_tick;
        }

        //? Reset air dash on wall touch
        if self.entity.touching_wall_left || self.entity.touching_wall_right {
            self.has_air_dashed = false;
            self.carry = 0.0;
            let touching_dir = if self.entity.touching_wall_left {
                -1.0
            } else {
                1.0
            };
            if self.last_wall_jump_dir != 0.0 && touching_dir != self.last_wall_jump_dir {
                self.last_wall_jump_dir = 0.0;
            }
        }

        if !self.entity.is_grounded
            && self.entity.velocity.y >= 0.0
            && (self.entity.touching_wall_left || self.entity.touching_wall_right)
            && self.wall_detach_cooldown == 0
            //? Not the side of the ledge she just ran off: that would eat her late jump.
            && !self.can_use_coyote()
            && matches!(self.state, PlayerState::Jump | PlayerState::Fall)
        {
            self.enter_wall_grab();
            //? Cache the grabbed wall's bottom for slide-past-bottom detach.
            self.grabbed_wall_bottom = self
                .find_grabbed_wall_bottom(wall_aabbs)
                .unwrap_or(f32::INFINITY);
            return;
        }

        if matches!(self.state, PlayerState::WallSlide | PlayerState::WallGrab) {
            //? Escape: player has slid past the bottom edge of the grabbed wall.
            let player_bottom = self.entity.position.y + self.entity.pushbox_size.y * 0.5;
            if player_bottom > self.grabbed_wall_bottom {
                self.grabbed_wall_bottom = f32::INFINITY;
                self.wall_contact_lost_ticks = 0;
                self.wall_detach_cooldown = config::scale_ticks(8, self.tick_rate);
                self.state = PlayerState::Fall;
                return;
            }

            let still_touching = if self.wall_direction < 0.0 {
                self.entity.touching_wall_left
            } else {
                self.entity.touching_wall_right
            };
            if self.entity.is_grounded {
                self.wall_contact_lost_ticks = 0;
                self.state = PlayerState::Idle;
                return;
            }
            if !still_touching {
                self.wall_contact_lost_ticks += 1;
                if self.wall_contact_lost_ticks >= 1 {
                    self.wall_contact_lost_ticks = 0;
                    self.wall_detach_cooldown = config::scale_ticks(8, self.tick_rate);
                    self.state = PlayerState::Fall;
                    return;
                }
            } else {
                self.wall_contact_lost_ticks = 0;
            }
        }

        if matches!(
            self.state,
            PlayerState::Idle | PlayerState::Run | PlayerState::Jump | PlayerState::Fall
        ) {
            if self.entity.is_grounded {
                let speed = self.entity.velocity.x.abs();
                self.state = if speed > VELOCITY_EPSILON {
                    PlayerState::Run
                } else {
                    PlayerState::Idle
                };
            } else if self.entity.velocity.y < 0.0 {
                self.state = PlayerState::Jump;
            } else {
                self.state = PlayerState::Fall;
            }
        }
    }

    pub fn update(&mut self, ctx: &Context<JourneyAction>) {
        self.gather_input(ctx);

        if self.wall_jump_lock_timer == 0
            && matches!(
                self.state,
                PlayerState::Idle
                    | PlayerState::Run
                    | PlayerState::Jump
                    | PlayerState::Fall
                    | PlayerState::Swing
            )
        {
            if self.frame_input.move_x > 0.1 {
                self.entity.facing_right = true;
            } else if self.frame_input.move_x < -0.1 {
                self.entity.facing_right = false;
            }
        }
    }

    pub fn collision_aabb(&self) -> AABB {
        AABB::new(self.entity.position, Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT))
    }

    //? Where a slingshot throws her: the pull's direction, with held input picking the side.
    pub fn slingshot_dir(&self) -> Vec2 {
        let mut dir = self.grapple_launch_dir;
        if self.frame_input.move_x.abs() > 0.1 {
            dir.x = dir.x.abs().max(0.6) * self.frame_input.move_x.signum();
            dir = dir.normalize_or(dir);
        }
        dir
    }

    //? Hitbox centre between the last two fixed ticks, for drawing.
    pub fn interp_position(&self, alpha: f32) -> Vec2 {
        self.prev_position + (self.entity.position - self.prev_position) * alpha
    }

    pub fn interpolated_position(&self, alpha: f32) -> Vec2 {
        self.prev_position + (self.entity.position - self.prev_position) * alpha
    }

    //? On the hook or thrown by it: nothing she passes is ground to her.
    pub fn hangs_or_flies(&self) -> bool {
        matches!(
            self.state,
            PlayerState::GrapplePull
                | PlayerState::GrappleSlingshot
                | PlayerState::ChainHang
                | PlayerState::Swing
        )
    }

    //? What she stood on was moving: she has its speed as well as her own. It never takes
    //? from the height of her jump.
    pub fn thrown_by(&mut self, v: Vec2) {
        self.entity.velocity += Vec2::new(v.x, v.y.min(0.0));
        self.carry = self.entity.velocity.x.abs();
    }

    //? Flung into the air by what she stood on, whatever she was doing.
    pub fn thrown_off(&mut self, v: Vec2) {
        self.entity.combat = crate::combat::CombatState::default();
        entity::despawn_hitbox(&mut self.entity);
        self.entity.velocity = v;
        self.entity.is_grounded = false;
        self.carry = v.x.abs();
        self.launched = true;
        self.coyote_usable = false;
        self.has_air_dashed = false;
        self.state = PlayerState::Jump;
    }

    //? Carried by what she stands on: drawn from where she was before it moved.
    pub fn came_from(&mut self, p: Vec2) {
        self.prev_position = p;
    }

    pub fn shift_prev_position_y(&mut self, dy: f32) {
        self.prev_position.y += dy;
    }

    pub fn clamp_to_bounds(&mut self, min_x: f32, max_x: f32) {
        let half_width = self.collision_aabb().size.x / 2.0;
        self.entity.position.x = self
            .entity
            .position
            .x
            .clamp(min_x + half_width, max_x - half_width);
    }

    //? Find the bottom Y of the grabbed wall column (the lowest tile on the side the
    //? player is touching). Scans ALL X-adjacent tiles, not just ones that overlap
    //? the player's current AABB. So a 24 px tall player sliding down 16 px tiles
    //? always gets the true floor of the column, never an intermediate tile boundary.
    fn find_grabbed_wall_bottom(&self, wall_aabbs: &[AABB]) -> Option<f32> {
        let pb = self.entity.pushbox();
        let pb_min = pb.min();
        let pb_max = pb.max();

        let mut furthest_bottom: Option<f32> = None;

        for wall in wall_aabbs {
            let w_min = wall.min();
            let w_max = wall.max();

            let dist_left = (pb_min.x - w_max.x).abs();
            let dist_right = (pb_max.x - w_min.x).abs();

            let on_left_side = self.entity.touching_wall_left && dist_left < 2.0;
            let on_right_side = self.entity.touching_wall_right && dist_right < 2.0;

            if on_left_side || on_right_side {
                furthest_bottom = Some(match furthest_bottom {
                    Some(cur) => cur.max(w_max.y),
                    None => w_max.y,
                });
            }
        }

        furthest_bottom
    }

    //? Clear wall flags that came from non-Wall platforms (floor edges, crate sides).
    //? Only Wall-type platforms should trigger wall-grab/wall-slide.
    fn filter_wall_contacts(&mut self, wall_aabbs: &[AABB]) {
        let pb = self.entity.pushbox();
        let pb_left = pb.center.x - pb.size.x / 2.0;
        let pb_right = pb.center.x + pb.size.x / 2.0;
        let pb_top = pb.center.y - pb.size.y / 2.0;
        let pb_bottom = pb.center.y + pb.size.y / 2.0;

        let mut confirmed_left = false;
        let mut confirmed_right = false;

        for wall in wall_aabbs {
            let w_left = wall.center.x - wall.size.x / 2.0;
            let w_right = wall.center.x + wall.size.x / 2.0;
            let w_top = wall.center.y - wall.size.y / 2.0;
            let w_bottom = wall.center.y + wall.size.y / 2.0;

            //* Must have vertical overlap
            if pb_top >= w_bottom || pb_bottom <= w_top {
                continue;
            }

            if (pb_left - w_right).abs() < 2.0 {
                confirmed_left = true;
            }
            if (pb_right - w_left).abs() < 2.0 {
                confirmed_right = true;
            }
        }

        //? Clear flags that MTV set from non-Wall surfaces
        if self.entity.touching_wall_left && !confirmed_left {
            self.entity.touching_wall_left = false;
        }
        if self.entity.touching_wall_right && !confirmed_right {
            self.entity.touching_wall_right = false;
        }
        if confirmed_left {
            self.entity.touching_wall_left = true;
        }
        if confirmed_right {
            self.entity.touching_wall_right = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //? Starting a floor without touching jump: she lands and stays down.
    #[test]
    fn she_does_not_jump_by_herself_when_play_begins() {
        let floor = AABB::new(Vec2::new(100.0, 208.0), Vec2::new(400.0, 16.0));
        let mut p = Player::new(Vec2::new(100.0, 176.0));
        let config = PhysicsConfig::default();
        for tick in 1..60 {
            p.fixed_update(1.0 / 60.0, tick, 60, &[floor], &[], &[], &config);
            assert!(p.velocity().y >= 0.0, "jumped at tick {tick}");
        }
        assert!(p.is_grounded());
    }

    #[test]
    fn a_strike_from_the_rope_bites_and_keeps_her_on_it() {
        let config = PhysicsConfig::default();
        let (mut p, _) = swing(30, 1.0, 30);
        p.frame_input.grapple_held = true;
        p.combat_snapshot.attack_pressed = true;
        let mut out = 0;
        for tick in 31..70 {
            p.fixed_update(1.0 / 60.0, tick, 60, &[], &[], &[], &config);
            assert_eq!(p.state, PlayerState::Swing, "fell at {tick}");
            out += usize::from(p.entity.hitbox_volume.is_some());
        }
        assert!(out >= 3, "the blade was out for {out} ticks");
        assert!(p.entity.combat.is_idle() && p.entity.hitbox_volume.is_none());
    }

    #[test]
    fn a_parry_on_the_rope_keeps_her_on_it() {
        let config = PhysicsConfig::default();
        let (mut p, _) = swing(30, 1.0, 30);
        assert_eq!(p.state, PlayerState::Swing);
        p.frame_input.grapple_held = true;
        p.combat_snapshot.block_pressed = true;
        let mut up = 0;
        for tick in 31..80 {
            p.fixed_update(1.0 / 60.0, tick, 60, &[], &[], &[], &config);
            assert_eq!(p.state, PlayerState::Swing, "fell at {tick}");
            let guard = p.entity.combat.current_move == Some(MoveId::Parry)
                && p.entity.combat.phase == CombatPhase::Active;
            up += usize::from(guard);
        }
        //* The same press on the ground.
        let floor = AABB::new(Vec2::new(0.0, 100.0), Vec2::new(400.0, 20.0));
        let mut q = Player::new(Vec2::new(0.0, 77.0));
        let mut ground = 0;
        for tick in 1..60 {
            q.combat_snapshot.block_pressed = tick == 20;
            q.fixed_update(1.0 / 60.0, tick, 60, &[floor], &[], &[], &config);
            let guard = q.entity.combat.current_move == Some(MoveId::Parry)
                && q.entity.combat.phase == CombatPhase::Active;
            ground += usize::from(guard);
        }
        println!("guard up: rope {up}, ground {ground}");
        assert_eq!(up, ground, "the guard is as long as on the ground");
        assert!(p.entity.combat.is_idle());
    }

    //? She throws the hook in the air at an anchor up and to her right and keeps hold.
    fn swing(hold: u64, stick: f32, ticks: u64) -> (Player, Vec<Vec2>) {
        let config = PhysicsConfig::default();
        let anchor = Vec2::new(70.0, -70.0);
        let mut p = Player::new(Vec2::ZERO);
        p.abilities = Abilities::ALL;
        p.state = PlayerState::Jump;
        p.entity.velocity = Vec2::new(300.0, 0.0);
        p.grapple_target = Some(anchor);
        p.combat_snapshot.grapple_pressed = true;
        let mut path = Vec::new();
        for tick in 1..=ticks {
            p.frame_input.grapple_held = tick <= hold;
            p.frame_input.move_x = stick;
            p.fixed_update(1.0 / 60.0, tick, 60, &[], &[], &[], &config);
            path.push(p.position() - anchor);
        }
        (p, path)
    }

    #[test]
    fn a_tap_pulls_and_a_hold_swings() {
        let (p, _) = swing(3, 0.0, 60);
        assert!(p.rope == 0.0 && p.state != PlayerState::Swing);
        let (p, path) = swing(400, 0.0, 400);
        assert_eq!(p.state, PlayerState::Swing);
        let taut = &path[SWING_HOLD_TICKS as usize + 2..];
        //* The chain never stretches, and she crosses to the far side and back.
        assert!(taut.iter().all(|d| d.length() <= p.rope + 1.5));
        assert!(taut.iter().any(|d| d.x > 40.0) && taut.iter().any(|d| d.x < -20.0));
    }

    #[test]
    fn pushing_with_the_swing_builds_it_and_letting_go_keeps_the_speed() {
        let widest = |stick| {
            let (_, path) = swing(400, stick, 400);
            path[300..].iter().fold(0.0f32, |m, d| m.max(d.x))
        };
        assert!(widest(1.0) > widest(0.0));
        //? Let go as she comes up on the far side: faster than a run, upward, for a while.
        let best = (20..80u64)
            .map(|hold| {
                let (p, _) = swing(hold, 1.0, hold + 8);
                (p.velocity().x, p.state)
            })
            .filter(|(_, s)| matches!(s, PlayerState::Jump | PlayerState::Fall))
            .fold(0.0f32, |m, (x, _)| m.max(x));
        assert!(best > MAX_SPEED * 1.2, "thrown at {best}");
    }

    //? She swings from a real bell on a chain of `chain` px, pushing with every pass. The
    //? widest she gets to either side in each second.
    fn pump(chain: f32, pushing: bool) -> Vec<f32> {
        use crate::anchor_bell::AnchorBell;
        let config = PhysicsConfig::default();
        let mut bell = AnchorBell::new(Vec2::new(40.0, -60.0), -60.0 - chain);
        let mut p = Player::new(Vec2::ZERO);
        p.abilities = Abilities::ALL;
        p.state = PlayerState::Jump;
        p.entity.velocity = Vec2::new(200.0, 0.0);
        p.grapple_target = Some(bell.hold());
        p.combat_snapshot.grapple_pressed = true;
        let mut widest = vec![0.0f32; 8];
        for tick in 1..=480u64 {
            if tick > 1 {
                p.follow_hook(bell.hold());
            }
            p.frame_input.grapple_held = true;
            p.frame_input.move_x = if pushing {
                p.velocity().x.signum()
            } else {
                0.0
            };
            p.fixed_update(1.0 / 60.0, tick, 60, &[], &[], &[], &config);
            bell.knock(p.tug);
            bell.step(1.0 / 60.0, 0.0, Some(p.position() - bell.lip()));
            let out = (p.position().x - bell.hold().x).abs();
            let second = (tick as usize - 1) / 60;
            widest[second] = widest[second].max(out);
        }
        widest
    }

    #[test]
    fn pumping_a_hanging_bell_builds_the_swing() {
        for chain in [40.0, 120.0, 350.0] {
            let (still, pushed) = (pump(chain, false), pump(chain, true));
            assert!(pushed[5] > still[1] * 1.4 && pushed[5] > 55.0);
        }
    }

    //? Crosses a gap the way a person does, on the real physics and the real level: runs off
    //? the edge, takes the bells in `order`, pumps, lets go on the rise, dashes if she has to.
    //? `lift` is how steep the rise must be before she lets go. True if she lands beyond `far`.
    pub(crate) fn cross(
        level: &crate::level::Level,
        from: Vec2,
        edge: f32,
        order: &[usize],
        far: f32,
        lift: f32,
    ) -> bool {
        use crate::rigging::Rigging;
        let config = PhysicsConfig::default();
        let way = (far - from.x).signum();
        let mut p = Player::new(from);
        p.abilities = Abilities::ALL;
        p.entity.facing_right = way > 0.0;
        let mut rig = Rigging::default();
        rig.place(level);
        let (mut next, mut held) = (0, 0);
        for tick in 1..=900u64 {
            let on = matches!(p.state, PlayerState::GrapplePull | PlayerState::Swing);
            let pos = p.position();
            if on {
                p.follow_hook(rig.bells[order[next]].hold());
            }
            p.frame_input = FrameInput::default();
            p.frame_input.move_x = way;
            let to_edge = (edge - pos.x) * way;
            p.jump_to_consume = p.is_grounded() && (-8.0..14.0).contains(&to_edge);
            let high = rig.bells[order[0]].hold().y < from.y - 48.0;
            p.frame_input.jump_held = !p.is_grounded() && next == 0 && high;
            if on {
                held += 1;
                p.frame_input.grapple_held = true;
                p.frame_input.move_x = p.velocity().x.signum();
                let v = p.velocity();
                let past = (pos.x - rig.bells[order[next]].hold().x) * way > 24.0;
                if held > 12 && past && v.x * way > 120.0 && v.y < -lift {
                    p.frame_input.grapple_held = false;
                    next += 1;
                }
            } else if !p.is_grounded() && next < order.len() {
                let hold = rig.bells[order[next]].hold();
                //* Near its height: from far above it she would only drop.
                let level_with = hold.y - pos.y < 36.0;
                if level_with
                    && (hold - pos).length() < GRAPPLE_DETECT_RANGE
                    && p.grapple_charges.ready > 0
                {
                    p.grapple_target = Some(hold);
                    p.grapple_bell = Some(order[next]);
                    p.combat_snapshot.grapple_pressed = true;
                    p.frame_input.grapple_held = true;
                    held = 0;
                }
            } else if !p.is_grounded() && next == order.len() && p.velocity().y > 120.0 {
                p.combat_snapshot.dash_pressed = true;
            }
            if (pos.x - far) * way > 0.0 && p.is_grounded() {
                return true;
            }
            if pos.y > level.death_y_threshold || level.burns(&p.entity.hurtbox()) {
                return false;
            }
            p.fixed_update(
                1.0 / 60.0,
                tick,
                60,
                level.solid_aabbs(),
                level.one_way_aabbs(),
                level.wall_aabbs(),
                &config,
            );
            let on = matches!(p.state, PlayerState::GrapplePull | PlayerState::Swing);
            let held = on.then(|| (order[next], p.tug, p.position() - Vec2::new(0.0, 8.0)));
            rig.step(level, 1.0 / 60.0, tick as f32 / 60.0, held, None);
        }
        false
    }

    //? A crossing is fair if it works for a good stretch of ways to let go.
    pub(crate) fn ways_across(
        level: &crate::level::Level,
        from: Vec2,
        edge: f32,
        order: &[usize],
        far: f32,
    ) -> usize {
        (4..40)
            .filter(|l| cross(level, from, edge, order, far, *l as f32 * 12.0))
            .count()
    }

    #[test]
    fn the_counterweights_can_be_crossed() {
        let dev = include_str!("../assets/levels/dev.ldtk");
        let source = crate::ldtk::read_level(dev, Some("Test_Hammers")).unwrap();
        let mut level = crate::level::Level::load(640.0, 360.0, 0);
        level.reload_from_ldtk(source, 360.0);
        let from = Vec2::new(61.0 * 16.0, level.bell_floors[2] - 12.5);
        let ways = ways_across(&level, from, 67.0 * 16.0, &[0, 1], 99.0 * 16.0);
        println!("{ways} of 36 ways across");
        assert!(ways >= 6, "only {ways} of 36 ways across");
    }

    //? Every crossing on floor 3, from the shrine before it.
    #[test]
    fn every_gap_in_the_shafts_can_be_crossed() {
        let level = crate::level::Level::load(640.0, 360.0, 2);
        assert_eq!(level.floor, Some(2));
        let singles = level.grapple_nodes.len();
        let from = |x: f32, floor: f32| Vec2::new(x * 16.0, level.top + floor * 16.0 - 12.5);
        let gaps: [(&str, Vec2, f32, &[usize], f32); 4] = [
            ("the first bell", from(99.0, 22.0), 95.0, &[0], 79.5),
            (
                "the counterweights",
                from(10.0, 66.0),
                15.0,
                &[singles, singles + 1],
                39.5,
            ),
            ("the Rigger's bells", from(46.0, 66.0), 53.0, &[1, 2], 81.5),
            (
                "the second counterweights",
                from(103.0, 96.0),
                98.0,
                &[singles + 3, singles + 2],
                73.5,
            ),
        ];
        for (name, start, edge, order, far) in gaps {
            let ways = ways_across(&level, start, edge * 16.0, order, far * 16.0);
            println!("{name}: {ways} of 36 ways across");
            assert!(ways >= 5, "{name}: only {ways} ways across");
        }
    }

    //? Runs off `edge` toward `far` and comes down on each of `bells` in turn. `over` is how far
    //? above a bell's middle she strikes. True if she lands at `far` having struck them all.
    fn cross_on_bells(
        level: &crate::level::Level,
        bells: &[Vec2],
        floor: f32,
        (edge, far): (f32, f32),
        over: f32,
    ) -> bool {
        let config = PhysicsConfig::default();
        let way = (far - edge).signum();
        let mut p = Player::new(Vec2::new(edge - way * 64.0, floor - 12.5));
        p.abilities = Abilities::ALL;
        let mut next = 0;
        for tick in 1..900u64 {
            let pos = p.position();
            if p.is_grounded() && (pos.x - far) * way > 0.0 {
                return next == bells.len();
            }
            if level.burns(&p.entity.hurtbox()) {
                return false;
            }
            p.frame_input = FrameInput::default();
            p.frame_input.move_x = way;
            let left = (edge - pos.x) * way;
            p.jump_to_consume = p.is_grounded() && (0.0..14.0).contains(&left);
            p.frame_input.jump_held = true;
            if let Some(bell) = bells.get(next) {
                let off = bell.x - pos.x;
                if !p.is_grounded() {
                    p.frame_input.move_x = (off / 12.0).clamp(-1.0, 1.0);
                }
                p.frame_input.move_y = 1.0;
                p.combat_snapshot.attack_pressed = p.velocity().y > 0.0
                    && bell.y - pos.y < over
                    && p.state != PlayerState::AttackDown;
                let blade = p.entity.hitbox_volume.as_ref().filter(|v| v.active);
                let body = AABB::new(*bell, Vec2::splat(26.0));
                if p.state == PlayerState::AttackDown
                    && pos.y < bell.y - 6.0
                    && blade.is_some_and(|v| v.world_aabb(pos, true).check_collision(&body))
                {
                    p.bounce();
                    next += 1;
                }
            }
            p.fixed_update(
                1.0 / 60.0,
                tick,
                60,
                level.solid_aabbs(),
                level.one_way_aabbs(),
                level.wall_aabbs(),
                &config,
            );
        }
        false
    }

    fn ways_on_bells(
        level: &crate::level::Level,
        bells: &[Vec2],
        floor: f32,
        ends: (f32, f32),
    ) -> usize {
        (30..110)
            .step_by(4)
            .filter(|o| cross_on_bells(level, bells, floor, ends, *o as f32))
            .count()
    }

    //? Floor 4, as a person goes through it: the ledge over the first bell, the pits, the four
    //? bells, the vent.
    #[test]
    fn the_furnaces_can_be_crossed() {
        let level = crate::level::Level::load(640.0, 360.0, 3);
        assert_eq!(level.floor, Some(3));
        let y = |row: f32| level.top + row * 16.0;
        let bells: Vec<Vec2> = level.grapple_nodes.iter().map(|n| n.position).collect();
        let ways = ways_on_bells(&level, &bells[1..5], y(62.0), (84.0 * 16.0, 50.0 * 16.0));
        println!("four bells: {ways} of 20");
        assert!((5..20).contains(&ways));

        let config = PhysicsConfig::default();
        //* Jump at the edge, dash `wait` ticks later. Where she comes down, and how far below.
        let leap = |from: Vec2, edge: f32, way: f32, dash: Option<u64>| {
            let mut p = Player::new(from);
            p.abilities = Abilities::ALL;
            p.entity.facing_right = way > 0.0;
            let mut jumped = None;
            for tick in 1..400u64 {
                let pos = p.position();
                if jumped.is_some_and(|t| tick > t + 3) && p.is_grounded() {
                    return Some(pos);
                }
                p.frame_input = FrameInput::default();
                p.frame_input.move_x = way;
                p.frame_input.jump_held = true;
                let left = (edge - pos.x) * way;
                p.jump_to_consume =
                    jumped.is_none() && p.is_grounded() && (0.0..8.0).contains(&left);
                if p.jump_to_consume {
                    jumped = Some(tick);
                }
                p.combat_snapshot.dash_pressed =
                    dash.is_some_and(|d| jumped.is_some_and(|t| tick == t + d));
                p.fixed_update(
                    1.0 / 60.0,
                    tick,
                    60,
                    level.solid_aabbs(),
                    level.one_way_aabbs(),
                    level.wall_aabbs(),
                    &config,
                );
            }
            None
        };
        for (name, from, edge, far, floor) in [
            ("first ladle", 45.0, 49.0, 62.0, 24.0),
            ("second ladle", 64.0, 69.0, 82.0, 23.0),
            ("the standing pit", 92.0, 96.0, 110.0, 24.0),
            ("third ladle", 10.0, 14.0, 27.0, 86.0),
            ("fourth ladle", 29.0, 34.0, 47.0, 85.0),
        ] {
            let start = Vec2::new(from * 16.0, y(floor) - 12.5);
            let over = |dash| {
                leap(start, edge * 16.0, 1.0, dash)
                    .is_some_and(|p| p.x > far * 16.0 - 4.0 && p.y < y(floor + 1.5))
            };
            let ways = (6..36).filter(|d| over(Some(*d))).count();
            println!("{name}: {ways} of 30 dashes, plain jump {}", over(None));
            assert!(ways >= 6, "{name}: {ways}");
        }
    }

    #[test]
    fn she_can_cross_on_bells_by_striking_down() {
        let dev = include_str!("../assets/levels/dev.ldtk");
        let source = crate::ldtk::read_level(dev, Some("Test_Strike")).unwrap();
        let mut level = crate::level::Level::load(640.0, 360.0, 0);
        level.reload_from_ldtk(source, 360.0);
        let bells: Vec<Vec2> = level.grapple_nodes.iter().map(|n| n.position).collect();
        let ends = (36.0 * 16.0, 70.0 * 16.0);
        let ways = ways_on_bells(&level, &bells, level.bell_floors[0], ends);
        println!("{ways} of 20 heights to strike from");
        //* Not for free: too early or too late and she is in the metal.
        assert!((5..20).contains(&ways), "{ways}");
    }

    //? Running into a wall and jumping takes her up it, not nowhere.
    #[test]
    fn a_jump_pressed_against_a_wall_still_goes_up() {
        let floor = AABB::new(Vec2::new(0.0, 60.0), Vec2::new(4000.0, 96.0));
        let wall = AABB::new(Vec2::new(-60.0, -20.0), Vec2::new(64.0, 64.0));
        let config = PhysicsConfig::default();
        for grabbable in [false, true] {
            for wait in 20..40u64 {
                let walls = if grabbable { vec![wall] } else { vec![] };
                let mut p = Player::new(Vec2::new(0.0, 0.0));
                let mut top = 0.0f32;
                let mut from = 0.0;
                for tick in 1..wait + 30 {
                    p.frame_input.move_x = -1.0;
                    p.frame_input.jump_held = tick >= wait;
                    p.jump_to_consume = tick == wait;
                    if tick == wait {
                        from = p.position().y;
                        assert!(p.is_grounded() && p.position().x < -20.0);
                    }
                    let solids = [floor, wall];
                    p.fixed_update(1.0 / 60.0, tick, 60, &solids, &[], &walls, &config);
                    if tick >= wait {
                        top = top.max(from - p.position().y);
                    }
                }
                assert!(top > 60.0, "{grabbable}, {wait}: only {top} px");
            }
        }
    }

    #[test]
    fn steam_takes_her_up_gently() {
        let config = PhysicsConfig::default();
        let floor = AABB::new(Vec2::new(0.0, 60.0), Vec2::new(4000.0, 96.0));
        let mut p = Player::new(Vec2::new(0.0, 0.0));
        p.fixed_update(1.0 / 60.0, 1, 60, &[floor], &[], &[], &config);
        let from = p.position().y;
        p.entity.velocity.x = 300.0;
        p.lift();
        let (mut top, mut last, mut jerk) = (0.0f32, 0.0f32, 0.0f32);
        for tick in 2..80u64 {
            p.frame_input.move_x = 1.0;
            p.fixed_update(1.0 / 60.0, tick, 60, &[floor], &[], &[], &config);
            let vy = p.velocity().y;
            if vy < 0.0 {
                jerk = jerk.max((vy - last).abs());
            }
            last = vy;
            top = top.max(from - p.position().y);
            if p.is_grounded() {
                assert!(tick > 60, "down again at {tick}");
                break;
            }
        }
        assert!((180.0..210.0).contains(&top), "{top}");
        //* Never a kick, where a jump's is 600.
        assert!(jerk < 40.0, "{jerk}");
    }

    //? Hooked from anywhere in reach over the pit and held, she hangs clear of the metal.
    #[test]
    fn hanging_from_the_pits_bells_is_safe() {
        let dev = include_str!("../assets/levels/dev.ldtk");
        let source = crate::ldtk::read_level(dev, Some("Test_Strike")).unwrap();
        let mut level = crate::level::Level::load(640.0, 360.0, 0);
        level.reload_from_ldtk(source, 360.0);
        let config = PhysicsConfig::default();
        for bell in 0..level.grapple_nodes.len() {
            for (dx, dy) in [
                (-125.0, -20.0),
                (-90.0, -90.0),
                (-60.0, 20.0),
                (0.0, -120.0),
            ] {
                for down in [0.0, 1.0] {
                    let mut rig = crate::rigging::Rigging::default();
                    rig.place(&level);
                    let hold = rig.bells[bell].hold();
                    let from = hold + Vec2::new(dx, dy);
                    if from.x < 36.5 * 16.0 && from.y > level.bell_floors[0] - 13.0 {
                        continue;
                    }
                    let mut p = Player::new(from);
                    p.abilities = Abilities::ALL;
                    p.entity.velocity = Vec2::new(150.0, 300.0);
                    let mut swung = false;
                    for tick in 1..=400u64 {
                        p.frame_input = FrameInput::default();
                        p.frame_input.grapple_held = true;
                        p.frame_input.move_y = down;
                        if tick == 1 {
                            p.grapple_target = Some(hold);
                            p.grapple_bell = Some(bell);
                            p.combat_snapshot.grapple_pressed = true;
                        }
                        let on = matches!(p.state, PlayerState::GrapplePull | PlayerState::Swing);
                        if on {
                            p.follow_hook(rig.bells[bell].hold());
                        }
                        p.fixed_update(
                            1.0 / 60.0,
                            tick,
                            60,
                            level.solid_aabbs(),
                            level.one_way_aabbs(),
                            level.wall_aabbs(),
                            &config,
                        );
                        swung |= p.state == PlayerState::Swing;
                        let burnt = level.burns(&p.entity.hurtbox());
                        assert!(
                            !burnt,
                            "bell {bell} from {dx},{dy} down {down}, tick {tick}"
                        );
                        let on = matches!(p.state, PlayerState::GrapplePull | PlayerState::Swing);
                        let hands = p.position() - Vec2::new(0.0, 8.0);
                        rig.step(
                            &level,
                            1.0 / 60.0,
                            0.0,
                            on.then_some((bell, p.tug, hands)),
                            None,
                        );
                    }
                    assert!(swung, "bell {bell} from {dx},{dy}: never swung");
                }
            }
        }
    }

    #[test]
    fn a_bounce_is_the_same_whether_or_not_jump_is_held() {
        let config = PhysicsConfig::default();
        let height = |held: bool| {
            let mut p = Player::new(Vec2::new(0.0, 0.0));
            p.entity.velocity.y = 400.0;
            p.has_air_dashed = true;
            p.dash_charge.spend();
            p.bounce();
            assert!(p.can_dash(), "her dash comes back with it");
            let mut top = 0.0f32;
            for tick in 1..60u64 {
                p.frame_input.jump_held = held;
                p.fixed_update(1.0 / 60.0, tick, 60, &[], &[], &[], &config);
                top = top.min(p.position().y);
            }
            -top
        };
        assert!((height(true) - height(false)).abs() < 0.01);
        assert!((70.0..90.0).contains(&height(true)), "{}", height(true));
    }

    #[test]
    fn pushing_away_from_a_wall_lets_go_of_it_once() {
        let wall = AABB::new(Vec2::new(-20.0, 0.0), Vec2::new(32.0, 2000.0));
        let config = PhysicsConfig::default();
        let mut p = Player::new(Vec2::new(0.5, 0.0));
        let mut grabs = 0;
        for tick in 1..=120u64 {
            p.frame_input.move_x = if tick < 30 { -1.0 } else { 1.0 };
            p.fixed_update(1.0 / 60.0, tick, 60, &[wall], &[], &[wall], &config);
            let grabbed = |e: &AudioEvent| *e == AudioEvent::WallGrab;
            grabs += p.pending_audio.drain(..).filter(|e| grabbed(e)).count();
        }
        assert_eq!(grabs, 1);
        assert!(p.position().x > 60.0, "still at {}", p.position());
    }

    //? Goes right off a ledge whose side is a wall, from `start_x` with the stick at `stick`,
    //? and presses jump `late` ticks after leaving it. True if she jumps.
    fn late_jump(start_x: f32, stick: f32, late: u64, dash: bool) -> bool {
        let ledge = AABB::new(Vec2::new(100.0, 300.0), Vec2::new(200.0, 200.0));
        let config = PhysicsConfig::default();
        let mut p = Player::new(Vec2::new(start_x, 188.0));
        let mut left = None;
        for tick in 1..200 {
            //* Settle first, then run.
            p.frame_input.move_x = if tick > 10 { stick } else { 0.0 };
            p.combat_snapshot.dash_pressed = dash && p.position().x > 185.0 && left.is_none();
            if left.is_some_and(|t| tick == t + late) {
                p.frame_input.jump_held = true;
                p.jump_to_consume = true;
                p.tick_jump_was_pressed = Some(tick - 1);
            }
            p.fixed_update(1.0 / 60.0, tick, 60, &[ledge], &[], &[ledge], &config);
            //* A full jump: one off the wall's side is weaker (448).
            if p.velocity().y < -500.0 {
                return true;
            }
            if left.is_none() && tick > 10 && !p.is_grounded() && p.state != PlayerState::Dash {
                left = Some(tick);
            }
        }
        false
    }

    //? At a run she clears an edge by 0 to 5 px, depending on where she set off from.
    #[test]
    fn a_jump_just_after_the_edge_still_counts() {
        for step in 0..10 {
            let x = 120.0 + step as f32 * 0.5;
            for late in 1..=COYOTE_TICKS as u64 {
                for stick in [0.2, 0.4, 1.0] {
                    assert!(
                        late_jump(x, stick, late, false),
                        "{x}, {stick}, {late} late"
                    );
                }
                assert!(
                    late_jump(x, 1.0, late, true),
                    "dashing from {x}, {late} late"
                );
            }
            assert!(!late_jump(x, 1.0, COYOTE_TICKS as u64 + 2, false));
        }
    }

    #[test]
    fn throws_come_back_one_at_a_time() {
        let mut c = Charges::new(3, 10);
        for _ in 0..3 {
            c.spend();
            c.tick();
        }
        assert_eq!(c.ready, 0);
        let mut back = Vec::new();
        for tick in 4..60 {
            let before = c.ready;
            c.tick();
            if c.ready > before {
                back.push(tick);
            }
        }
        //* Spending more while one is coming back does not set it back.
        assert_eq!(back, [10, 20, 30]);
        assert_eq!(c.progress(), 1.0);
    }

    #[test]
    fn one_dash_in_the_air_until_she_lands() {
        let floor = AABB::new(Vec2::new(500.0, 208.0), Vec2::new(1000.0, 16.0));
        let config = PhysicsConfig::default();
        let mut p = Player::new(Vec2::new(100.0, 188.0));
        let mut dashes = 0;
        for tick in 1..60 {
            p.frame_input.jump_held = true;
            p.jump_to_consume = tick == 10;
            p.combat_snapshot.dash_pressed = tick > 14;
            let before = p.state;
            p.fixed_update(1.0 / 60.0, tick, 60, &[floor], &[], &[], &config);
            if tick > 14 && p.is_grounded() {
                break;
            }
            dashes += (p.state == PlayerState::AirDash && before != p.state) as u32;
        }
        assert_eq!(dashes, 1);
    }

    //? How far up between two walls she gets in five seconds by somebody who presses jump
    //? `after` ticks after touching a wall, for `held` ticks, and pushes toward the other wall
    //? `lead` ticks before that.
    fn climb(held: u64, after: u64, lead: u64) -> f32 {
        let gap = 64.0;
        let wall = |x: f32| AABB::new(Vec2::new(x, 0.0), Vec2::new(48.0, 4000.0));
        let walls = [wall(-24.0), wall(gap + 24.0)];
        let floor = AABB::new(Vec2::new(0.0, 508.0), Vec2::new(2000.0, 16.0));
        let solid = [walls[0], walls[1], floor];
        let config = PhysicsConfig::default();
        let mut p = Player::new(Vec2::new(gap / 2.0, 480.0));
        let (mut way, mut pressed, mut top) = (1.0, 10, 480.0f32);
        let mut touched = None;
        for tick in 1..=300 {
            let on = if way > 0.0 {
                p.entity.touching_wall_right
            } else {
                p.entity.touching_wall_left
            };
            if tick > 12 && touched.is_none() && on {
                touched = Some(tick);
            }
            if let Some(t) = touched {
                if tick == t + after - lead {
                    way = -way;
                }
                if tick == t + after {
                    pressed = tick;
                    touched = None;
                }
            }
            if tick == pressed {
                p.jump_to_consume = true;
                p.tick_jump_was_pressed = Some(tick - 1);
            }
            p.frame_input.move_x = way;
            p.frame_input.jump_held = (pressed..pressed + held).contains(&tick);
            p.fixed_update(1.0 / 60.0, tick, 60, &solid, &[], &walls, &config);
            top = top.min(p.position().y);
        }
        480.0 - top
    }

    #[test]
    fn two_walls_are_climbed_however_the_jumps_are_pressed() {
        for after in [0, 4, 10, 15] {
            for lead in [0, 3, 6, 10] {
                for held in [3, 8, 20] {
                    if lead > after {
                        continue;
                    }
                    let up = climb(held, after, lead);
                    println!("CLIMB after={after} lead={lead} held={held}: {up}");
                    assert!(up > 320.0, "after {after}, lead {lead}, held {held}: {up}");
                }
            }
        }
    }
}
