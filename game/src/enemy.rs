/**--------------------------------------------------------------------------------
 *!  Enemy system for 1-hit-kill momentum platformer.
 *?  Enemies are traversal nodes that patrol their spawn platform, never falling off.
 *?  Three types (Grunt, Sniper, Ronin) share the same FSM but differ in behavior
 *?  via a data-driven EnemyConfig table.
 *?  Core mechanic: Shoot → Player Parries → Enemy Staggers → Player Grapples → Execute.
 *--------------------------------------------------------------------------------**/
use crate::beat::Beat;
use crate::combat::fsm::{self, CombatPhase};
use crate::combat::moves::{MoveDatabase, MoveId};
use crate::config::{self, *};
use crate::duel::Duel;
use crate::entity::{self, Entity};
use crate::input::JourneyAction;
use crate::projectile;
use crate::rigger::Hang;
use crate::surge::Kind;
use crate::wader::{self, Act, Wade};
use engine::{AABB, SpatialGrid, Vec2};

//? Returned by `fixed_update` when an enemy fires a projectile.
//? `lib.rs` processes this to call `projectiles.spawn()`.
pub struct ShootEvent {
    pub origin: Vec2,
    pub target: Vec2,
    pub speed: f32,
    pub color: [f32; 4],
}

//? Enemy types and their Visual and behavioral variant. Data-driven via [`EnemyConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyType {
    Grunt,
    Sniper,
    Ronin,
    //? Strike A Note's basic enemy (CAST.md): approaches, strikes on the beat.
    Ringer,
    //? One per floor (CAST.md): phrases of three strikes; answer a whole phrase to crack its bell.
    Warden,
    //? Ranged (CAST.md): lobs molten drops from a ladle; a drop sent back staggers it.
    Caster,
    //? Heavy (CAST.md): its bell is a shield. Open from behind, or once a whole phrase of
    //? three is answered.
    Bearer,
    //? On a chain (CAST.md): swings across at her, and is a moving anchor once stunned.
    Rigger,
    //? A lit furnace on its back (CAST.md): a sheet of fire along the floor that no parry
    //? answers. Too hot to strike until a blow from above has slammed its lid.
    Stoker,
    //? Breaks moulds with a rammer (duel.rs): its blow checks itself on the way down.
    Moulder,
}

//? How long a blow on the helm stuns. She is back down on it after 36.
const HELM_TICKS: u16 = 34;

//? Per-type tuning parameters. Mirrors the `MoveDatabase` pattern.
#[derive(Debug, Clone)]
pub struct EnemyConfig {
    pub patrol_speed: f32,
    pub aggro_range: f32,
    pub melee_range: f32,
    pub stagger_ticks: u16,
    pub aim_ticks: u16,
    pub accent_color: [f32; 4],
}

impl EnemyConfig {
    pub fn for_type(enemy_type: EnemyType) -> Self {
        match enemy_type {
            EnemyType::Grunt => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: ENEMY_AGGRO_RANGE,
                melee_range: ENEMY_MELEE_RANGE,
                stagger_ticks: ENEMY_STAGGER_TICKS,
                aim_ticks: ENEMY_AIM_TICKS,
                //* Yellow neon
                accent_color: [0.055, 0.055, 0.41, 1.0], //* #0e0e68
            },
            EnemyType::Sniper => Self {
                patrol_speed: 0.0, //* Snipers don't patrol
                aggro_range: 200.0,
                melee_range: ENEMY_MELEE_RANGE,
                stagger_ticks: ENEMY_STAGGER_TICKS,
                aim_ticks: 45, //* Longer lock-on
                //* Red neon
                accent_color: [1.0, 0.15, 0.15, 0.9],
            },
            EnemyType::Warden => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: WARDEN_AGGRO,
                melee_range: WARDEN_REACH,
                stagger_ticks: WARDEN_STAGGER_TICKS,
                aim_ticks: 0,
                accent_color: [0.95, 0.75, 0.40, 0.9],
            },
            EnemyType::Ringer => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: RINGER_AGGRO,
                melee_range: RINGER_REACH,
                stagger_ticks: ENEMY_STAGGER_TICKS,
                aim_ticks: 0,
                accent_color: [0.85, 0.62, 0.30, 0.9],
            },
            EnemyType::Caster => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: CASTER_SIGHT,
                melee_range: CASTER_SIGHT,
                stagger_ticks: ENEMY_STAGGER_TICKS,
                aim_ticks: 0,
                accent_color: [1.0, 0.55, 0.2, 0.9],
            },
            EnemyType::Rigger => Self {
                patrol_speed: 0.0,
                aggro_range: RIGGER_SIGHT,
                melee_range: RIGGER_SIGHT,
                stagger_ticks: RIGGER_STAGGER_TICKS,
                aim_ticks: 0,
                accent_color: [0.5, 0.65, 0.6, 0.9],
            },
            EnemyType::Stoker => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: STOKER_SIGHT,
                melee_range: STOKER_SIGHT,
                stagger_ticks: STOKER_STAGGER_TICKS,
                aim_ticks: 0,
                accent_color: [1.0, 0.6, 0.25, 0.9],
            },
            EnemyType::Moulder => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: RINGER_AGGRO,
                melee_range: RINGER_REACH,
                stagger_ticks: ENEMY_STAGGER_TICKS,
                aim_ticks: 0,
                accent_color: [0.75, 0.70, 0.6, 0.9],
            },
            EnemyType::Bearer => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: BEARER_AGGRO,
                melee_range: BEARER_REACH,
                stagger_ticks: BEARER_STAGGER_TICKS,
                aim_ticks: 0,
                accent_color: [0.6, 0.45, 0.3, 0.9],
            },
            EnemyType::Ronin => Self {
                patrol_speed: ENEMY_PATROL_SPEED,
                aggro_range: 80.0, //* Shorter range melee only
                melee_range: 32.0, //* Wider melee trigger
                stagger_ticks: ENEMY_STAGGER_TICKS,
                aim_ticks: 0, //* Ronin doesn't shoot
                //* Blue neon
                accent_color: [0.2, 0.4, 1.0, 0.9],
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyState {
    Idle,
    //? Ringer: walking in until the player is within reach.
    Approach,
    //? Ringer: in reach, waiting for the beat on which it will start its tell.
    Ready { hit_tick: u64 },
    Patrol { direction: i8 },
    Aim { timer: u16 },
    MeleeWindup { timer: u16 },
    Attacking,
    Cooldown { timer: u16 },
    Staggered { timer: u16 },
    //? A Warden beaten by her blade: its bell broken, on one knee, out of the fight, alive.
    Kneeling,
    Dead,
}

//? Ticks between shots after firing. Prevents spam.
const SHOOT_COOLDOWN: u16 = 30;

//? The Ringer (CAST.md). Reach is the centre distance at which its swing meets the player.
const RINGER_AGGRO: f32 = 96.0;
const RINGER_REACH: f32 = 24.0;
const RINGER_VERTICAL: f32 = 32.0;
const RINGER_SPEED: f32 = 95.0;
//? It keeps stepping in while the hammer goes up.
const RINGER_TELL_SPEED: f32 = 30.0;
//? Before it notices her: a slow walk up and down its stretch, a pause at each end.
const PATROL_SPEED: f32 = 24.0;
const PATROL_RANGE: f32 = 72.0;
const PATROL_PAUSE: u16 = 50;
//? Close behind it, it hears her even when it cannot see her.
const HEAR_RANGE: f32 = 36.0;
//? Parried, it is thrown back a step.
const STAGGER_KNOCKBACK: f32 = 130.0;
//? Last ticks of the tell when it no longer turns to follow the player.
const RINGER_COMMIT_TICKS: u16 = 8;
//? Shortest tell: it commits as soon as she is in reach, and the blow lands on the next
//? 16th note at least this far away. Nothing waits for a beat or a bar.
const RINGER_TELL: u64 = 24;
const RINGER_RECOVERY: u16 = 12;
//? Every third attack is two blows; the second comes this many 16ths after the first.
const RINGER_DOUBLE_GAP: u64 = 3;
//? Notes its blows ring when parried, in turn: a falling phrase in the floor's scale.
const RINGER_NOTES: [u8; 3] = [4, 3, 1];

//? The Warden (CAST.md).
const WARDEN_AGGRO: f32 = 150.0;
const WARDEN_REACH: f32 = 34.0;
const WARDEN_VERTICAL: f32 = 48.0;
const WARDEN_SPEED: f32 = 62.0;
const WARDEN_PHRASE: u8 = 3;
const WARDEN_TELL: u64 = 30;
const WARDEN_RECOVERY: u16 = 27;
//? Gaps between a phrase's three blows, in 16ths; the phrases take turns, so it is read
//? from the flail and not counted.
const WARDEN_GAPS: [[u64; 3]; 4] = [[3, 3, 0], [5, 3, 0], [3, 5, 0], [4, 3, 0]];
//? The tuning hall's Warden strikes four times a phrase.
pub const HALL_PHRASE: u8 = 4;
const HALL_GAPS: [[u64; 3]; 4] = [[3, 3, 4], [4, 3, 3], [3, 5, 3], [5, 3, 4]];
//? Blows it takes to bring it down, one for each phrase answered.
pub const WARDEN_BLOWS: u8 = 3;
const WARDEN_STAGGER_TICKS: u16 = 90;
//? Its phrase answered rings low: the floor's lowest notes, falling.
const WARDEN_NOTES: [u8; 3] = [2, 1, 0];
const HALL_NOTES: [u8; 4] = [3, 2, 1, 0];

//? The Caster (CAST.md). It sees far, up and down as well, and never closes in.
const CASTER_SIGHT: f32 = 216.0;
const CASTER_VERTICAL: f32 = 150.0;
//? Nearer than this it backs away, as far as its platform goes.
const CASTER_SHY: f32 = 72.0;
const CASTER_BACKING: f32 = 42.0;
//? The ladle dips, comes up glowing, and is flung.
const CASTER_TELL: u16 = 40;
const CASTER_RECOVERY: u16 = 46;
//? How long a drop flies: by distance, between these, rounded so that it lands on a 16th.
const DROP_SPEED: f32 = 175.0;
const DROP_FLIGHT: (f32, f32) = (30.0, 72.0);
const CASTER_NOTES: [u8; 3] = [5, 6, 4];
//? Where the ladle lets go, from the middle of its body: ahead and up.
pub const LADLE: Vec2 = Vec2::new(11.0, -14.0);

//? The Bearer (CAST.md).
const BEARER_AGGRO: f32 = 110.0;
const BEARER_REACH: f32 = 24.0;
const BEARER_VERTICAL: f32 = 36.0;
const BEARER_SPEED: f32 = 52.0;
const BEARER_PHRASE: u8 = 3;
const BEARER_TELL: u64 = 32;
const BEARER_RECOVERY: u16 = 34;
const BEARER_GAPS: [[u64; 3]; 3] = [[3, 3, 0], [4, 3, 0], [3, 5, 0]];
const BEARER_STAGGER_TICKS: u16 = 130;
//? With that bell on its arm it is slow to turn: this long with its back to her.
const BEARER_TURN: u16 = 24;
const BEARER_NOTES: [u8; 3] = [3, 2, 0];

//? The Stoker (CAST.md).
const STOKER_SIGHT: f32 = 170.0;
const STOKER_VERTICAL: f32 = 44.0;
//? It comes on slowly to here, plants its feet and opens the door.
const STOKER_REACH: f32 = 112.0;
const STOKER_SPEED: f32 = 40.0;
const STOKER_TELL: u64 = 42;
const STOKER_VENTS: u16 = 22;
const STOKER_RECOVERY: u16 = 52;
//? Its lid slammed: longer than other helms, time to come down and strike.
const STOKER_STAGGER_TICKS: u16 = 84;

//? The furnaces' Warden (wader.rs). Gaps between his blows, in 16ths; he is slow and
//? heavy, and the last of a phrase likes to wait.
const WADER_SIGHT: f32 = 330.0;
const WADER_SPEED: f32 = 74.0;
const WADER_TELL: u64 = 34;
const WADER_GAPS: [[u64; 4]; 4] = [[4, 6, 3, 4], [3, 5, 4, 3], [6, 3, 3, 5], [4, 3, 6, 3]];
const WADER_OUT: u16 = 5;
const WADER_RECOVERY: u16 = 24;
const WADER_BOWED: u16 = 112;
const WAVE_TELL: u16 = 46;
const WAVE_AGAIN: u16 = 38;
const WADER_BALL_TELL: u16 = 48;

//? The Rigger (CAST.md; its swing is rigger.rs).
const RIGGER_SIGHT: f32 = 210.0;
const RIGGER_VERTICAL: f32 = 190.0;
//? She can be out of its sight or reach this long before it gives up.
const RIGGER_PATIENCE: u16 = 90;
//? Holding on at the top of its swing: the tell.
const RIGGER_TELL: u64 = 22;
//? Every third pass it turns straight round at the far side: a much shorter stop.
const RIGGER_TURN: u64 = 14;
//? After so many passes it stops to throw: the bell comes up out of the fire full, and a
//? ball of it is on its way. Then a second one, once its own bell is cracked.
const BALL_EVERY: u8 = 2;
const BALL_TELL: u16 = 44;
const BALL_AGAIN: u16 = 34;
const BALL_FLIGHT: (f32, f32) = (34.0, 56.0);
//? From a ball landing to the next pass reaching her: time to parry both.
const AFTER_BALL: u64 = 34;
//? The stops between the passes of the shafts' Warden, in turn.
const SWING_GAPS: [u64; 5] = [14, 24, 12, 30, 16];
const RIGGER_STAGGER_TICKS: u16 = 120;
const RIGGER_NOTES: [u8; 3] = [6, 4, 5];

//? A drop leaving a Caster's ladle: from where, at whom, and the ticks it has to get there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Throw {
    pub from: Vec2,
    pub at: Vec2,
    pub ticks: u16,
    pub note: u8,
    pub big: bool,
    //? Scooped up by hand: drawn as a lump, not as something cast.
    pub lump: bool,
}

//? The first 16th note at least `lead` ticks from now. Blows stay in time with the floor's
//? music without anyone waiting for it.
pub(crate) fn next_hit_tick(beat: &Beat, lead: u64) -> u64 {
    let step = beat.ticks_per_step() as u64;
    (beat.tick() + lead).div_ceil(step) * step
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnemyHandle {
    pub index: usize,
    pub generation: u32,
}

impl EnemyHandle {
    pub const INVALID: Self = Self {
        index: usize::MAX,
        generation: 0,
    };

    pub fn resolve(self, enemies: &[Enemy]) -> Option<&Enemy> {
        enemies
            .get(self.index)
            .filter(|e| e.generation == self.generation)
    }

    pub fn resolve_mut(self, enemies: &mut [Enemy]) -> Option<&mut Enemy> {
        enemies
            .get_mut(self.index)
            .filter(|e| e.generation == self.generation)
    }
}

pub struct Enemy {
    pub entity: Entity,
    pub state: EnemyState,
    pub enemy_type: EnemyType,
    pub config: EnemyConfig,
    pub spawn_platform: Option<AABB>,
    pub spawn_position: Vec2,
    pub death_flash_timer: u16,
    pub generation: u32,
    //? Current fixed tick rate used to scale all tick-duration constants at runtime.
    tick_rate: u32,
    //? The floor's beat this tick, set by the game before each update (Ringers strike on it).
    pub beat: Option<Beat>,
    //? Ringer: from where it stands, so neighbours' blows interleave.
    pub beat_offset: u64,
    //? Ringer: the note its current strike rings when parried (index into the floor's scale).
    pub strike_note: u8,
    //? Ringer: true on the tick its strike becomes active (the blow on the beat).
    pub struck_this_tick: bool,
    //? Ringer: length of the current tell in ticks, for drawing its progress.
    pub windup_total: u16,
    //? Warden: strikes left in the current phrase, how many of them were parried,
    //? the blows it has taken (cracks in its bell), and the tick of the last strike.
    //? Warden, Bearer: blows in a phrase.
    pub phrase: u8,
    pub phrase_left: u8,
    pub phrase_parried: u8,
    pub cracks: u8,
    pub(crate) last_hit_tick: u64,
    //? Attacks started so far, for varying them.
    pub(crate) attacks: usize,
    //? False drops before the blow under way (duel.rs), and ticks left of a blow.
    pub(crate) feints: u8,
    pub(crate) out: u16,
    //? Moulder (duel.rs): still in its mould; it burst this tick; ticks until it has its feet
    //? again; how often it can still be drawn; when it last was; she has just raised a parry.
    pub mould: bool,
    pub burst: bool,
    pub emerging: u16,
    pub(crate) baits: u8,
    pub(crate) checked: u64,
    pub sees_parry: bool,
    //? Floor 5's Warden: the state of the duel.
    pub duel: Option<Duel>,
    //? The last fight (founder.rs).
    pub founder: Option<crate::founder::Founder>,
    //? Warden: its bell rang this tick (the tell before a phrase).
    pub rang_this_tick: bool,
    //? Patrol: ticks left to stand at the end of a walk.
    patrol_wait: u16,
    //? Length of the current stagger, for drawing how far into it the enemy is.
    pub stagger_total: u16,
    //? Crushed under a falling bell (drawn flattened, no corpse animation).
    pub crushed: bool,
    //? She has answered one of its blows since it last took its place (met.rs).
    pub answered: bool,
    //? Caster: the drop it let go this tick.
    pub threw: Option<Throw>,
    //? Bearer: how long she has been behind it.
    behind: u16,
    //? Bearer: ticks since its bell was last hit, for the shiver that goes through it.
    pub rung_for: u16,
    //? Rigger: the chain it is on.
    pub hang: Option<Hang>,
    //? The furnaces' Warden: his pit.
    pub wade: Option<Wade>,
    //? Not met yet, or on its way in: ticks into its entrance, and which way she is (entrance.rs).
    pub stage: Option<u16>,
    pub stage_side: f32,
    //? What it has let loose this tick along the floor or the metal: from where, which way.
    pub loosed: Vec<(Kind, Vec2, f32)>,
    lost: u16,
    //? The shafts' Warden: passes since it last threw, balls still to throw, and ticks until
    //? the last one thrown comes down.
    passes: u8,
    balls: u8,
    falling: u64,
}

//? What a parry did to an enemy, for sound and feel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parried {
    //? A Ringer (or any other enemy): staggered.
    Staggered,
    //? A Warden's strike answered, the phrase goes on.
    InPhrase,
    //? A Warden's whole phrase answered: it staggers, open to one blow.
    Opened,
}

//? Enemy struct encapsulates both the Entity (physics + combat data) and the Enemy-specific AI state.
impl Enemy {
    pub fn new(position: Vec2, enemy_type: EnemyType) -> Self {
        let config = EnemyConfig::for_type(enemy_type);
        Self {
            entity: Entity::new(position, Vec2::new(ENEMY_WIDTH, ENEMY_HEIGHT), 1.0),
            state: EnemyState::Idle,
            enemy_type,
            config,
            spawn_platform: None,
            spawn_position: position,
            death_flash_timer: 0,
            generation: 0,
            tick_rate: 60,
            beat: None,
            //? Neighbouring Ringers start their patterns on different beats.
            beat_offset: ((position.x / 32.0).max(0.0) as u64) % 8,
            strike_note: 0,
            struck_this_tick: false,
            windup_total: 1,
            phrase: match enemy_type {
                EnemyType::Warden => WARDEN_PHRASE,
                EnemyType::Bearer => BEARER_PHRASE,
                _ => 1,
            },
            phrase_left: 0,
            phrase_parried: 0,
            cracks: 0,
            last_hit_tick: 0,
            attacks: 0,
            feints: 0,
            out: 0,
            mould: enemy_type == EnemyType::Moulder,
            burst: false,
            emerging: 0,
            baits: 0,
            checked: u64::MAX,
            sees_parry: false,
            duel: None,
            founder: None,
            rang_this_tick: false,
            patrol_wait: 0,
            stagger_total: 1,
            crushed: false,
            answered: false,
            threw: None,
            behind: 0,
            rung_for: u16::MAX,
            hang: None,
            wade: None,
            stage: None,
            stage_side: 1.0,
            loosed: Vec::new(),
            lost: 0,
            passes: 0,
            balls: 0,
            falling: 0,
        }
    }

    pub fn handle(&self, index: usize) -> EnemyHandle {
        EnemyHandle {
            index,
            generation: self.generation,
        }
    }

    //? The ledge it is placed over, which it keeps to: it does not step off after her. A
    //? level places a worker a little above its floor.
    pub fn bind_to_platform(&mut self, platforms: &[AABB]) {
        let at = self.entity.position;
        let under = |p: &&AABB| {
            let below = p.min().y - at.y;
            p.min().x <= at.x && p.max().x >= at.x && (0.0..48.0).contains(&below)
        };
        let ledge = platforms
            .iter()
            .filter(under)
            .min_by(|a, b| a.min().y.total_cmp(&b.min().y));
        self.spawn_platform = ledge.copied();
    }

    //? Fixed-rate update: AI decision → combat FSM → physics.
    //? Returns a ShootEvent if the enemy fired this tick.
    #[allow(clippy::too_many_arguments)]
    pub fn fixed_update(
        &mut self,
        dt: f32,
        player_pos: Vec2,
        platforms: &[AABB],
        walls: &[AABB],
        gravity: f32,
        max_fall_speed: f32,
        move_db: &MoveDatabase,
        tick_rate: u32,
    ) -> Option<ShootEvent> {
        self.fixed_update_inner(
            dt,
            player_pos,
            platforms,
            walls,
            None,
            gravity,
            max_fall_speed,
            move_db,
            tick_rate,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fixed_update_broadphase_los(
        &mut self,
        dt: f32,
        player_pos: Vec2,
        platforms: &[AABB],
        walls: &[AABB],
        wall_grid: &mut SpatialGrid,
        gravity: f32,
        max_fall_speed: f32,
        move_db: &MoveDatabase,
        tick_rate: u32,
    ) -> Option<ShootEvent> {
        self.fixed_update_inner(
            dt,
            player_pos,
            platforms,
            walls,
            Some(wall_grid),
            gravity,
            max_fall_speed,
            move_db,
            tick_rate,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn fixed_update_inner(
        &mut self,
        dt: f32,
        player_pos: Vec2,
        platforms: &[AABB],
        walls: &[AABB],
        wall_grid: Option<&mut SpatialGrid>,
        gravity: f32,
        max_fall_speed: f32,
        move_db: &MoveDatabase,
        tick_rate: u32,
    ) -> Option<ShootEvent> {
        self.tick_rate = tick_rate;
        if self.state == EnemyState::Dead {
            self.death_flash_timer = self.death_flash_timer.saturating_sub(1);
            return None;
        }
        if let Some(t) = self.stage {
            self.struck_this_tick = false;
            self.rang_this_tick = false;
            self.threw = None;
            self.loosed.clear();
            self.take_place(t);
            if let Some(f) = &mut self.founder {
                f.rest(self.entity.position, self.entity.facing_right);
            }
            if let Some(h) = self.hang.as_mut().filter(|_| t > 0) {
                h.dangle(dt, &[]);
                self.entity.position = h.body();
            } else if let Some(w) = &self.wade {
                self.entity.position.y = w.surface - wader::CHEST;
            } else if self.hang.is_none() {
                let keeps = self.entity.velocity.x;
                self.entity.velocity.x = 0.0;
                entity::fixed_update_physics(
                    &mut self.entity,
                    platforms,
                    dt,
                    gravity,
                    max_fall_speed,
                );
                self.entity.velocity.x = keeps;
            }
            return None;
        }
        if self.founder.is_some() {
            self.struck_this_tick = false;
            self.rang_this_tick = false;
            self.loosed.clear();
            self.rung_for = self.rung_for.saturating_add(1);
            self.update_founder(player_pos, dt);
            //* On the great bell he is where it carries him: the game puts him there.
            if self
                .founder
                .is_some_and(|f| f.stage == crate::founder::Stage::Rim)
            {
                entity::fixed_update_physics(
                    &mut self.entity,
                    platforms,
                    dt,
                    gravity,
                    max_fall_speed,
                );
            }
            return None;
        }
        if self.state == EnemyState::Kneeling
            && let Some(h) = &mut self.hang
        {
            //* Beaten, it hangs there, barely moving.
            h.dangle(dt, &[]);
            self.entity.position = h.body();
            return None;
        }
        if self.state == EnemyState::Kneeling
            && let Some(w) = &mut self.wade
        {
            //* Beaten, he bows over the metal and stays so.
            w.bow += (1.0 - w.bow) * 0.06;
            self.entity.position.y = w.surface - wader::CHEST;
            return None;
        }
        if self.state == EnemyState::Kneeling {
            entity::fixed_update_physics(&mut self.entity, platforms, dt, gravity, max_fall_speed);
            return None;
        }

        //? Update AI state (needs platforms for ledge detection, walls for LOS)
        self.struck_this_tick = false;
        self.rang_this_tick = false;
        self.threw = None;
        self.loosed.clear();
        self.rung_for = self.rung_for.saturating_add(1);
        if self.hang.is_some() {
            self.update_rigger(dt, player_pos, platforms, move_db);
            return None;
        }
        if self.wade.is_some() {
            self.update_wader(dt, player_pos);
            return None;
        }
        if self.duel.is_some() || self.enemy_type == EnemyType::Moulder {
            if self.duel.is_some() {
                self.update_listener(player_pos);
            } else {
                self.update_moulder(player_pos, walls);
            }
            entity::fixed_update_physics(&mut self.entity, platforms, dt, gravity, max_fall_speed);
            return None;
        }
        let shoot_event = if self.enemy_type == EnemyType::Ringer {
            self.update_ringer(player_pos, walls, wall_grid, move_db);
            None
        } else if self.enemy_type == EnemyType::Warden {
            self.update_warden(player_pos, move_db);
            None
        } else if self.enemy_type == EnemyType::Caster {
            self.update_caster(player_pos, platforms);
            None
        } else if self.enemy_type == EnemyType::Stoker {
            self.update_stoker(player_pos, walls);
            None
        } else if self.enemy_type == EnemyType::Bearer {
            self.update_bearer(player_pos, walls, move_db);
            None
        } else {
            self.update_ai(player_pos, platforms, walls, wall_grid, move_db)
        };

        //? Advance combat FSM if in a move
        if !self.entity.combat.is_idle() {
            let transition = fsm::advance_combat_fsm(&mut self.entity.combat, move_db);
            if let Some(new_phase) = transition {
                match new_phase {
                    CombatPhase::Active => {
                        entity::spawn_hitbox(&mut self.entity, move_db);
                        self.struck_this_tick = true;
                    }
                    CombatPhase::Recovery | CombatPhase::Idle => {
                        entity::despawn_hitbox(&mut self.entity);
                        self.entity.hit_landed = false;
                        if new_phase == CombatPhase::Idle {
                            //? More blows to come: straight into the next one.
                            if self.phrase_left > 1 {
                                self.phrase_left -= 1;
                                if let Some(beat) = self.beat {
                                    let startup =
                                        move_db.get(MoveId::AttackHorizontal).startup_frames as u64;
                                    let gaps = match self.enemy_type {
                                        EnemyType::Warden if self.phrase == HALL_PHRASE => {
                                            HALL_GAPS[self.attacks % HALL_GAPS.len()]
                                        }
                                        EnemyType::Warden => {
                                            WARDEN_GAPS[self.attacks % WARDEN_GAPS.len()]
                                        }
                                        EnemyType::Bearer => {
                                            BEARER_GAPS[self.attacks % BEARER_GAPS.len()]
                                        }
                                        _ => [RINGER_DOUBLE_GAP; 3],
                                    };
                                    let gap = gaps[if self.enemy_type == EnemyType::Ringer {
                                        0
                                    } else {
                                        usize::from(self.phrase - 1 - self.phrase_left).min(2)
                                    }];
                                    self.last_hit_tick += gap * beat.ticks_per_step() as u64;
                                    self.strike_note = self.note();
                                    let timer = (self.last_hit_tick + 1)
                                        .saturating_sub(startup)
                                        .saturating_sub(beat.tick())
                                        .max(1);
                                    self.windup_total = timer as u16;
                                    self.state = EnemyState::MeleeWindup {
                                        timer: timer as u16,
                                    };
                                }
                                return shoot_event;
                            }
                            //? A short breath, then it comes again.
                            self.phrase_left = 0;
                            let cooldown = match self.enemy_type {
                                EnemyType::Ringer => RINGER_RECOVERY,
                                EnemyType::Warden => WARDEN_RECOVERY,
                                EnemyType::Bearer => BEARER_RECOVERY,
                                _ => config::scale_ticks(SHOOT_COOLDOWN, self.tick_rate),
                            };
                            self.state = EnemyState::Cooldown { timer: cooldown };
                        }
                    }
                    CombatPhase::Startup => {}
                }
            }
        }

        entity::fixed_update_physics(&mut self.entity, platforms, dt, gravity, max_fall_speed);

        shoot_event
    }

    //? The Ringer (CAST.md): notices, turns, walks into reach, and strikes on the beats of
    //? its pattern. Its tell starts exactly one beat before the hit; it only starts a
    //? strike that can land, and commits once the tell is nearly done.
    fn update_ringer(
        &mut self,
        player_pos: Vec2,
        walls: &[AABB],
        wall_grid: Option<&mut SpatialGrid>,
        move_db: &MoveDatabase,
    ) {
        let Some(beat) = self.beat else {
            return;
        };
        let dx = player_pos.x - self.entity.position.x;
        let distance = dx.abs();
        let vertical = (player_pos.y - self.entity.position.y).abs();
        let startup = move_db.get(MoveId::AttackHorizontal).startup_frames as u64;
        let now = beat.tick();

        //? Turn to face the player, except when committed to a strike.
        let committed = match self.state {
            EnemyState::Attacking => true,
            EnemyState::MeleeWindup { timer } => timer <= RINGER_COMMIT_TICKS,
            _ => false,
        };
        if !committed && self.fighting() {
            self.entity.facing_right = dx > 0.0;
        }

        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.patrol();
                let ahead = (dx > 0.0) == self.entity.facing_right;
                let sees = vertical < RINGER_VERTICAL
                    && (distance < HEAR_RANGE || ahead && distance < self.config.aggro_range)
                    && match wall_grid {
                        Some(grid) => check_line_of_sight_broadphase(
                            self.entity.position,
                            player_pos,
                            walls,
                            grid,
                        ),
                        None => check_line_of_sight(self.entity.position, player_pos, walls),
                    };
                if sees {
                    self.entity.facing_right = dx > 0.0;
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                if distance > self.config.aggro_range * 1.6 || vertical > RINGER_VERTICAL * 1.5 {
                    //? Lost her: back to walking its stretch.
                    self.entity.velocity.x = 0.0;
                    self.patrol_wait = PATROL_PAUSE;
                    self.state = EnemyState::Patrol {
                        direction: if self.entity.facing_right { 1 } else { -1 },
                    };
                } else if distance > RINGER_REACH {
                    self.entity.velocity.x = dx.signum() * RINGER_SPEED;
                    self.keep_on_platform();
                } else {
                    self.entity.velocity.x = 0.0;
                    self.state = EnemyState::Ready {
                        //? Neighbours land a 16th apart, so two blows never fall together.
                        hit_tick: next_hit_tick(
                            &beat,
                            RINGER_TELL + self.beat_offset % 2 * beat.ticks_per_step() as u64,
                        ),
                    };
                }
            }
            EnemyState::Ready { hit_tick } => {
                self.entity.velocity.x = 0.0;
                if distance > RINGER_REACH + 10.0 {
                    self.state = EnemyState::Approach;
                } else {
                    //? The tell starts at once, counted so the strike's active frames begin
                    //? exactly on hit_tick.
                    let windup = (hit_tick + 1)
                        .saturating_sub(startup)
                        .saturating_sub(now)
                        .max(1);
                    self.attacks += 1;
                    self.phrase_left = if self.attacks.is_multiple_of(3) { 2 } else { 1 };
                    self.last_hit_tick = hit_tick;
                    self.strike_note = self.note();
                    log::debug!("ringer tell at tick {now}, hit at tick {hit_tick}");
                    let timer = windup.min(u16::MAX as u64) as u16;
                    self.windup_total = timer.max(1);
                    self.state = EnemyState::MeleeWindup { timer };
                }
            }
            EnemyState::MeleeWindup { timer } => {
                self.entity.velocity.x = if distance > RINGER_REACH - 6.0 {
                    let ahead = if self.entity.facing_right { 1.0 } else { -1.0 };
                    ahead * RINGER_TELL_SPEED
                } else {
                    0.0
                };
                self.keep_on_platform();
                if timer <= 1 {
                    fsm::begin_move(&mut self.entity.combat, MoveId::AttackHorizontal, move_db);
                    self.state = EnemyState::Attacking;
                } else {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                }
            }
            EnemyState::Attacking => {
                self.entity.velocity.x = 0.0;
            }
            EnemyState::Cooldown { timer } => {
                self.entity.velocity.x = 0.0;
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            EnemyState::Staggered { timer } => {
                self.entity.velocity.x *= 0.9;
                self.keep_on_platform();
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Staggered { timer: timer - 1 }
                };
            }
            EnemyState::Aim { .. } | EnemyState::Kneeling | EnemyState::Dead => {}
        }
    }

    //? The Warden (CAST.md): keeps the player in its flail's reach and plays phrases of
    //? three strikes on consecutive beats, starting on the first beat of every second bar.
    //? Its bell rings a beat before each phrase: the tell.
    fn update_warden(&mut self, player_pos: Vec2, move_db: &MoveDatabase) {
        let Some(beat) = self.beat else {
            return;
        };
        let dx = player_pos.x - self.entity.position.x;
        let distance = dx.abs();
        let vertical = (player_pos.y - self.entity.position.y).abs();
        let startup = move_db.get(MoveId::AttackHorizontal).startup_frames as u64;
        let now = beat.tick();

        let committed = matches!(
            self.state,
            EnemyState::Attacking | EnemyState::MeleeWindup { .. }
        );
        if !committed && self.fighting() {
            self.entity.facing_right = dx > 0.0;
        }

        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.patrol();
                if distance < WARDEN_AGGRO && vertical < WARDEN_VERTICAL {
                    self.entity.facing_right = dx > 0.0;
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                if distance > WARDEN_REACH {
                    self.entity.velocity.x = dx.signum() * WARDEN_SPEED;
                    self.keep_on_platform();
                } else {
                    self.entity.velocity.x = 0.0;
                    self.state = EnemyState::Ready {
                        hit_tick: next_hit_tick(&beat, WARDEN_TELL),
                    };
                }
            }
            EnemyState::Ready { hit_tick } => {
                self.entity.velocity.x = 0.0;
                {
                    //? The bell rings: a phrase is coming.
                    self.rang_this_tick = true;
                    log::debug!("warden phrase: bell at tick {now}, strikes from tick {hit_tick}");
                    self.attacks += 1;
                    self.phrase_left = self.phrase;
                    self.strike_note = self.note();
                    self.phrase_parried = 0;
                    self.last_hit_tick = hit_tick;
                    let timer = (hit_tick + 1)
                        .saturating_sub(startup)
                        .saturating_sub(now)
                        .max(1);
                    self.windup_total = timer as u16;
                    self.state = EnemyState::MeleeWindup {
                        timer: timer as u16,
                    };
                }
            }
            EnemyState::MeleeWindup { timer } => {
                self.entity.velocity.x = 0.0;
                if timer <= 1 {
                    fsm::begin_move(&mut self.entity.combat, MoveId::AttackHorizontal, move_db);
                    self.state = EnemyState::Attacking;
                } else {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                }
            }
            EnemyState::Attacking => self.entity.velocity.x = 0.0,
            EnemyState::Cooldown { timer } => {
                self.entity.velocity.x = 0.0;
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            EnemyState::Staggered { timer } => {
                self.entity.velocity.x *= 0.9;
                self.keep_on_platform();
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Staggered { timer: timer - 1 }
                };
            }
            EnemyState::Aim { .. } | EnemyState::Kneeling | EnemyState::Dead => {}
        }
    }

    //? The Caster (CAST.md): sees her from afar, dips its ladle, flings what is in it at
    //? where she stands. It backs off when she comes near and has nothing else to fight with.
    fn update_caster(&mut self, player_pos: Vec2, platforms: &[AABB]) {
        let Some(beat) = self.beat else {
            return;
        };
        let to_her = player_pos - self.entity.position;
        let distance = to_her.x.abs();
        let vertical = to_her.y.abs();
        //* A drop falls through a timber walk (thin), not through a gallery.
        let solid: Vec<AABB> = match self.state {
            EnemyState::Patrol { .. }
            | EnemyState::Idle
            | EnemyState::Approach
            | EnemyState::Cooldown { timer: 1 }
                if distance < CASTER_SIGHT * 1.3 && vertical < CASTER_VERTICAL * 1.2 =>
            {
                platforms
                    .iter()
                    .filter(|p| p.size.y > 5.0)
                    .copied()
                    .collect()
            }
            _ => Vec::new(),
        };
        let eyes = self.entity.position - Vec2::new(0.0, 8.0);
        let clear = || check_line_of_sight(eyes, player_pos, &solid);
        let turn = match self.state {
            EnemyState::MeleeWindup { timer } => timer > RINGER_COMMIT_TICKS,
            _ => self.fighting(),
        };
        if turn {
            self.entity.facing_right = to_her.x > 0.0;
        }
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.patrol();
                let ahead = (to_her.x > 0.0) == self.entity.facing_right;
                if distance < CASTER_SIGHT
                    && vertical < CASTER_VERTICAL
                    && (ahead || to_her.length() < HEAR_RANGE * 1.5)
                    && clear()
                {
                    self.entity.velocity.x = 0.0;
                    self.entity.facing_right = to_her.x > 0.0;
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                self.entity.velocity.x = 0.0;
                if distance > CASTER_SIGHT * 1.25 || vertical > CASTER_VERTICAL * 1.15 || !clear() {
                    self.patrol_wait = PATROL_PAUSE;
                    self.state = EnemyState::Patrol {
                        direction: if self.entity.facing_right { 1 } else { -1 },
                    };
                } else {
                    self.attacks += 1;
                    self.strike_note = self.note();
                    //* Two Casters side by side take turns.
                    let timer = CASTER_TELL + (self.beat_offset % 3) as u16 * 5;
                    self.windup_total = timer;
                    self.state = EnemyState::MeleeWindup { timer };
                }
            }
            EnemyState::MeleeWindup { timer } => {
                self.entity.velocity.x *= 0.8;
                if timer > 1 {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                    return;
                }
                let ahead = if self.entity.facing_right { 1.0 } else { -1.0 };
                let from = self.entity.position + Vec2::new(LADLE.x * ahead, LADLE.y);
                let flight = ((player_pos - from).length() / DROP_SPEED * 60.0)
                    .clamp(DROP_FLIGHT.0, DROP_FLIGHT.1);
                let ticks = next_hit_tick(&beat, flight as u64) - beat.tick();
                log::debug!("caster throws at tick {}, {ticks} in the air", beat.tick());
                self.threw = Some(Throw {
                    from,
                    at: player_pos,
                    ticks: ticks as u16,
                    note: self.strike_note,
                    big: false,
                    lump: false,
                });
                self.state = EnemyState::Cooldown {
                    timer: CASTER_RECOVERY,
                };
            }
            EnemyState::Cooldown { timer } => {
                //? Filled with nothing yet: it gives ground if she is close.
                self.entity.velocity.x = if distance < CASTER_SHY && timer < CASTER_RECOVERY - 14 {
                    -to_her.x.signum() * CASTER_BACKING
                } else {
                    0.0
                };
                self.keep_on_platform();
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            EnemyState::Staggered { timer } => self.reel(timer),
            EnemyState::Attacking
            | EnemyState::Ready { .. }
            | EnemyState::Aim { .. }
            | EnemyState::Kneeling
            | EnemyState::Dead => {}
        }
    }

    //? The Rigger (CAST.md): up to one side, a stop, and down through her; then the same from
    //? the other side. It never leaves its chain, so there is no floor under any of this.
    fn update_rigger(
        &mut self,
        dt: f32,
        player_pos: Vec2,
        platforms: &[AABB],
        move_db: &MoveDatabase,
    ) {
        let (Some(beat), Some(mut h)) = (self.beat, self.hang) else {
            return;
        };
        let solids: Vec<AABB> = platforms
            .iter()
            .filter(|p| p.size.y > 5.0)
            .filter(|p| {
                let d = (p.center - h.bolt).abs() - p.size / 2.0;
                d.x < 260.0 && d.y < 260.0
            })
            .copied()
            .collect();
        let before = h.body();
        let d = player_pos - h.body();
        let sees = |h: &Hang| {
            //* From the middle of its swing, or it would lose her at the far end of each one.
            let d = player_pos - (h.bolt + Vec2::new(0.0, h.len));
            d.x.abs() < RIGGER_SIGHT
                && d.y.abs() < RIGGER_VERTICAL
                && check_line_of_sight(h.body(), player_pos, &solids)
        };
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                //* Idling: a slow sway, its chain creaking.
                h.speed += (beat.tick() as f32 * 0.05 + self.spawn_position.x).sin() * 0.006;
                h.dangle(dt, &solids);
                self.state = if sees(&h) && h.can_reach(player_pos, &solids) {
                    self.lost = 0;
                    h.wind_up(player_pos);
                    EnemyState::Approach
                } else {
                    EnemyState::Patrol { direction: 1 }
                };
            }
            EnemyState::Cooldown { timer } => {
                h.dangle(dt, &solids);
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            //? Pumping itself up, swing by swing, until it tops an arc high enough.
            EnemyState::Approach => {
                if !sees(&h) || !h.can_reach(player_pos, &solids) {
                    h.dangle(dt, &solids);
                    self.lost += 1;
                    if self.lost > RIGGER_PATIENCE {
                        self.state = EnemyState::Idle;
                    }
                } else {
                    self.lost = 0;
                    if h.pump(dt, player_pos, &solids) && h.aim(player_pos, &solids) {
                        self.start_run();
                        self.state = self.rigger_tell(&h, &beat, player_pos, RIGGER_TELL);
                    }
                }
            }
            EnemyState::MeleeWindup { timer } => {
                h.hold(dt);
                if timer <= 1 {
                    fsm::begin_move(&mut self.entity.combat, MoveId::AttackHorizontal, move_db);
                    self.state = EnemyState::Attacking;
                } else {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                }
            }
            EnemyState::Attacking => {
                let done = h.swoop(dt);
                //* From letting go to coming to rest all of it hits, body and weapon, whichever
                //* way it is going.
                let fast = h.speed.abs() * h.len > 25.0;
                let out = self.entity.combat.phase == CombatPhase::Active;
                if fast && !out && !done {
                    self.entity.combat.phase = CombatPhase::Active;
                    entity::spawn_hitbox(&mut self.entity, move_db);
                    let (reach, size) = if self.enemy_type == EnemyType::Warden {
                        (12.0, Vec2::new(46.0, 34.0))
                    } else {
                        (9.0, Vec2::new(34.0, 30.0))
                    };
                    self.entity.hitbox_volume = Some(engine::BoxVolume::new(
                        engine::CollisionLayer::Hitbox,
                        Vec2::new(reach, 0.0),
                        size,
                    ));
                    self.struck_this_tick = true;
                } else if !fast && out || done {
                    self.entity.combat = Default::default();
                    self.entity.hit_landed = false;
                    entity::despawn_hitbox(&mut self.entity);
                }
                if done {
                    //* A Warden comes on without a breath until a run is answered; a Rigger turns short now and
                    //* then.
                    let lead = if self.enemy_type == EnemyType::Warden {
                        //* Only the passes she has answered count toward the run: one that
                        //* went away from her, or that she dodged, neither helps nor breaks it.
                        self.phrase_left = self.phrase - self.phrase_parried;
                        SWING_GAPS[(self.attacks + usize::from(self.cracks)) % SWING_GAPS.len()]
                    } else if self.attacks.is_multiple_of(3) {
                        RIGGER_TURN
                    } else {
                        RIGGER_TELL + 10
                    };
                    self.passes += 1;
                    self.state = if sees(&h) && h.aim(player_pos, &solids) {
                        if self.enemy_type == EnemyType::Warden && self.passes >= BALL_EVERY {
                            self.passes = 0;
                            self.balls = 1 + self.cracks.min(1);
                            self.windup_total = BALL_TELL;
                            EnemyState::Aim { timer: BALL_TELL }
                        } else {
                            self.rigger_tell(&h, &beat, player_pos, lead)
                        }
                    } else {
                        EnemyState::Approach
                    };
                }
            }
            //? Throwing: it holds on at the top, flings what is in the bell, and comes down
            //? only once the last of it has landed.
            EnemyState::Aim { timer } => {
                h.hold(dt);
                if timer > 1 {
                    self.state = EnemyState::Aim { timer: timer - 1 };
                } else {
                    let from = h.body() + Vec2::new(0.0, -16.0);
                    let flight = ((player_pos - from).length() / DROP_SPEED * 45.0)
                        .clamp(BALL_FLIGHT.0, BALL_FLIGHT.1);
                    let ticks = next_hit_tick(&beat, flight as u64) - beat.tick();
                    self.attacks += 1;
                    self.strike_note = self.note();
                    self.threw = Some(Throw {
                        from,
                        at: player_pos,
                        ticks: ticks as u16,
                        note: 4,
                        big: true,
                        lump: false,
                    });
                    self.falling = ticks;
                    self.balls = self.balls.saturating_sub(1);
                    self.state = if self.balls > 0 {
                        self.windup_total = BALL_AGAIN;
                        EnemyState::Aim { timer: BALL_AGAIN }
                    } else if h.aim(player_pos, &solids) {
                        let way = u64::from(h.ticks_to(player_pos));
                        let lead = (self.falling + AFTER_BALL).saturating_sub(way);
                        self.rigger_tell(&h, &beat, player_pos, lead.max(RIGGER_TURN))
                    } else {
                        EnemyState::Approach
                    };
                }
            }
            EnemyState::Staggered { timer } => {
                h.dangle(dt, &solids);
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Staggered { timer: timer - 1 }
                };
            }
            _ => {}
        }
        let body = h.body();
        self.entity.facing_right = match self.state {
            EnemyState::Attacking => body.x >= before.x,
            EnemyState::Staggered { .. } => self.entity.facing_right,
            _ => d.x > 0.0,
        };
        self.entity.velocity = (body - before) / dt;
        self.entity.position = body;
        self.hang = Some(h);
    }

    //? The Stoker (CAST.md): plods up to where its fire reaches, plants its feet while the
    //? door behind the grate glows, and lets a sheet of fire out along the floor.
    fn update_stoker(&mut self, player_pos: Vec2, walls: &[AABB]) {
        let Some(beat) = self.beat else {
            return;
        };
        let d = player_pos - self.entity.position;
        let near = d.x.abs() < STOKER_SIGHT && d.y.abs() < STOKER_VERTICAL;
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.patrol();
                let ahead = (d.x > 0.0) == self.entity.facing_right;
                if near
                    && (ahead || d.x.abs() < HEAR_RANGE)
                    && check_line_of_sight(self.entity.position, player_pos, walls)
                {
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                self.entity.facing_right = d.x > 0.0;
                if d.x.abs() > STOKER_SIGHT * 1.5 || d.y.abs() > STOKER_VERTICAL * 2.5 {
                    self.entity.velocity.x = 0.0;
                    self.patrol_wait = PATROL_PAUSE;
                    self.state = EnemyState::Patrol {
                        direction: if self.entity.facing_right { 1 } else { -1 },
                    };
                } else if d.x.abs() > STOKER_REACH {
                    self.entity.velocity.x = d.x.signum() * STOKER_SPEED;
                    self.keep_on_platform();
                    if self.entity.velocity.x == 0.0 && d.x.abs() < STOKER_SIGHT {
                        self.stoke(&beat);
                    }
                } else {
                    self.stoke(&beat);
                }
            }
            EnemyState::MeleeWindup { timer } => {
                self.entity.velocity.x = 0.0;
                //* It keeps turning after her until the door is nearly open.
                if timer > 12 {
                    self.entity.facing_right = d.x > 0.0;
                }
                if timer <= 1 {
                    let side = if self.entity.facing_right { 1.0 } else { -1.0 };
                    let foot = self.entity.position + Vec2::new(side * 12.0, ENEMY_HEIGHT / 2.0);
                    self.loosed.push((Kind::Fire, foot, side));
                    self.windup_total = STOKER_VENTS;
                    self.state = EnemyState::Aim {
                        timer: STOKER_VENTS,
                    };
                } else {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                }
            }
            //* The door stands open while the last of it goes out.
            EnemyState::Aim { timer } => {
                self.state = if timer <= 1 {
                    EnemyState::Cooldown {
                        timer: STOKER_RECOVERY,
                    }
                } else {
                    EnemyState::Aim { timer: timer - 1 }
                };
            }
            EnemyState::Cooldown { timer } => {
                self.entity.velocity.x = 0.0;
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            EnemyState::Staggered { timer } => self.reel(timer),
            _ => {}
        }
    }

    fn stoke(&mut self, beat: &Beat) {
        self.entity.velocity.x = 0.0;
        self.attacks += 1;
        let timer = (next_hit_tick(beat, STOKER_TELL) - beat.tick()) as u16;
        self.windup_total = timer;
        self.state = EnemyState::MeleeWindup { timer };
    }

    //? The furnaces' Warden (wader.rs). He wades after her, plants himself at a hammer's
    //? length and beats a phrase; every other time he brings both fists down on the metal
    //? instead, and waves run out both ways. Out of his reach she gets metal thrown at her.
    fn update_wader(&mut self, dt: f32, her: Vec2) {
        let (Some(beat), Some(mut w)) = (self.beat, self.wade) else {
            return;
        };
        let x = self.entity.position.x;
        let d = her.x - x;
        let over = w.over(her);
        let high = w.surface - her.y > wader::TOO_HIGH;
        w.above = if high && over {
            w.above.saturating_add(1)
        } else {
            0
        };
        let steady = matches!(
            self.state,
            EnemyState::Staggered { .. } | EnemyState::Aim { .. }
        ) || matches!(self.state, EnemyState::MeleeWindup { timer } if timer < 12)
            || w.out > 0;
        if !steady && self.in_fight() {
            self.entity.facing_right = d > 0.0;
        }
        //? Keeps his distance: in if she backs off, out if she is on top of him.
        let mut step = 0.0;
        let goal = her.x - d.signum() * wader::REACH;
        let close = |w: &Wade, at: f32| {
            let goal = goal.clamp(w.lo + 16.0, w.hi - 16.0);
            (at - goal).abs() < 8.0 && d.abs() < wader::REACH + 22.0
        };
        let wades = |speed: f32| {
            let most = speed * dt;
            (goal - x).clamp(-most, most)
        };
        let quick = WADER_SPEED * (1.0 + 0.12 * f32::from(self.cracks));
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.state = EnemyState::Patrol { direction: 1 };
                if over && d.abs() < WADER_SIGHT {
                    self.rang_this_tick = true;
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                step = wades(quick);
                self.lost = if over { 0 } else { self.lost + 1 };
                if self.lost > 240 {
                    self.lost = 0;
                    self.state = EnemyState::Idle;
                } else if w.waves > 0 && over && d.abs() < 190.0 {
                    w.act = Act::Wave;
                    self.windup_total = WAVE_TELL;
                    self.state = EnemyState::Aim { timer: WAVE_TELL };
                } else if w.above > 26 && d.abs() < 230.0 {
                    w.act = Act::Ball;
                    self.windup_total = WADER_BALL_TELL;
                    self.state = EnemyState::Aim {
                        timer: WADER_BALL_TELL,
                    };
                } else if over && !high && close(&w, x) {
                    w.act = Act::Hammer;
                    self.rang_this_tick = true;
                    self.attacks += 1;
                    self.phrase = WARDEN_PHRASE + self.cracks;
                    self.phrase_left = self.phrase;
                    self.phrase_parried = 0;
                    self.strike_note = self.note();
                    self.last_hit_tick = next_hit_tick(&beat, WADER_TELL);
                    self.wind_up_to(&beat);
                }
            }
            EnemyState::MeleeWindup { timer } => {
                //* He comes on under the raised hammer.
                step = wades(quick * 0.6);
                //* A ball sent back holds the game a few ticks, not the beat. His blow still comes
                //* when it was going to, or the next would be on her before she can parry again.
                let left = (self.last_hit_tick + 1).saturating_sub(beat.tick());
                let timer = timer.min(left as u16);
                if timer <= 1 {
                    self.entity.combat.current_move = Some(MoveId::AttackHorizontal);
                    self.entity.combat.phase = CombatPhase::Active;
                    self.entity.combat.frame_timer = 0;
                    self.entity.hit_landed = false;
                    self.entity.hitbox_volume = Some(engine::BoxVolume::new(
                        engine::CollisionLayer::Hitbox,
                        Vec2::new(wader::REACH - 2.0, -8.0),
                        wader::BLOW,
                    ));
                    self.struck_this_tick = true;
                    w.out = WADER_OUT;
                    self.state = EnemyState::Attacking;
                } else {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                }
            }
            EnemyState::Attacking => {
                w.out = w.out.saturating_sub(1);
                if w.out == 0 {
                    self.entity.combat = Default::default();
                    self.entity.hit_landed = false;
                    entity::despawn_hitbox(&mut self.entity);
                    if self.phrase_left > 1 {
                        self.phrase_left -= 1;
                        let blow = usize::from(self.phrase - 1 - self.phrase_left);
                        let gap = WADER_GAPS[self.attacks % WADER_GAPS.len()][blow.min(3)];
                        self.last_hit_tick += gap * u64::from(beat.ticks_per_step());
                        self.strike_note = self.note();
                        self.wind_up_to(&beat);
                    } else {
                        self.phrase_left = 0;
                        if self.attacks.is_multiple_of(2) {
                            w.waves = 1 + self.cracks / 2;
                        }
                        self.state = EnemyState::Cooldown {
                            timer: WADER_RECOVERY,
                        };
                    }
                }
            }
            EnemyState::Cooldown { timer } => {
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            EnemyState::Aim { timer } if timer > 1 => {
                self.state = EnemyState::Aim { timer: timer - 1 };
            }
            EnemyState::Aim { .. } if w.act == Act::Wave => {
                for side in [-1.0, 1.0] {
                    let at = Vec2::new(x + side * 24.0, w.surface);
                    self.loosed.push((Kind::Wave, at, side));
                }
                self.struck_this_tick = true;
                w.waves = w.waves.saturating_sub(1);
                self.state = if w.waves > 0 {
                    self.windup_total = WAVE_AGAIN;
                    EnemyState::Aim { timer: WAVE_AGAIN }
                } else {
                    EnemyState::Cooldown {
                        timer: WADER_RECOVERY,
                    }
                };
            }
            EnemyState::Aim { .. } => {
                let side = if self.entity.facing_right { 1.0 } else { -1.0 };
                //* Right over him it would be on her as it left his hand: from behind his back.
                let reach = if d.abs() < wader::OVERHEAD {
                    -wader::HAND_BEHIND
                } else {
                    wader::HAND_AHEAD
                };
                let from = Vec2::new(x + side * reach, w.surface - 72.0);
                let flight =
                    ((her - from).length() / DROP_SPEED * 45.0).clamp(BALL_FLIGHT.0, BALL_FLIGHT.1);
                self.threw = Some(Throw {
                    from,
                    at: her,
                    ticks: (next_hit_tick(&beat, flight as u64) - beat.tick()) as u16,
                    note: 4,
                    big: true,
                    lump: true,
                });
                self.state = EnemyState::Cooldown {
                    timer: WADER_RECOVERY,
                };
            }
            EnemyState::Staggered { timer } => {
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Staggered { timer: timer - 1 }
                };
            }
            _ => {}
        }
        w.since = if self.struck_this_tick || self.threw.is_some() {
            0
        } else {
            w.since.saturating_add(1)
        };
        if matches!(self.state, EnemyState::Aim { .. }) {
            let near = if d.abs() < wader::OVERHEAD { 1.0 } else { 0.0 };
            w.behind += (near - w.behind) * 0.25;
        }
        let bowed = matches!(self.state, EnemyState::Staggered { .. });
        w.bow += (if bowed { 1.0 } else { 0.0 } - w.bow) * if bowed { 0.16 } else { 0.10 };
        let to = Vec2::new(
            (x + step).clamp(w.lo + 16.0, w.hi - 16.0),
            w.surface - wader::CHEST,
        );
        //* Only for drawing his stride: he is put where he goes.
        self.entity.velocity = Vec2::new((to.x - x) / dt, 0.0);
        self.entity.position = to;
        self.wade = Some(w);
    }

    fn wind_up_to(&mut self, beat: &Beat) {
        let timer = (self.last_hit_tick.saturating_sub(beat.tick())).max(1) as u16;
        self.windup_total = timer;
        self.state = EnemyState::MeleeWindup { timer };
    }

    //? Her blade on the furnace Warden's helm. Bowed, it cracks; upright it only rings.
    //? Returns whether it cracked.
    pub fn crack_helm(&mut self) -> bool {
        self.rung_for = 0;
        if !self.is_staggered() || self.is_kneeling() {
            return false;
        }
        if !self.take_strike() {
            self.state = EnemyState::Cooldown { timer: 34 };
            if let Some(w) = &mut self.wade {
                //* He comes up out of it beating the metal.
                w.waves = 1 + self.cracks / 2;
            }
        }
        true
    }

    //? The shafts' Warden comes in runs of passes, and every crack in its bell makes them
    //? one longer. All of a run must be answered.
    fn start_run(&mut self) {
        if self.enemy_type == EnemyType::Warden {
            self.phrase = WARDEN_PHRASE + self.cracks;
            self.phrase_left = self.phrase;
            self.phrase_parried = 0;
            self.rang_this_tick = true;
        }
    }

    //? Stop at the top, long enough that the pass meets her on a 16th.
    fn rigger_tell(&mut self, h: &Hang, beat: &Beat, her: Vec2, lead: u64) -> EnemyState {
        self.attacks += 1;
        self.strike_note = self.note();
        let way = u64::from(h.ticks_to(her));
        //* Not before its chain has run out to her.
        let hit = next_hit_tick(beat, lead.max(h.ticks_to_run()) + way);
        let timer = (hit - way - beat.tick()).max(1) as u16;
        log::debug!(
            "rigger stops at tick {}, over her at tick {hit}",
            beat.tick()
        );
        self.windup_total = timer;
        EnemyState::MeleeWindup { timer }
    }

    //? Reeling from a parry, then back into the fight.
    pub(crate) fn reel(&mut self, timer: u16) {
        self.entity.velocity.x *= 0.9;
        self.keep_on_platform();
        self.state = if timer <= 1 {
            EnemyState::Approach
        } else {
            EnemyState::Staggered { timer: timer - 1 }
        };
    }

    //? The Bearer (CAST.md): walks her down behind its bell, plants its feet and drives the
    //? bell at her three times. It does not turn once it has started, and is slow to turn
    //? before that.
    fn update_bearer(&mut self, player_pos: Vec2, walls: &[AABB], move_db: &MoveDatabase) {
        let Some(beat) = self.beat else {
            return;
        };
        let dx = player_pos.x - self.entity.position.x;
        let distance = dx.abs();
        let vertical = (player_pos.y - self.entity.position.y).abs();
        let now = beat.tick();
        let planted = matches!(
            self.state,
            EnemyState::Attacking | EnemyState::MeleeWindup { .. }
        );
        let ahead = (dx > 0.0) == self.entity.facing_right;
        if ahead || !self.fighting() {
            self.behind = 0;
        } else if !planted {
            self.behind += 1;
            if self.behind >= BEARER_TURN {
                self.behind = 0;
                self.entity.facing_right = dx > 0.0;
            }
        }
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.patrol();
                if vertical < BEARER_VERTICAL
                    && (distance < HEAR_RANGE || ahead && distance < BEARER_AGGRO)
                    && check_line_of_sight(self.entity.position, player_pos, walls)
                {
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                self.entity.velocity.x = 0.0;
                if distance > BEARER_AGGRO * 1.7 || vertical > BEARER_VERTICAL * 2.5 {
                    self.patrol_wait = PATROL_PAUSE;
                    self.state = EnemyState::Patrol {
                        direction: if self.entity.facing_right { 1 } else { -1 },
                    };
                } else if !ahead {
                    //* Turning: feet still.
                } else if distance > BEARER_REACH {
                    self.entity.velocity.x = dx.signum() * BEARER_SPEED;
                    self.keep_on_platform();
                } else if vertical < BEARER_VERTICAL {
                    self.state = EnemyState::Ready {
                        hit_tick: next_hit_tick(&beat, BEARER_TELL),
                    };
                }
            }
            EnemyState::Ready { hit_tick } => {
                self.entity.velocity.x = 0.0;
                self.attacks += 1;
                self.phrase_left = self.phrase;
                self.phrase_parried = 0;
                self.strike_note = self.note();
                self.last_hit_tick = hit_tick;
                let startup = move_db.get(MoveId::AttackHorizontal).startup_frames as u64;
                let timer = (hit_tick + 1)
                    .saturating_sub(startup)
                    .saturating_sub(now)
                    .max(1) as u16;
                log::debug!("bearer plants its feet at tick {now}, blows from tick {hit_tick}");
                self.windup_total = timer;
                self.state = EnemyState::MeleeWindup { timer };
            }
            EnemyState::MeleeWindup { timer } => {
                self.entity.velocity.x = 0.0;
                if timer <= 1 {
                    fsm::begin_move(&mut self.entity.combat, MoveId::AttackHorizontal, move_db);
                    self.state = EnemyState::Attacking;
                } else {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                }
            }
            //? It steps in behind each blow, so backing off one pace is not enough.
            EnemyState::Attacking => {
                let on = if self.entity.facing_right { 1.0 } else { -1.0 };
                self.entity.velocity.x = if distance > BEARER_REACH - 4.0 && ahead {
                    on * BEARER_SPEED
                } else {
                    0.0
                };
                self.keep_on_platform();
            }
            EnemyState::Cooldown { timer } => {
                self.entity.velocity.x = 0.0;
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            EnemyState::Staggered { timer } => self.reel(timer),
            EnemyState::Aim { .. } | EnemyState::Kneeling | EnemyState::Dead => {}
        }
    }

    //? Noticed her and fighting (not walking its stretch, not down).
    pub fn fighting(&self) -> bool {
        !matches!(
            self.state,
            EnemyState::Idle
                | EnemyState::Patrol { .. }
                | EnemyState::Staggered { .. }
                | EnemyState::Kneeling
                | EnemyState::Dead
        )
    }

    //? Walk up and down its stretch: within PATROL_RANGE of where it started, never off its
    //? platform or into a wall, standing a moment at each end.
    pub(crate) fn patrol(&mut self) {
        let direction = match self.state {
            EnemyState::Patrol { direction } => direction,
            _ => {
                let d = if self.entity.facing_right { 1 } else { -1 };
                self.state = EnemyState::Patrol { direction: d };
                d
            }
        };
        if self.patrol_wait > 0 {
            self.patrol_wait -= 1;
            self.entity.velocity.x = 0.0;
            return;
        }
        let speed = match self.enemy_type {
            EnemyType::Warden | EnemyType::Bearer | EnemyType::Stoker => PATROL_SPEED * 0.8,
            _ => PATROL_SPEED,
        };
        self.entity.facing_right = direction > 0;
        self.entity.velocity.x = direction as f32 * speed;
        let from_home = self.entity.position.x - self.spawn_position.x;
        let at_edge = self.spawn_platform.is_some_and(|p| {
            let half = ENEMY_WIDTH / 2.0;
            let x = self.entity.position.x;
            (direction < 0 && x - half <= p.min().x + 2.0)
                || (direction > 0 && x + half >= p.max().x - 2.0)
        });
        let blocked = (direction > 0 && self.entity.touching_wall_right)
            || (direction < 0 && self.entity.touching_wall_left);
        if at_edge || blocked || from_home * direction as f32 > PATROL_RANGE {
            self.entity.velocity.x = 0.0;
            self.patrol_wait = PATROL_PAUSE;
            self.state = EnemyState::Patrol {
                direction: -direction,
            };
        }
    }

    //? The player's parry met this enemy's strike.
    pub fn on_parried(&mut self) -> Parried {
        self.answered = true;
        self.rung_for = 0;
        if self.founder.is_some() {
            return self.met_founder();
        }
        if self.duel.is_some() {
            return self.met_blow();
        }
        if self.enemy_type == EnemyType::Moulder && self.mould {
            self.break_mould();
            return Parried::InPhrase;
        }
        if !matches!(self.enemy_type, EnemyType::Warden | EnemyType::Bearer) {
            self.enter_stagger();
            return Parried::Staggered;
        }
        self.phrase_parried += 1;
        if self.phrase_parried < self.phrase {
            return Parried::InPhrase;
        }
        //? A whole phrase answered.
        self.phrase_left = 0;
        self.enter_stagger();
        Parried::Opened
    }

    //? Her long note goes through it. It opens like an answered phrase; nothing it wears or
    //? stands in keeps a sound out. Returns whether it was felt: not by one already down, nor
    //? by a Warden who is not fighting her yet.
    pub fn hear_note(&mut self, from: Vec2) -> bool {
        let boss = self.enemy_type == EnemyType::Warden;
        let leaps = matches!(
            self.founder.map(|f| f.stage),
            Some(crate::founder::Stage::Leap { .. } | crate::founder::Stage::Rope)
        );
        if !self.is_alive()
            || self.is_kneeling()
            || self.is_staggered()
            || boss && (!self.fighting() || leaps)
        {
            return false;
        }
        self.answered = true;
        self.rung_for = 0;
        if self.mould {
            self.break_mould();
        }
        self.entity.facing_right = from.x > self.entity.position.x;
        self.enter_stagger();
        true
    }

    //? What it threw came back to it. The furnaces' Warden shrugs it off: only his hammer's
    //? blows count toward a phrase.
    pub fn on_returned(&mut self) -> Parried {
        if self.wade.is_some() {
            return Parried::InPhrase;
        }
        self.on_parried()
    }

    //? Whether a strike from the player bites wherever she stands: always on a Ringer or a
    //? Caster, on a Warden or a Bearer only while it is staggered.
    pub fn can_be_struck(&self) -> bool {
        if self.wade.is_some() {
            return false;
        }
        if self.enemy_type == EnemyType::Moulder {
            //* Out of its mould it is too quick, but for a moment after its own blow.
            let spent = matches!(self.state, EnemyState::Cooldown { .. }) && self.emerging == 0;
            return !self.mould && (self.is_staggered() || spent);
        }
        !matches!(
            self.enemy_type,
            EnemyType::Warden | EnemyType::Bearer | EnemyType::Stoker
        ) || self.is_staggered()
    }

    //? The same, struck from `x`: a Bearer's back is bare.
    pub fn can_be_struck_from(&self, x: f32) -> bool {
        let behind = (x > self.entity.position.x) != self.entity.facing_right;
        self.can_be_struck() || self.enemy_type == EnemyType::Bearer && behind
    }

    //? Whether a strike from `x` carries her to it: staggered, or a Bearer she has dashed
    //? behind while it was driving at where she had been.
    pub fn is_open_to(&self, x: f32) -> bool {
        self.can_be_struck_from(x)
            && (self.is_staggered()
                || self.enemy_type == EnemyType::Bearer
                    && matches!(
                        self.state,
                        EnemyState::Attacking | EnemyState::MeleeWindup { .. }
                    ))
    }

    //? Where her hook takes hold of it.
    pub fn hook_point(&self) -> Vec2 {
        self.hang.map_or(self.entity.position, |h| h.feet())
    }

    //? One of the foundry's workers (not an enemy from the old game).
    pub fn is_worker(&self) -> bool {
        matches!(
            self.enemy_type,
            EnemyType::Ringer
                | EnemyType::Caster
                | EnemyType::Bearer
                | EnemyType::Stoker
                | EnemyType::Moulder
                | EnemyType::Rigger
                | EnemyType::Warden
        )
    }

    //? How wide the drawn body is, for what she cannot walk through.
    pub fn body_width(&self) -> f32 {
        match self.enemy_type {
            EnemyType::Warden if self.duel.is_some() => 20.0,
            EnemyType::Warden if self.founder.is_some() => 40.0,
            EnemyType::Warden => 28.0,
            EnemyType::Bearer | EnemyType::Stoker => 24.0,
            EnemyType::Moulder if self.mould => 30.0,
            _ => 20.0,
        }
    }

    //? Blows it takes to beat a Warden, or the founder.
    pub fn blows(&self) -> u8 {
        if self.founder.is_some() {
            crate::founder::BLOWS
        } else {
            WARDEN_BLOWS
        }
    }

    //? Beaten and left alive: nothing more to fight.
    pub fn is_kneeling(&self) -> bool {
        self.state == EnemyState::Kneeling
    }

    //? A Warden gives up: back where she left it, or as its last blow lands.
    pub fn kneel(&mut self) {
        self.kill();
        self.cracks = WARDEN_BLOWS;
        self.state = EnemyState::Kneeling;
    }

    //? A strike that bites. A Ringer falls; a Warden takes a crack and is back on guard,
    //? until the last one brings it to its knees. Returns whether that ended it.
    pub fn take_strike(&mut self) -> bool {
        if self.founder.is_some() {
            return self.strike_founder();
        }
        if self.enemy_type == EnemyType::Warden && self.cracks + 1 < WARDEN_BLOWS {
            self.cracks += 1;
            self.state = EnemyState::Cooldown {
                timer: WARDEN_RECOVERY,
            };
            return false;
        }
        if self.enemy_type == EnemyType::Warden {
            self.kneel();
        } else {
            self.kill();
        }
        true
    }

    //? The note the blow now starting rings if it is parried.
    pub(crate) fn note(&self) -> u8 {
        let place = usize::from(self.phrase.saturating_sub(self.phrase_left));
        match self.enemy_type {
            EnemyType::Warden if self.phrase == HALL_PHRASE => HALL_NOTES[place.min(3)],
            EnemyType::Warden => WARDEN_NOTES[place.min(2)],
            EnemyType::Bearer => BEARER_NOTES[place.min(2)],
            EnemyType::Rigger => RIGGER_NOTES[self.attacks % RIGGER_NOTES.len()],
            EnemyType::Caster => CASTER_NOTES[self.attacks % CASTER_NOTES.len()],
            _ => RINGER_NOTES[self.attacks % RINGER_NOTES.len()],
        }
    }

    //? Stop at the edges of the platform the enemy stands on.
    pub(crate) fn keep_on_platform(&mut self) {
        if let Some(platform) = self.spawn_platform {
            let half = ENEMY_WIDTH / 2.0;
            let x = self.entity.position.x;
            if (x - half <= platform.min().x && self.entity.velocity.x < 0.0)
                || (x + half >= platform.max().x && self.entity.velocity.x > 0.0)
            {
                self.entity.velocity.x = 0.0;
            }
        }
    }

    fn update_ai(
        &mut self,
        player_pos: Vec2,
        platforms: &[AABB],
        walls: &[AABB],
        wall_grid: Option<&mut SpatialGrid>,
        move_db: &MoveDatabase,
    ) -> Option<ShootEvent> {
        let distance = (player_pos.x - self.entity.position.x).abs();
        let vertical_dist = (player_pos.y - self.entity.position.y).abs();

        //* Face the player when in aggro range
        if distance < self.config.aggro_range {
            self.entity.facing_right = player_pos.x > self.entity.position.x;
        }

        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                //? Check for aggro: in range + LOS clear
                let in_range = distance < self.config.aggro_range;
                let has_los = in_range
                    && if let Some(grid) = wall_grid {
                        check_line_of_sight_broadphase(
                            self.entity.position,
                            player_pos,
                            walls,
                            grid,
                        )
                    } else {
                        check_line_of_sight(self.entity.position, player_pos, walls)
                    };

                if in_range && has_los {
                    //? Melee punish: player too close
                    if distance < self.config.melee_range && vertical_dist < ENEMY_HEIGHT {
                        self.entity.velocity.x = 0.0;
                        self.state = EnemyState::MeleeWindup {
                            timer: config::scale_ticks(ENEMY_MELEE_WINDUP_TICKS, self.tick_rate),
                        };
                        return None;
                    }

                    //? Ranged: enter Aim
                    if self.config.aim_ticks > 0 {
                        self.entity.velocity.x = 0.0;
                        self.state = EnemyState::Aim {
                            timer: config::scale_ticks(self.config.aim_ticks, self.tick_rate),
                        };
                        return None;
                    }
                }

                //? No threat: patrol (movement + ledge tethering)
                if let EnemyState::Patrol { direction } = self.state {
                    self.entity.velocity.x = self.config.patrol_speed * direction as f32;
                    if self.should_reverse(direction, platforms) {
                        self.state = EnemyState::Patrol {
                            direction: -direction,
                        };
                        self.entity.velocity.x = 0.0;
                    }
                } else {
                    //? Idle → start patrolling
                    self.entity.velocity.x = 0.0;
                    if self.config.patrol_speed > 0.0 {
                        self.state = EnemyState::Patrol {
                            direction: if self.entity.facing_right { 1 } else { -1 },
                        };
                    }
                }
            }

            EnemyState::Attacking => {
                self.entity.velocity.x = 0.0;
            }

            EnemyState::Aim { timer } => {
                self.entity.velocity.x = 0.0;
                if timer <= 1 {
                    //? Build a ShootEvent and transition to Cooldown.
                    let flip = if self.entity.facing_right { 1.0 } else { -1.0 };
                    let origin =
                        self.entity.position + Vec2::new((ENEMY_WIDTH / 2.0 + 2.0) * flip, 0.0);

                    self.state = EnemyState::Cooldown {
                        timer: config::scale_ticks(SHOOT_COOLDOWN, self.tick_rate),
                    };

                    return Some(ShootEvent {
                        origin,
                        target: player_pos,
                        speed: projectile::PROJECTILE_SPEED,
                        color: self.config.accent_color,
                    });
                } else {
                    self.state = EnemyState::Aim { timer: timer - 1 };
                }
            }

            EnemyState::MeleeWindup { timer } => {
                self.entity.velocity.x = 0.0;
                if timer <= 1 {
                    //? Execute melee attack via combat FSM
                    fsm::begin_move(&mut self.entity.combat, MoveId::AttackHorizontal, move_db);
                    self.state = EnemyState::Attacking;
                } else {
                    self.state = EnemyState::MeleeWindup { timer: timer - 1 };
                }
            }

            EnemyState::Cooldown { timer } => {
                self.entity.velocity.x = 0.0;
                if timer <= 1 {
                    self.state = EnemyState::Idle;
                } else {
                    self.state = EnemyState::Cooldown { timer: timer - 1 };
                }
            }

            EnemyState::Staggered { timer } => {
                self.entity.velocity.x *= 0.9;
                self.keep_on_platform();
                if timer <= 1 {
                    self.state = EnemyState::Idle;
                } else {
                    self.state = EnemyState::Staggered { timer: timer - 1 };
                }
            }

            EnemyState::Dead
            | EnemyState::Kneeling
            | EnemyState::Approach
            | EnemyState::Ready { .. } => {}
        }
        None
    }

    fn should_reverse(&self, direction: i8, platforms: &[AABB]) -> bool {
        let half_w = ENEMY_WIDTH / 2.0;
        let half_h = ENEMY_HEIGHT / 2.0;
        let probe_x =
            self.entity.position.x + (half_w + ENEMY_LEDGE_SENSOR_SIZE) * direction as f32;
        let probe_y = self.entity.position.y + half_h + 1.0;
        let sensor = AABB::new(
            Vec2::new(probe_x, probe_y),
            Vec2::new(ENEMY_LEDGE_SENSOR_SIZE, ENEMY_LEDGE_SENSOR_SIZE),
        );

        let has_floor = platforms.iter().any(|p| sensor.check_collision(p));
        if !has_floor {
            return true;
        }

        if (direction > 0 && self.entity.touching_wall_right)
            || (direction < 0 && self.entity.touching_wall_left)
        {
            return true;
        }

        false
    }

    //? Stagger this enemy (called when player parries their projectile).
    pub fn enter_stagger(&mut self) {
        //? Interrupt any current action
        self.entity.combat.phase = CombatPhase::Idle;
        self.entity.combat.current_move = None;
        self.entity.combat.frame_timer = 0;
        entity::despawn_hitbox(&mut self.entity);
        //? Thrown back, away from where it faces (the player).
        let back = if self.entity.facing_right { -1.0 } else { 1.0 };
        let knock = match self.enemy_type {
            EnemyType::Warden => STAGGER_KNOCKBACK * 0.5,
            EnemyType::Bearer => STAGGER_KNOCKBACK * 0.3,
            _ => STAGGER_KNOCKBACK,
        };
        self.entity.velocity.x = back * knock;
        self.phrase_left = 0;
        if let Some(h) = &mut self.hang {
            h.knocked();
        }

        //* One on a chain swings out of reach and has to be gone after.
        let reach = if self.hang.is_some() { 50 } else { 0 };
        let ticks = match self.wade {
            Some(_) => WADER_BOWED,
            None => self.config.stagger_ticks + reach,
        };
        let timer = config::scale_ticks(ticks, self.tick_rate);
        self.stagger_total = timer.max(1);
        self.state = EnemyState::Staggered { timer };
    }

    //? Struck on the helm from above: it reels where it stands, about as long as she is in
    //? the air. Never longer than a parry's stagger, and a parry's is not cut short by it.
    //? A Warden's helm only rings.
    pub fn ring_helm(&mut self) {
        self.rung_for = 0;
        if self.enemy_type == EnemyType::Moulder && (self.mould || self.emerging > 0) {
            if self.mould {
                self.break_mould();
            }
            return;
        }
        //* The furnace's lid slams and the fire chokes: the only way to open a Stoker.
        let ticks = if self.enemy_type == EnemyType::Stoker {
            STOKER_STAGGER_TICKS
        } else {
            HELM_TICKS
        };
        let short = config::scale_ticks(ticks, self.tick_rate);
        let already = matches!(self.state, EnemyState::Staggered { timer } if timer >= short);
        if self.enemy_type == EnemyType::Warden || already {
            return;
        }
        self.enter_stagger();
        self.entity.velocity.x = 0.0;
        self.stagger_total = short;
        self.state = EnemyState::Staggered { timer: short };
    }

    //? Kill this enemy (called on player execute attack).
    pub fn kill(&mut self) {
        self.entity.combat.phase = CombatPhase::Idle;
        self.entity.combat.current_move = None;
        entity::despawn_hitbox(&mut self.entity);
        self.entity.velocity = Vec2::ZERO;
        self.state = EnemyState::Dead;
        self.death_flash_timer = config::scale_ticks(6, self.tick_rate);
    }

    //? A worker that has noticed the player and is fighting.
    pub fn in_fight(&self) -> bool {
        self.is_worker()
            && matches!(
                self.state,
                EnemyState::Approach
                    | EnemyState::Ready { .. }
                    | EnemyState::Aim { .. }
                    | EnemyState::MeleeWindup { .. }
                    | EnemyState::Attacking
                    | EnemyState::Cooldown { .. }
                    | EnemyState::Staggered { .. }
            )
    }

    pub fn is_alive(&self) -> bool {
        self.state != EnemyState::Dead
    }

    pub fn is_staggered(&self) -> bool {
        matches!(self.state, EnemyState::Staggered { .. })
    }

    //? Freeze stagger timer at max. helps keeps enemy staggered while player is grappling to them.
    //* Held a little way in, past the white flash of the parry.
    pub fn freeze_stagger(&mut self) {
        let held = (u32::from(self.stagger_total) * 4 / 5) as u16;
        if let EnemyState::Staggered { ref mut timer } = self.state {
            *timer = held.max(1);
        }
    }

    pub fn set_tick_rate(&mut self, tick_rate: u32) {
        self.tick_rate = tick_rate;
    }
}

//? Line of sight check: returns false if any wall blocks the view from `from` to `to`.
pub fn check_line_of_sight(from: Vec2, to: Vec2, walls: &[AABB]) -> bool {
    let diff = to - from;
    let dist = diff.length();
    if dist < 1.0 {
        return true;
    }
    let steps = (dist / 4.0) as usize + 1;
    let probe_size = Vec2::new(2.0, 2.0);

    for i in 1..steps {
        let t = i as f32 / steps as f32;
        let point = from + diff * t;
        let probe = AABB::new(point, probe_size);
        for wall in walls {
            if probe.check_collision(wall) {
                return false; //* Wall blocks LOS
            }
        }
    }
    true
}

pub fn check_line_of_sight_broadphase(
    from: Vec2,
    to: Vec2,
    walls: &[AABB],
    wall_grid: &mut SpatialGrid,
) -> bool {
    let diff = to - from;
    let dist = diff.length();
    if dist < 1.0 {
        return true;
    }
    let steps = (dist / 4.0) as usize + 1;
    let probe_size = Vec2::new(2.0, 2.0);

    for i in 1..steps {
        let t = i as f32 / steps as f32;
        let point = from + diff * t;
        let probe = AABB::new(point, probe_size);
        for &wall_index in wall_grid.query(&probe) {
            let Some(wall) = walls.get(wall_index) else {
                continue;
            };
            if probe.check_collision(wall) {
                return false;
            }
        }
    }
    true
}

//? Render the enemy as a colored rectangle with type-based accent.
pub fn render_enemy(ctx: &mut engine::Context<JourneyAction>, enemy: &Enemy) {
    if !enemy.is_alive() {
        if enemy.death_flash_timer > 0 {
            let half = Vec2::new(ENEMY_WIDTH / 2.0, ENEMY_HEIGHT / 2.0);
            let top_left = enemy.entity.position - half;
            let t = enemy.death_flash_timer as f32 / 6.0;
            let flash_a = t.clamp(0.0, 1.0);
            ctx.draw_rect(
                top_left,
                Vec2::new(ENEMY_WIDTH, ENEMY_HEIGHT),
                [1.0, 0.15, 0.1, flash_a],
            );
        }
        return;
    }
    let half = Vec2::new(ENEMY_WIDTH / 2.0, ENEMY_HEIGHT / 2.0);
    let top_left = enemy.entity.position - half;

    //* State-based color modulation on top of type accent
    let color = match enemy.state {
        EnemyState::Staggered { .. } => [1.0, 0.15, 0.1, 0.9], //* #ff4d00
        EnemyState::MeleeWindup { .. } => [1.0, 1.0, 1.0, 0.9], //* Bright white flash
        EnemyState::Attacking => enemy.config.accent_color,
        EnemyState::Aim { .. } => {
            //* Pulsing aim indicator
            let pulse = 0.7 + 0.3 * (enemy.config.aim_ticks as f32 * 0.3).sin().abs();
            [
                enemy.config.accent_color[0] * pulse,
                enemy.config.accent_color[1] * pulse,
                enemy.config.accent_color[2] * pulse,
                0.9,
            ]
        }
        _ => enemy.config.accent_color,
    };

    ctx.draw_rect(top_left, Vec2::new(ENEMY_WIDTH, ENEMY_HEIGHT), color);

    //? Aim indicator: colored dot at bullet spawn point
    if let EnemyState::Aim { .. } = enemy.state {
        let flip = if enemy.entity.facing_right { 1.0 } else { -1.0 };
        let dot_pos = enemy.entity.position + Vec2::new((ENEMY_WIDTH / 2.0 + 4.0) * flip, 0.0);
        let dot_size = 4.0;
        ctx.draw_rect(
            dot_pos - Vec2::new(dot_size / 2.0, dot_size / 2.0),
            Vec2::new(dot_size, dot_size),
            [1.0, 1.0, 1.0, 0.9], //* Bright white dot
        );
    }
}

//? Render color-coded debug boxes for an entity.
pub fn render_debug_boxes(ctx: &mut engine::Context<JourneyAction>, entity: &Entity) {
    let t = 1.0; //* outline thickness

    //* Green: pushbox
    let pb = entity.pushbox();
    let pb_pos = pb.top_left();
    draw_outline(ctx, pb_pos, pb.size, [0.0, 1.0, 0.0, 0.8], t);

    //* Blue: hurtbox (semi-transparent fill + outline)
    let hb = entity.hurtbox();
    let hb_pos = hb.top_left();
    ctx.draw_rect_layer(
        engine::RenderLayer::Debug,
        hb_pos,
        hb.size,
        [0.0, 0.3, 1.0, 0.15],
    );
    draw_outline(ctx, hb_pos, hb.size, [0.0, 0.3, 1.0, 0.6], t);

    //* Red: active hitbox
    if let Some(ref volume) = entity.hitbox_volume {
        let hitbox_aabb = volume.world_aabb(entity.position, entity.facing_right);
        let hit_pos = hitbox_aabb.top_left();
        ctx.draw_rect_layer(
            engine::RenderLayer::Debug,
            hit_pos,
            hitbox_aabb.size,
            [1.0, 0.0, 0.0, 0.3],
        );
        draw_outline(ctx, hit_pos, hitbox_aabb.size, [1.0, 0.0, 0.0, 1.0], t);
    }

    //* Yellow: parry shield (catches both sides)
    if entity.combat.current_move == Some(MoveId::Parry)
        && entity.combat.phase == CombatPhase::Active
    {
        let parry_size = Vec2::new(PARRY_BOX_WIDTH, PARRY_BOX_HEIGHT);
        let parry_center = entity.position;
        let parry_pos = parry_center - parry_size / 2.0;
        ctx.draw_rect_layer(
            engine::RenderLayer::Debug,
            parry_pos,
            parry_size,
            [1.0, 1.0, 0.0, 0.25],
        );
        draw_outline(ctx, parry_pos, parry_size, [1.0, 1.0, 0.0, 1.0], t);
    }
}

fn draw_outline(
    ctx: &mut engine::Context<JourneyAction>,
    pos: Vec2,
    size: Vec2,
    color: [f32; 4],
    t: f32,
) {
    ctx.draw_rect_layer(engine::RenderLayer::Debug, pos, Vec2::new(size.x, t), color); //* top
    ctx.draw_rect_layer(
        engine::RenderLayer::Debug,
        pos + Vec2::new(0.0, size.y - t),
        Vec2::new(size.x, t),
        color,
    ); //* bottom
    ctx.draw_rect_layer(engine::RenderLayer::Debug, pos, Vec2::new(t, size.y), color); //* left
    ctx.draw_rect_layer(
        engine::RenderLayer::Debug,
        pos + Vec2::new(size.x - t, 0.0),
        Vec2::new(t, size.y),
        color,
    ); //* right
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_platform() -> AABB {
        //? A 200px wide floor at y=200
        AABB::new(Vec2::new(100.0, 200.0), Vec2::new(200.0, 16.0))
    }

    #[test]
    fn enemy_starts_idle_with_1hp() {
        let e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        assert_eq!(e.state, EnemyState::Idle);
        assert!((e.entity.health.max - 1.0).abs() < f32::EPSILON);
        assert!(e.is_alive());
    }

    #[test]
    fn enemy_type_configs_differ() {
        let grunt = EnemyConfig::for_type(EnemyType::Grunt);
        let sniper = EnemyConfig::for_type(EnemyType::Sniper);
        let ronin = EnemyConfig::for_type(EnemyType::Ronin);

        assert!(grunt.patrol_speed > 0.0);
        assert_eq!(sniper.patrol_speed, 0.0); //* Snipers are static
        assert!(ronin.aggro_range < grunt.aggro_range); //* Ronin is close-range
    }

    #[test]
    fn enemy_binds_to_platform() {
        let platform = make_platform();
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        e.bind_to_platform(&[platform]);
        assert!(e.spawn_platform.is_some());
    }

    #[test]
    fn a_worker_over_a_channel_keeps_to_its_island() {
        let island = AABB::from_top_left(Vec2::new(0.0, 200.0), Vec2::new(112.0, 112.0));
        let channel = AABB::from_top_left(Vec2::new(-400.0, 296.0), Vec2::new(900.0, 64.0));
        //* Placed as a level places it: a tile and a half over the floor.
        let mut e = Enemy::new(Vec2::new(56.0, 176.0), EnemyType::Ringer);
        e.bind_to_platform(&[channel, island]);
        assert_eq!(e.spawn_platform.map(|p| p.min().y), Some(200.0));
    }

    #[test]
    fn ledge_detection_reverses_patrol() {
        let platform = make_platform();
        let platforms = [platform];
        //? Platform spans x=0..200 (center=100, half_width=100)
        let mut e = Enemy::new(Vec2::new(199.0, 180.0), EnemyType::Grunt);
        e.bind_to_platform(&platforms);
        e.entity.is_grounded = true;
        e.state = EnemyState::Patrol { direction: 1 };

        assert!(e.should_reverse(1, &platforms)); //* At x=199, near right edge, ledge sensor should detect drop-off
        assert!(!e.should_reverse(-1, &platforms)); //* But looking left should be fine (floor exists that way)
    }

    #[test]
    fn wall_contact_reverses_patrol() {
        let platform = make_platform();
        let platforms = [platform];
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        e.entity.touching_wall_right = true;
        assert!(e.should_reverse(1, &platforms));
        assert!(!e.should_reverse(-1, &platforms));
    }

    #[test]
    fn stagger_throws_the_enemy_back_from_where_it_faced() {
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        e.entity.facing_right = true;
        e.entity.velocity.x = 100.0;
        e.enter_stagger();
        assert!(e.is_staggered());
        assert!(
            e.entity.velocity.x < 0.0,
            "thrown back: {}",
            e.entity.velocity.x
        );
    }

    //? A fight beside a player who stands still: the ticks of each tell and each blow.
    fn fight(kind: EnemyType, db: &MoveDatabase, gap: f32, ticks: u32) -> (Vec<u64>, Vec<u64>) {
        let mut beat = Beat::new(100);
        let floor = AABB::new(Vec2::new(100.0, 200.0), Vec2::new(400.0, 16.0));
        let mut e = Enemy::new(Vec2::new(100.0, 176.0), kind);
        e.bind_to_platform(&[floor]);
        let (mut tells, mut hits) = (Vec::new(), Vec::new());
        let mut telling = false;
        for _ in 0..ticks {
            beat.advance();
            e.beat = Some(beat);
            let player = Vec2::new(e.entity.position.x + gap, e.entity.position.y);
            e.fixed_update(1.0 / 60.0, player, &[floor], &[], 2000.0, 800.0, db, 60);
            let now_telling = matches!(e.state, EnemyState::MeleeWindup { .. });
            if now_telling && !telling {
                tells.push(beat.tick());
            }
            telling = now_telling;
            if e.struck_this_tick {
                hits.push(beat.tick());
            }
        }
        (tells, hits)
    }

    //? CAST.md: a Ringer in reach starts at once, its tell is long enough to read, its
    //? blows land on 16ths, and it never stands waiting for a beat.
    #[test]
    fn ringer_presses_without_waiting_and_lands_on_sixteenths() {
        let (tells, hits) = fight(EnemyType::Ringer, &MoveDatabase::enemies(), 20.0, 600);
        assert!(tells[0] <= 6, "first tell at {}", tells[0]);
        assert!(hits[0] - tells[0] >= RINGER_TELL - 1, "{tells:?} {hits:?}");
        assert!(hits.iter().all(|h| h % 9 == 0), "{hits:?}");
        assert!(hits.len() >= 9, "only {} blows in ten seconds", hits.len());
        let gaps: Vec<u64> = hits.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.contains(&27), "no double: {gaps:?}");
        assert!(gaps.iter().all(|&g| g <= 72), "stood waiting: {gaps:?}");
    }

    //? CAST.md: the Warden's bell rings, then three blows whose spacing changes by phrase.
    #[test]
    fn warden_phrases_start_at_once_and_vary() {
        let (tells, hits) = fight(EnemyType::Warden, &MoveDatabase::warden(), 30.0, 900);
        assert!(tells[0] <= 6, "first tell at {}", tells[0]);
        assert!(hits[0] - tells[0] >= WARDEN_TELL - 1);
        assert!(hits.len() >= 9, "{hits:?}");
        let spacing = |n: usize| {
            [
                hits[n * 3 + 1] - hits[n * 3],
                hits[n * 3 + 2] - hits[n * 3 + 1],
            ]
        };
        assert_ne!(spacing(0), spacing(1));
        assert_ne!(spacing(1), spacing(2));
        assert!(hits[3] - hits[2] <= 100, "stood waiting: {hits:?}");
    }

    //? The hall's Warden: four blows to a phrase, and all four must be answered.
    #[test]
    fn the_hall_warden_strikes_four_times_a_phrase() {
        let mut beat = Beat::new(90);
        let floor = AABB::new(Vec2::new(100.0, 200.0), Vec2::new(400.0, 16.0));
        let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Warden);
        e.phrase = HALL_PHRASE;
        e.bind_to_platform(&[floor]);
        let db = MoveDatabase::warden();
        let mut blows = Vec::new();
        let mut bells = 0;
        while bells < 3 {
            beat.advance();
            e.beat = Some(beat);
            let her = e.entity.position + Vec2::new(30.0, 0.0);
            e.fixed_update(1.0 / 60.0, her, &[floor], &[], 2000.0, 800.0, &db, 60);
            bells += usize::from(e.rang_this_tick);
            if e.struck_this_tick {
                blows.push(beat.tick());
            }
        }
        assert_eq!(blows.len(), 8);
        assert!(blows.iter().all(|t| t % 10 == 0), "{blows:?}");
        for _ in 0..3 {
            assert_eq!(e.on_parried(), Parried::InPhrase);
        }
        assert_eq!(e.on_parried(), Parried::Opened);
    }

    //? The parry window, measured against a Ringer's real swing: pressed on any of the 8
    //? ticks up to the blow it answers; earlier, or after, it does not.
    #[test]
    fn a_parry_answers_a_blow_for_eight_ticks() {
        let floor = AABB::new(Vec2::new(100.0, 200.0), Vec2::new(400.0, 16.0));
        let (workers, hers) = (MoveDatabase::enemies(), MoveDatabase::default());
        let answered = |early: i64| {
            let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Ringer);
            e.bind_to_platform(&[floor]);
            e.entity.facing_right = true;
            e.state = EnemyState::Approach;
            let mut her = Entity::new(e.entity.position + Vec2::new(20.0, 0.0), Vec2::ONE, 1.0);
            let mut beat = Beat::new(100);
            let mut until = None;
            for _ in 0..200 {
                beat.advance();
                e.beat = Some(beat);
                if let EnemyState::Ready { hit_tick } = e.state {
                    until = Some(hit_tick as i64);
                }
                if until.is_some_and(|hit| beat.tick() as i64 == hit - early) {
                    fsm::begin_move(&mut her.combat, MoveId::Parry, &hers);
                } else if !her.combat.is_idle() {
                    fsm::advance_combat_fsm(&mut her.combat, &hers);
                }
                let at = her.position;
                e.fixed_update(1.0 / 60.0, at, &[floor], &[], 2000.0, 800.0, &workers, 60);
                let guard = her.combat.current_move == Some(MoveId::Parry)
                    && her.combat.phase == CombatPhase::Active;
                if guard && entity::swing_meets_parry(&e.entity, &projectile::parry_aabb(&her)) {
                    return true;
                }
                if e.struck_this_tick {
                    return false; //* it landed
                }
            }
            panic!("no blow came");
        };
        let caught: Vec<i64> = (-3..14).filter(|&t| answered(t)).collect();
        assert_eq!(caught, (0..8).collect::<Vec<_>>());
    }

    //? Every blow can be answered: the next never comes before she is out of her last parry,
    //? the freeze of meeting it included.
    #[test]
    fn no_blow_comes_faster_than_she_can_parry() {
        const PARRY_HITSTOP: u64 = 5;
        const EARLY: u64 = 4;
        let parry = MoveDatabase::default().get(MoveId::Parry).total_frames() as u64;
        let slowest = parry + PARRY_HITSTOP;
        let gaps = WARDEN_GAPS.iter().chain(&BEARER_GAPS).chain(&HALL_GAPS);
        let shortest = gaps.flatten().filter(|g| **g > 0).min().unwrap();
        //* At the fastest tempo a floor has so far: 100 BPM, 9 ticks to a 16th.
        for gap in [*shortest, RINGER_DOUBLE_GAP] {
            assert!(gap * 9 + EARLY > slowest, "{gap} 16ths, {slowest} ticks");
        }
    }

    //? Every pass bites: standing anywhere in its way she is hit on the way there and on the
    //? way back, and again after it has been stunned.
    #[test]
    fn a_swing_hits_both_ways_and_after_a_stagger() {
        for kind in [EnemyType::Rigger, EnemyType::Warden] {
            let db = if kind == EnemyType::Warden {
                MoveDatabase::warden()
            } else {
                MoveDatabase::enemies()
            };
            let floor = AABB::new(Vec2::new(400.0, 440.0), Vec2::new(1200.0, 40.0));
            for x in [330.0, 355.0, 380.0, 400.0, 420.0, 445.0, 470.0] {
                let mut beat = Beat::new(75);
                let mut e = Enemy::new(Vec2::new(400.0, 300.0), kind);
                e.hang = Some(Hang::new(Vec2::new(400.0, 300.0), 210.0));
                let her = Entity::new(Vec2::new(x, 408.0), Vec2::new(8.0, 24.0), 1.0);
                let (mut hit, mut missed) = (Vec::new(), Vec::new());
                let (mut going, mut touched) = (false, false);
                for t in 0..2400 {
                    beat.advance();
                    e.beat = Some(beat);
                    if t == 900 {
                        e.entity.hit_landed = true;
                        e.enter_stagger();
                        going = false;
                    }
                    let dt = 1.0 / 60.0;
                    e.fixed_update(dt, her.position, &[floor], &[], 1760.0, 640.0, &db, 60);
                    let now = e.state == EnemyState::Attacking;
                    if now && entity::check_hit(&e.entity, &her, &db).is_some() {
                        touched = true;
                    }
                    if going && !now {
                        if touched { &mut hit } else { &mut missed }.push(t);
                        touched = false;
                    }
                    going = now;
                }
                assert!(hit.len() > 12, "{kind:?} at {x}: only {}", hit.len());
                assert!(missed.is_empty(), "{kind:?} at {x}: passes at {missed:?}");
            }
        }
    }

    //? The shafts' Warden on its chain: runs of passes with nothing lost between them, each
    //? crack adding one; answer all of a run and it hangs open.
    #[test]
    fn the_shaft_warden_swings_in_runs_that_grow() {
        let mut beat = Beat::new(75);
        let floor = AABB::new(Vec2::new(400.0, 420.0), Vec2::new(900.0, 40.0));
        let mut e = Enemy::new(Vec2::new(400.0, 320.0), EnemyType::Warden);
        e.hang = Some(Hang::new(Vec2::new(400.0, 320.0), 190.0));
        let db = MoveDatabase::warden();
        let her = Vec2::new(420.0, 388.0);
        for run in 0..3u8 {
            let mut answered = 0;
            let mut last = None;
            for _ in 0..3000 {
                beat.advance();
                e.beat = Some(beat);
                e.fixed_update(1.0 / 60.0, her, &[floor], &[], 1760.0, 640.0, &db, 60);
                if e.struck_this_tick {
                    if let Some(t) = last {
                        assert!(beat.tick() - t > 40, "no time to parry again");
                    }
                    last = Some(beat.tick());
                    answered += 1;
                    if e.on_parried() == Parried::Opened {
                        break;
                    }
                }
            }
            assert_eq!(answered, WARDEN_PHRASE + run);
            assert!(e.is_staggered());
            assert_eq!(e.take_strike(), run == 2);
        }
        assert!(e.is_kneeling());
    }

    //? A Warden shrugs off blows until a phrase is answered; each opening takes one.
    #[test]
    fn warden_takes_one_blow_per_opening_and_kneels_at_the_third() {
        let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Warden);
        for blow in 1..=WARDEN_BLOWS {
            assert!(!e.can_be_struck());
            for _ in 1..WARDEN_PHRASE {
                assert_eq!(e.on_parried(), Parried::InPhrase);
            }
            assert_eq!(e.on_parried(), Parried::Opened);
            assert!(e.can_be_struck());
            assert_eq!(e.take_strike(), blow == WARDEN_BLOWS);
            e.phrase_parried = 0;
        }
        //? On its knees, not dead; a falling bell still kills it.
        assert!(e.is_alive() && e.is_kneeling() && !e.in_fight());
        e.kill();
        assert!(!e.is_alive());
    }

    //? CAST.md: a Bearer's three blows land on 16ths; its front turns a blade, its back and
    //? a broken stance do not; it keeps its back turned to her for a moment.
    #[test]
    fn bearer_is_open_from_behind_or_after_a_whole_phrase() {
        let db = MoveDatabase::enemies();
        let (tells, hits) = fight(EnemyType::Bearer, &db, 20.0, 600);
        assert!(hits[0] - tells[0] >= BEARER_TELL - 1, "{tells:?} {hits:?}");
        assert!(
            hits.len() >= 9 && hits.iter().all(|h| h % 9 == 0),
            "{hits:?}"
        );

        let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Bearer);
        e.entity.facing_right = true;
        assert!(!e.can_be_struck_from(120.0) && e.can_be_struck_from(80.0));
        assert_eq!(e.on_parried(), Parried::InPhrase);
        assert_eq!(e.on_parried(), Parried::InPhrase);
        assert!(!e.can_be_struck_from(120.0));
        assert_eq!(e.on_parried(), Parried::Opened);
        assert!(e.can_be_struck_from(120.0) && e.is_staggered());

        //? She slips behind one that is coming for her.
        let floor = AABB::new(Vec2::new(100.0, 200.0), Vec2::new(400.0, 16.0));
        let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Bearer);
        e.bind_to_platform(&[floor]);
        e.entity.facing_right = true;
        e.state = EnemyState::Approach;
        let mut beat = Beat::new(90);
        let mut turned = None;
        for t in 1..60u16 {
            beat.advance();
            e.beat = Some(beat);
            let her = Vec2::new(60.0, e.entity.position.y);
            e.fixed_update(1.0 / 60.0, her, &[floor], &[], 2000.0, 800.0, &db, 60);
            if !e.entity.facing_right {
                turned = Some(t);
                break;
            }
        }
        assert_eq!(turned, Some(BEARER_TURN));
    }

    //? CAST.md: a Caster throws from where it stands, again and again, each drop due on a
    //? 16th, and not through a gallery.
    #[test]
    fn caster_lobs_drops_that_land_on_sixteenths() {
        let floor = AABB::new(Vec2::new(100.0, 200.0), Vec2::new(400.0, 16.0));
        let throws = |solids: &[AABB], gap: Vec2| {
            let mut beat = Beat::new(90);
            let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Caster);
            e.bind_to_platform(&[floor]);
            let mut out = Vec::new();
            for _ in 0..600 {
                beat.advance();
                e.beat = Some(beat);
                let her = e.entity.position + gap;
                let db = MoveDatabase::enemies();
                e.fixed_update(1.0 / 60.0, her, solids, &[], 2000.0, 800.0, &db, 60);
                if let Some(t) = e.threw {
                    out.push((beat.tick(), t));
                }
            }
            out
        };
        let thrown = throws(&[floor], Vec2::new(150.0, 0.0));
        assert!(thrown.len() >= 5, "{} in ten seconds", thrown.len());
        assert!(
            thrown
                .iter()
                .all(|(t, d)| (t + d.ticks as u64).is_multiple_of(10))
        );
        let gallery = AABB::new(Vec2::new(100.0, 110.0), Vec2::new(400.0, 32.0));
        assert!(throws(&[floor, gallery], Vec2::new(60.0, -110.0)).is_empty());
    }

    #[test]
    fn only_a_rung_lid_opens_a_stoker() {
        let mut e = Enemy::new(Vec2::ZERO, EnemyType::Stoker);
        assert!(!e.can_be_struck_from(-20.0) && !e.can_be_struck_from(20.0));
        e.ring_helm();
        let EnemyState::Staggered { timer } = e.state else {
            panic!()
        };
        //* She is back down after 36: there must be time left to strike.
        assert!(timer > 60 && e.can_be_struck_from(20.0));
    }

    //? The furnace Warden in a pit of 34 cells, her on a plate 32 px over the metal. `parry`:
    //? she answers every blow. Returns the ticks of his blows, and him.
    fn wading(her: Vec2, parry: bool, ticks: u32) -> (Vec<u64>, Vec<Kind>, usize, Enemy) {
        let db = MoveDatabase::warden();
        let mut e = Enemy::new(Vec2::new(300.0, 162.0), EnemyType::Warden);
        e.wade = Some(Wade::new(0.0, 544.0, 200.0));
        let mut beat = Beat::new(100);
        let (mut blows, mut loosed, mut balls) = (Vec::new(), Vec::new(), 0);
        for _ in 0..ticks {
            beat.advance();
            e.beat = Some(beat);
            e.fixed_update(1.0 / 60.0, her, &[], &[], 0.0, 0.0, &db, 60);
            loosed.extend(e.loosed.iter().map(|l| l.0));
            balls += usize::from(e.threw.is_some());
            if e.struck_this_tick && e.entity.hitbox_volume.is_some() {
                blows.push(beat.tick());
                let guard = AABB::new(her, Vec2::new(18.0, 32.0));
                assert!(entity::swing_meets_parry(&e.entity, &guard), "out of reach");
                if parry {
                    e.entity.hit_landed = true;
                    if e.on_parried() == Parried::Opened {
                        break;
                    }
                }
            }
        }
        (blows, loosed, balls, e)
    }

    #[test]
    fn the_furnace_warden_beats_phrases_and_waves_and_throws_at_the_high_plates() {
        let low = Vec2::new(120.0, 200.0 - 32.0 - 12.0);
        let (blows, loosed, balls, _) = wading(low, false, 1200);
        assert!(blows.len() >= 9 && balls == 0, "{} blows", blows.len());
        assert!(loosed.len() >= 4);
        for pair in blows.windows(2) {
            assert!(pair[1] - pair[0] >= 27, "{pair:?}: faster than a parry");
        }
        assert!(blows.iter().all(|t| t % 9 <= 1), "off the 16ths: {blows:?}");
        let high = Vec2::new(120.0, 200.0 - 80.0 - 12.0);
        let (blows, _, balls, _) = wading(high, false, 900);
        assert!(blows.is_empty() && balls >= 3, "{balls} balls");
    }

    //? On a high plate she can stand right over him. The ball still has to come to her.
    #[test]
    fn his_metal_takes_its_time_wherever_she_stands_over_him() {
        for off in (-90..=90).step_by(6) {
            let her = Vec2::new(300.0 + off as f32, 200.0 - 80.0 - 12.0);
            let mut e = Enemy::new(Vec2::new(300.0, 162.0), EnemyType::Warden);
            let mut w = Wade::new(0.0, 544.0, 200.0);
            w.act = Act::Ball;
            e.wade = Some(w);
            e.entity.facing_right = off > 0;
            e.beat = Some(Beat::new(100));
            e.state = EnemyState::Aim { timer: 1 };
            e.update_wader(1.0 / 60.0, her);
            let mut molten = crate::molten::Molten::default();
            molten.throw(e.threw.expect("thrown"), e.handle(0));
            //* As wide as her parry reaches.
            let body = AABB::new(her, Vec2::new(18.0, 32.0));
            let mut flew = 0;
            while !molten.hits(&body) {
                molten.update(&[]);
                flew += 1;
                assert!(flew < 120, "{off}: never came");
            }
            println!("{off}: {flew}");
            assert!(flew >= 18, "{off}: there after {flew} ticks");
        }
    }

    #[test]
    fn a_held_moment_does_not_crowd_his_next_blow() {
        let her = Vec2::new(120.0, 200.0 - 32.0 - 12.0);
        let db = MoveDatabase::warden();
        for held in 0..30 {
            let mut e = Enemy::new(Vec2::new(162.0, 162.0), EnemyType::Warden);
            e.wade = Some(Wade::new(0.0, 544.0, 200.0));
            let mut beat = Beat::new(100);
            let (mut blows, mut raised) = (Vec::new(), 0);
            while blows.len() < 3 {
                beat.advance();
                //* Five ticks in which only the beat goes on, somewhere in his first tell.
                if raised == held {
                    (0..5).for_each(|_| beat.advance());
                    raised += 1;
                }
                e.beat = Some(beat);
                e.fixed_update(1.0 / 60.0, her, &[], &[], 0.0, 0.0, &db, 60);
                raised += u32::from(matches!(e.state, EnemyState::MeleeWindup { .. }));
                if e.struck_this_tick {
                    blows.push(beat.tick());
                }
            }
            for pair in blows.windows(2) {
                assert!(pair[1] - pair[0] >= 27, "held at {held}: {blows:?}");
            }
        }
    }

    #[test]
    fn metal_sent_back_never_opens_the_furnace_warden() {
        let low = Vec2::new(120.0, 200.0 - 32.0 - 12.0);
        let (_, _, _, mut e) = wading(low, true, 1200);
        assert!(e.crack_helm());
        for _ in 0..8 {
            assert_eq!(e.on_returned(), Parried::InPhrase);
            assert!(!e.is_staggered());
        }
    }

    #[test]
    fn his_helm_cracks_only_bowed_and_only_three_times() {
        let low = Vec2::new(120.0, 200.0 - 32.0 - 12.0);
        let (blows, _, _, mut e) = wading(low, true, 1200);
        assert_eq!(blows.len(), 3);
        assert!(!e.can_be_struck_from(0.0), "only from above");
        assert!(e.crack_helm());
        assert!(!e.crack_helm(), "upright again it only rings");
        for left in [1, 0] {
            e.enter_stagger();
            assert!(e.crack_helm());
            assert_eq!(e.is_kneeling(), left == 0);
        }
    }

    #[test]
    fn a_rung_helm_stuns_for_less_than_a_parry_and_kills_nothing() {
        for kind in [EnemyType::Ringer, EnemyType::Caster, EnemyType::Bearer] {
            let mut e = Enemy::new(Vec2::ZERO, kind);
            e.ring_helm();
            assert!(e.is_alive() && e.is_staggered());
            let EnemyState::Staggered { timer } = e.state else {
                panic!()
            };
            //* A parry's stagger is not cut short by it.
            e.enter_stagger();
            let EnemyState::Staggered { timer: whole } = e.state else {
                panic!()
            };
            assert!(timer < whole);
            e.ring_helm();
            assert_eq!(e.state, EnemyState::Staggered { timer: whole });
        }
        let mut warden = Enemy::new(Vec2::ZERO, EnemyType::Warden);
        warden.ring_helm();
        assert!(warden.is_alive() && !warden.is_staggered());
    }

    #[test]
    fn the_long_note_opens_everyone_who_is_up_and_no_boss_before_the_fight() {
        let from = Vec2::new(40.0, 100.0);
        for kind in [
            EnemyType::Ringer,
            EnemyType::Caster,
            EnemyType::Bearer,
            EnemyType::Stoker,
            EnemyType::Rigger,
            EnemyType::Moulder,
        ] {
            let mut e = Enemy::new(Vec2::new(100.0, 100.0), kind);
            e.mould = kind == EnemyType::Moulder;
            assert!(e.hear_note(from), "{kind:?}");
            assert!(e.is_staggered() && e.can_be_struck(), "{kind:?}");
            assert!(e.answered && !e.entity.facing_right, "{kind:?}");
            //* It does not hold them longer by coming twice.
            assert!(!e.hear_note(from), "{kind:?}");
        }
        let boss = || Enemy::new(Vec2::new(100.0, 100.0), EnemyType::Warden);
        let mut listener = boss();
        listener.duel = Some(crate::duel::Duel::new());
        let mut founder = boss();
        founder.founder = Some(crate::founder::Founder::new(Vec2::new(100.0, 100.0)));
        for mut e in [boss(), listener, founder] {
            assert!(!e.hear_note(from), "asleep");
            e.state = EnemyState::MeleeWindup { timer: 9 };
            assert!(e.hear_note(from));
            assert!(e.is_staggered() && e.can_be_struck());
            e.kneel();
            assert!(!e.hear_note(from), "beaten");
        }
        //* In the metal he bows, and his helm can be cracked.
        let mut wader = boss();
        wader.wade = Some(Wade::new(0.0, 544.0, 200.0));
        wader.state = EnemyState::MeleeWindup { timer: 9 };
        assert!(wader.hear_note(from) && wader.is_staggered() && wader.crack_helm());
    }

    #[test]
    fn kill_enters_dead_state() {
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        e.kill();
        assert_eq!(e.state, EnemyState::Dead);
        assert!(!e.is_alive());
    }

    #[test]
    fn dead_enemy_skips_update() {
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        let db = MoveDatabase::default();
        e.kill();
        let pos_before = e.entity.position;
        e.fixed_update(
            1.0 / 60.0,
            Vec2::new(50.0, 180.0),
            &[],
            &[],
            3520.0,
            1280.0,
            &db,
            60,
        );
        assert_eq!(e.entity.position, pos_before);
    }

    #[test]
    fn stagger_timer_decrements_to_idle() {
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        let db = MoveDatabase::default();
        e.enter_stagger();
        let platform = make_platform();
        let player_far = Vec2::new(1000.0, 180.0);

        //? Tick through stagger duration
        for _ in 0..ENEMY_STAGGER_TICKS {
            e.fixed_update(
                1.0 / 60.0,
                player_far,
                &[platform],
                &[],
                3520.0,
                1280.0,
                &db,
                60,
            );
        }
        assert_eq!(e.state, EnemyState::Idle);
    }

    #[test]
    fn los_blocked_by_wall() {
        let wall = AABB::new(Vec2::new(150.0, 180.0), Vec2::new(16.0, 32.0));
        //? Enemy at x=100, player at x=200, wall at x=150 blocks LOS
        assert!(!check_line_of_sight(
            Vec2::new(100.0, 180.0),
            Vec2::new(200.0, 180.0),
            &[wall],
        ));
    }

    #[test]
    fn los_clear_without_wall() {
        assert!(check_line_of_sight(
            Vec2::new(100.0, 180.0),
            Vec2::new(200.0, 180.0),
            &[], //* No walls
        ));
    }

    #[test]
    fn broadphase_los_matches_direct_los() {
        let walls = [
            AABB::new(Vec2::new(400.0, 180.0), Vec2::new(16.0, 32.0)),
            AABB::new(Vec2::new(150.0, 180.0), Vec2::new(16.0, 32.0)),
        ];
        let mut grid = SpatialGrid::new(64.0);
        grid.rebuild(&walls);

        assert!(!check_line_of_sight_broadphase(
            Vec2::new(100.0, 180.0),
            Vec2::new(200.0, 180.0),
            &walls,
            &mut grid,
        ));
    }

    #[test]
    fn aim_timer_fires_shoot_event() {
        let platform = make_platform();
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        let db = MoveDatabase::default();
        e.state = EnemyState::Aim { timer: 1 };
        let player_pos = Vec2::new(200.0, 180.0);

        let result = e.fixed_update(
            1.0 / 60.0,
            player_pos,
            &[platform],
            &[],
            3520.0,
            1280.0,
            &db,
            60,
        );
        assert!(result.is_some(), "Should return a ShootEvent");
        //? After firing, should be in Cooldown
        assert!(matches!(e.state, EnemyState::Cooldown { .. }));
    }
}
