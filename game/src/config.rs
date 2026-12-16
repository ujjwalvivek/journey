/**--------------------------------------------------------------------------------
 *!  Physics and game feel configuration constants.
 *?  Centralized tuning for player physics, combat timing, and impact feel params.
 *?  Constants used across modules via wildcard import
 *?  (`use config::*`) for easy access and maintainability.
 *--------------------------------------------------------------------------------**/
//* All spatial values are in pixels/sec. Timing values are in fixed ticks (60Hz base rate).
pub const PIXELS_PER_UNIT: f32 = 16.0;

//? The simulation runs at one fixed rate on every platform (ADR D-004). Parry windows,
//? hitstop and the beat are all counted in these ticks.
pub const SIM_HZ: u32 = 60;

//? Tempo until floors set their own. A 16th note must be a whole number of ticks (beat.rs).
pub const DEFAULT_BPM: u32 = 100;

//? 6 ticks at 60Hz → 3 ticks at 30Hz (same 100ms wall-clock duration).
pub fn scale_ticks(base: u16, tick_rate: u32) -> u16 {
    const BASE: u32 = 60;
    if tick_rate == BASE {
        return base;
    }
    ((base as u32 * tick_rate + BASE / 2) / BASE).max(1) as u16
}

//* Dash parameters.
pub const DASH_SPEED: f32 = 50.0 * PIXELS_PER_UNIT;
pub const DASH_DURATION_TICKS: u16 = 8;
//? From the start of the dash: one second, so one dodge to a blow, not a string of them.
pub const DASH_COOLDOWN_TICKS: u16 = 60;
//? A dash that ends inside a worker: how long she has to slide clear, and how far
//? a tick (as fast as the dash, so it looks like the dash carried on).
pub const PHASE_TICKS: u16 = 8;
pub const PHASE_SLIDE: f32 = DASH_SPEED / 60.0;

//* Jump parameters.
pub const GROUNDING_FORCE: f32 = 1.5 * PIXELS_PER_UNIT;
//? The spin after a blow goes through her, the cut back, how far that goes, and how long
//? after the spin it can still be had.
pub const THROUGH_TICKS: u16 = 16;
pub const CUT_TICKS: u16 = 12;
pub const CUT_FAR: f32 = 92.0;
pub const CUT_OPEN: u16 = 26;
//? When in its gathering the long note climbs.
pub const NOTE_STEPS: [f32; 7] = [0.0, 0.26, 0.47, 0.63, 0.76, 0.86, 0.94];
//? The long note: ticks to gather it, and how long she stands after letting it go.
pub const NOTE_GATHERS: u16 = 80;
pub const NOTE_AFTER: u16 = 16;
//? How far the hook goes for flung metal.
pub const SLING_RANGE: f32 = 12.0 * PIXELS_PER_UNIT;
pub const JUMP_POWER: f32 = 37.5 * PIXELS_PER_UNIT;
pub const MAX_FALL_SPEED: f32 = 40.0 * PIXELS_PER_UNIT;
pub const FALL_ACCELERATION: f32 = 110.0 * PIXELS_PER_UNIT;
pub const JUMP_END_EARLY_GRAVITY_MOD: f32 = 6.0;
//? How long after running off an edge a jump still counts (150 ms, 45 px at a run).
pub const COYOTE_TICKS: u16 = 9;
pub const JUMP_BUFFER_TICKS: u16 = 8;

//* Wall interaction parameters.
pub const WALL_GRAB_TIMEOUT_TICKS: u16 = 10;
pub const WALL_SLIDE_SPEED: f32 = 7.5 * PIXELS_PER_UNIT;
pub const WALL_JUMP_POWER_X: f32 = 22.0 * PIXELS_PER_UNIT;
pub const WALL_JUMP_POWER_Y: f32 = 28.0 * PIXELS_PER_UNIT;
pub const WALL_JUMP_LOCK_TICKS: u16 = 30;
pub const WALL_DETACH_GRACE_TICKS: u16 = 5;

//* Grapple parameters.
//? Throws held at once, and how long each takes to come back (one at a time). No crossing
//? may ask for more throws than this between two places to stand.
pub const GRAPPLE_CHARGES: u8 = 3;
pub const GRAPPLE_RECHARGE_TICKS: u16 = 120;
pub const GRAPPLE_PULL_SPEED: f32 = 25.0 * PIXELS_PER_UNIT;
pub const GRAPPLE_DETECT_RANGE: f32 = 9.0 * PIXELS_PER_UNIT;
//* A great bell's chain can be reached from the floor under it.
pub const GRAPPLE_CHAIN_RANGE: f32 = 14.0 * PIXELS_PER_UNIT;
pub const GRAPPLE_SLINGSHOT_FORCE: f32 = 37.5 * PIXELS_PER_UNIT;
pub const GRAPPLE_SLINGSHOT_TICKS: u16 = 6;
pub const GRAPPLE_BOUNCE_VELOCITY_X: f32 = 37.5 * PIXELS_PER_UNIT;
pub const GRAPPLE_BOUNCE_VELOCITY_Y: f32 = -15.625 * PIXELS_PER_UNIT;
//? How hard a pull drags the bell toward her, each tick (px/s).
pub const PULL_TUG: f32 = 22.0;
//* Swinging on the hook (held instead of tapped).
pub const SWING_HOLD_TICKS: u16 = 5;
pub const SWING_SHORTEST: f32 = 2.5 * PIXELS_PER_UNIT;
pub const SWING_CATCH: f32 = 5.0 * PIXELS_PER_UNIT;
pub const SWING_PAY_OUT: f32 = 150.0;
pub const SWING_HAUL: f32 = 170.0;
pub const SWING_HAUL_TO: f32 = 5.5 * PIXELS_PER_UNIT;
pub const SWING_LONGEST: f32 = 9.0 * PIXELS_PER_UNIT;
//? A share of falling gravity: the full weight makes the arc too quick to read.
pub const SWING_GRAVITY: f32 = 0.72;
pub const SWING_PUSH: f32 = 850.0;
pub const SWING_DRAG: f32 = 0.12;
pub const SWING_CLIMB: f32 = 110.0;
pub const SWING_FASTEST: f32 = 40.0 * PIXELS_PER_UNIT;
pub const FLING_BOOST: f32 = 1.08;
pub const FLING_LIFT: f32 = 170.0;
pub const FLING_DRAG: f32 = 90.0;
pub const FLING_BRAKE: f32 = 1500.0;

pub const KICK_OFF: engine::Vec2 = engine::Vec2::new(250.0, 470.0);
//? Off a staggered Bearer, straight up: about eleven cells, past a gallery a jump can't reach.
pub const BEARER_LAUNCH: f32 = 49.0 * PIXELS_PER_UNIT;
//? Off what she strikes from above: a little under five cells. A jump is six and a half.
pub const BOUNCE: f32 = 33.0 * PIXELS_PER_UNIT;
//? A steam vent: it takes her up gently and gathers speed for half a second, then lets go.
//? About twelve cells in all.
pub const STEAM_LIFT: f32 = 31.0 * PIXELS_PER_UNIT;
pub const STEAM_TICKS: u16 = 30;

//* Hitstop parameters.
pub const HITSTOP_PARRY_TICKS: u16 = 3;
pub const HITSTOP_KILL_TICKS: u16 = 5;
pub const VELOCITY_EPSILON: f32 = 2.0;

//* Player dimensions and offsets.
pub const PLAYER_WIDTH: f32 = 0.5 * PIXELS_PER_UNIT;
pub const PLAYER_HEIGHT: f32 = 1.5 * PIXELS_PER_UNIT;

//* Parrybox dimensions and offsets.
//* Centred on her: a parry catches blows from either side.
pub const PARRY_BOX_WIDTH: f32 = 1.125 * PIXELS_PER_UNIT;
pub const PARRY_BOX_HEIGHT: f32 = 2.0 * PIXELS_PER_UNIT;

//* Enemy dimensions and behavior parameters.
pub const ENEMY_WIDTH: f32 = 0.6 * PIXELS_PER_UNIT;
pub const ENEMY_HEIGHT: f32 = 2.0 * PIXELS_PER_UNIT;
pub const ENEMY_PATROL_SPEED: f32 = 2.5 * PIXELS_PER_UNIT;
pub const ENEMY_AGGRO_RANGE: f32 = 9.0 * PIXELS_PER_UNIT;
pub const ENEMY_MELEE_RANGE: f32 = 1.5 * PIXELS_PER_UNIT; //* Proximity trigger for melee punish
pub const KNOCKBACK_FORCE: f32 = 56.25 * PIXELS_PER_UNIT;
pub const ENEMY_STAGGER_TICKS: u16 = 90;
pub const ENEMY_AIM_TICKS: u16 = 20; //* Delay before firing (Grunt default)
pub const ENEMY_MELEE_WINDUP_TICKS: u16 = 10;
pub const ENEMY_LEDGE_SENSOR_SIZE: f32 = 4.0; //* 4×4 pixel sensor ahead of feet

//* Movement parameters.
pub const MAX_SPEED: f32 = 18.75 * PIXELS_PER_UNIT;
pub const MOVEMENT_SPEED: f32 = 18.75 * PIXELS_PER_UNIT;

//* Gravity and acceleration parameters.
pub const GRAVITY: f32 = 110.0 * PIXELS_PER_UNIT;
pub const ACCELERATION: f32 = 500.0 * PIXELS_PER_UNIT;
pub const GROUND_DECEL: f32 = 500.0 * PIXELS_PER_UNIT;
pub const AIR_DECEL: f32 = 40.0 * PIXELS_PER_UNIT;

//? Runtime-tunable physics configuration.
#[derive(Debug, Clone)]
pub struct PhysicsConfig {
    pub gravity: f32,
    pub max_fall_speed: f32,
    pub movement_speed: f32,
    pub max_speed: f32,
    pub acceleration: f32,
    pub ground_decel: f32,
    pub air_decel: f32,
    pub grounding_force: f32,
    pub jump_power: f32,
    pub jump_end_early_gravity_mod: f32,
    pub coyote_ticks: u16,
    pub jump_buffer_ticks: u16,
    pub dash_speed: f32,
    pub dash_duration_frames: u16,
    pub wall_slide_speed: f32,
    pub wall_jump_power_x: f32,
    pub wall_jump_power_y: f32,
    pub wall_grab_timeout_ticks: u16,
    pub wall_jump_lock_ticks: u16,
    pub grapple_pull_speed: f32,
    pub grapple_slingshot_force: f32,
    pub grapple_slingshot_ticks: u16,
    pub grapple_bounce_velocity_x: f32,
    pub grapple_bounce_velocity_y: f32,
    pub knockback: f32,
    pub enemy_patrol_speed: f32,
    pub enemy_aggro_range: f32,
    pub enemy_melee_range: f32,
    pub fall_acceleration: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            gravity: GRAVITY,
            max_fall_speed: MAX_FALL_SPEED,
            movement_speed: MOVEMENT_SPEED,
            max_speed: MAX_SPEED,
            acceleration: ACCELERATION,
            ground_decel: GROUND_DECEL,
            air_decel: AIR_DECEL,
            grounding_force: GROUNDING_FORCE,
            fall_acceleration: FALL_ACCELERATION,
            jump_power: JUMP_POWER,
            jump_end_early_gravity_mod: JUMP_END_EARLY_GRAVITY_MOD,
            coyote_ticks: COYOTE_TICKS,
            jump_buffer_ticks: JUMP_BUFFER_TICKS,
            dash_speed: DASH_SPEED,
            dash_duration_frames: DASH_DURATION_TICKS,
            wall_slide_speed: WALL_SLIDE_SPEED,
            wall_jump_power_x: WALL_JUMP_POWER_X,
            wall_jump_power_y: WALL_JUMP_POWER_Y,
            wall_grab_timeout_ticks: WALL_GRAB_TIMEOUT_TICKS,
            wall_jump_lock_ticks: WALL_JUMP_LOCK_TICKS,
            grapple_pull_speed: GRAPPLE_PULL_SPEED,
            grapple_slingshot_force: GRAPPLE_SLINGSHOT_FORCE,
            grapple_slingshot_ticks: GRAPPLE_SLINGSHOT_TICKS,
            grapple_bounce_velocity_x: GRAPPLE_BOUNCE_VELOCITY_X,
            grapple_bounce_velocity_y: GRAPPLE_BOUNCE_VELOCITY_Y,
            knockback: KNOCKBACK_FORCE,
            enemy_patrol_speed: ENEMY_PATROL_SPEED,
            enemy_aggro_range: ENEMY_AGGRO_RANGE,
            enemy_melee_range: ENEMY_MELEE_RANGE,
        }
    }
}
