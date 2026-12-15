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
use crate::entity::{self, Entity};
use crate::input::JourneyAction;
use crate::projectile;
use cadence::EuclideanPattern;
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
    //? Strike Note's basic enemy (CAST.md): approaches, strikes on the beat.
    Ringer,
    //? One per floor (CAST.md): phrases of three strikes; answer a whole phrase to crack its bell.
    Warden,
}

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
    Dead,
}

//? Ticks between shots after firing. Prevents spam.
const SHOOT_COOLDOWN: u16 = 30;

//? The Ringer (CAST.md). Reach is the centre distance at which its swing meets the player.
const RINGER_AGGRO: f32 = 96.0;
const RINGER_REACH: f32 = 24.0;
const RINGER_VERTICAL: f32 = 32.0;
const RINGER_SPEED: f32 = 60.0;
//? Last ticks of the tell when it no longer turns to follow the player.
const RINGER_COMMIT_TICKS: u16 = 8;
//? Strikes on 3 of every 8 beats (a tresillo: 3, 3, 2), offset per Ringer.
const RINGER_PATTERN: EuclideanPattern<8> = EuclideanPattern::new(3, 8, 0);
//? The note each pattern beat rings when parried: a falling phrase in the floor's scale.
const RINGER_NOTES: [u8; 8] = [4, 0, 0, 3, 0, 0, 1, 0];

//? The Warden (CAST.md).
const WARDEN_AGGRO: f32 = 150.0;
const WARDEN_REACH: f32 = 34.0;
const WARDEN_VERTICAL: f32 = 48.0;
const WARDEN_SPEED: f32 = 45.0;
const WARDEN_PHRASE: u8 = 3;
const WARDEN_CRACKS: u8 = 2;
const WARDEN_STAGGER_TICKS: u16 = 90;
//? Its phrase answered rings low: the floor's lowest notes, falling.
const WARDEN_NOTES: [u8; 3] = [2, 1, 0];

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
    //? Ringer: offset into its rhythm pattern, in beats, so neighbours interleave.
    pub beat_offset: u64,
    //? Ringer: the note its current strike rings when parried (index into the floor's scale).
    pub strike_note: u8,
    //? Ringer: true on the tick its strike becomes active (the blow on the beat).
    pub struck_this_tick: bool,
    //? Ringer: length of the current tell in ticks, for drawing its progress.
    pub windup_total: u16,
    //? Warden: strikes left in the current phrase, how many of them were parried,
    //? its bell's cracks, whether it is broken, and the tick of the last strike.
    pub phrase_left: u8,
    pub phrase_parried: u8,
    pub cracks: u8,
    pub broken: bool,
    last_hit_tick: u64,
    //? Warden: its bell rang this tick (the tell before a phrase).
    pub rang_this_tick: bool,
}

//? What a parry did to an enemy, for sound and feel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parried {
    //? A Ringer (or any other enemy): staggered.
    Staggered,
    //? A Warden's strike answered, the phrase goes on.
    InPhrase,
    //? A Warden's whole phrase answered: its bell cracks and it staggers.
    Cracked,
    //? The second crack: the bell breaks; the Warden kneels until finished.
    Broken,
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
            phrase_left: 0,
            phrase_parried: 0,
            cracks: 0,
            broken: false,
            last_hit_tick: 0,
            rang_this_tick: false,
        }
    }

    pub fn handle(&self, index: usize) -> EnemyHandle {
        EnemyHandle {
            index,
            generation: self.generation,
        }
    }

    pub fn bind_to_platform(&mut self, solid_platforms: &[AABB]) {
        //? Cast a thin probe downward from the enemy's feet
        let feet_y = self.entity.position.y + ENEMY_HEIGHT / 2.0;
        let probe = AABB::new(
            Vec2::new(self.entity.position.x, feet_y + 2.0),
            Vec2::new(ENEMY_WIDTH, 4.0),
        );
        for platform in solid_platforms {
            if probe.check_collision(platform) {
                self.spawn_platform = Some(*platform);
                return;
            }
        }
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

        //? Update AI state (needs platforms for ledge detection, walls for LOS)
        self.struck_this_tick = false;
        self.rang_this_tick = false;
        let shoot_event = if self.enemy_type == EnemyType::Ringer {
            self.update_ringer(player_pos, walls, wall_grid, move_db);
            None
        } else if self.enemy_type == EnemyType::Warden {
            self.update_warden(player_pos, move_db);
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
                            //? A Warden mid-phrase winds straight into its next strike, on the next beat.
                            if self.enemy_type == EnemyType::Warden && self.phrase_left > 1 {
                                self.phrase_left -= 1;
                                if let Some(beat) = self.beat {
                                    let tpb = beat.ticks_per_beat() as u64;
                                    let startup =
                                        move_db.get(MoveId::AttackHorizontal).startup_frames as u64;
                                    self.last_hit_tick += tpb;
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
                            //? A Ringer recovers for half a beat, then comes again.
                            let cooldown = if self.enemy_type == EnemyType::Ringer {
                                self.beat
                                    .map(|b| (b.ticks_per_beat() / 2) as u16)
                                    .unwrap_or(18)
                            } else if self.enemy_type == EnemyType::Warden {
                                self.phrase_left = 0;
                                self.beat
                                    .map(|b| (b.ticks_per_beat() * 2) as u16)
                                    .unwrap_or(72)
                            } else {
                                config::scale_ticks(SHOOT_COOLDOWN, self.tick_rate)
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
        let tpb = beat.ticks_per_beat() as u64;

        //? Turn to face the player, except when committed to a strike.
        let committed = match self.state {
            EnemyState::Attacking => true,
            EnemyState::MeleeWindup { timer } => timer <= RINGER_COMMIT_TICKS,
            _ => false,
        };
        if !committed
            && distance < self.config.aggro_range * 1.5
            && !matches!(self.state, EnemyState::Staggered { .. })
        {
            self.entity.facing_right = dx > 0.0;
        }

        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.entity.velocity.x = 0.0;
                let sees = distance < self.config.aggro_range
                    && vertical < RINGER_VERTICAL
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
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                if distance > self.config.aggro_range * 1.6 || vertical > RINGER_VERTICAL * 1.5 {
                    self.entity.velocity.x = 0.0;
                    self.state = EnemyState::Idle;
                } else if distance > RINGER_REACH {
                    self.entity.velocity.x = dx.signum() * RINGER_SPEED;
                    self.keep_on_platform();
                } else {
                    self.entity.velocity.x = 0.0;
                    self.state = EnemyState::Ready {
                        hit_tick: self.next_hit_tick(now, tpb),
                    };
                }
            }
            EnemyState::Ready { hit_tick } => {
                self.entity.velocity.x = 0.0;
                if distance > RINGER_REACH + 10.0 {
                    self.state = EnemyState::Approach;
                } else if now + tpb >= hit_tick {
                    //? The tell: one beat before the hit (less if hitstop ate some of it).
                    //? Counted so the strike's active frames begin exactly on hit_tick.
                    let windup = (hit_tick + 1)
                        .saturating_sub(startup)
                        .saturating_sub(now)
                        .max(1);
                    let pattern_beat = (hit_tick / tpb + self.beat_offset) % 8;
                    self.strike_note = RINGER_NOTES[pattern_beat as usize];
                    log::debug!("ringer tell at tick {now}, hit at tick {hit_tick}");
                    let timer = windup.min(u16::MAX as u64) as u16;
                    self.windup_total = timer.max(1);
                    self.state = EnemyState::MeleeWindup { timer };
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
                self.state = if timer <= 1 {
                    EnemyState::Approach
                } else {
                    EnemyState::Staggered { timer: timer - 1 }
                };
            }
            EnemyState::Aim { .. } | EnemyState::Dead => {}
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
        let tpb = beat.ticks_per_beat() as u64;

        let committed = matches!(
            self.state,
            EnemyState::Attacking | EnemyState::MeleeWindup { .. }
        );
        if !committed
            && !matches!(self.state, EnemyState::Staggered { .. })
            && distance < WARDEN_AGGRO
        {
            self.entity.facing_right = dx > 0.0;
        }

        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.entity.velocity.x = 0.0;
                if distance < WARDEN_AGGRO && vertical < WARDEN_VERTICAL {
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                if distance > WARDEN_REACH {
                    self.entity.velocity.x = dx.signum() * WARDEN_SPEED;
                    self.keep_on_platform();
                } else {
                    self.entity.velocity.x = 0.0;
                    //? The next phrase: the first beat of a two-bar cycle, at least a beat away.
                    let mut b = now.div_ceil(tpb) + 1;
                    while b % 8 != 0 {
                        b += 1;
                    }
                    self.state = EnemyState::Ready { hit_tick: b * tpb };
                }
            }
            EnemyState::Ready { hit_tick } => {
                if distance > WARDEN_REACH + 8.0 {
                    self.entity.velocity.x = dx.signum() * WARDEN_SPEED;
                    self.keep_on_platform();
                } else {
                    self.entity.velocity.x = 0.0;
                }
                if now + tpb >= hit_tick {
                    //? The bell rings: a phrase is coming.
                    self.rang_this_tick = true;
                    log::debug!("warden phrase: bell at tick {now}, strikes from tick {hit_tick}");
                    self.phrase_left = WARDEN_PHRASE;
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
                    let pattern_beat = (self.last_hit_tick / tpb) % 8;
                    self.strike_note = WARDEN_NOTES[pattern_beat.min(2) as usize];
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
                //? Broken, it kneels until it is finished.
                if !self.broken {
                    self.state = if timer <= 1 {
                        EnemyState::Approach
                    } else {
                        EnemyState::Staggered { timer: timer - 1 }
                    };
                }
            }
            EnemyState::Aim { .. } | EnemyState::Dead => {}
        }
    }

    //? The player's parry met this enemy's strike.
    pub fn on_parried(&mut self) -> Parried {
        if self.enemy_type != EnemyType::Warden {
            self.enter_stagger();
            return Parried::Staggered;
        }
        self.phrase_parried += 1;
        if self.phrase_parried < WARDEN_PHRASE {
            return Parried::InPhrase;
        }
        //? A whole phrase answered.
        self.phrase_left = 0;
        self.cracks += 1;
        self.enter_stagger();
        if self.cracks >= WARDEN_CRACKS {
            self.broken = true;
            Parried::Broken
        } else {
            Parried::Cracked
        }
    }

    //? Whether a strike from the player can kill this enemy (a Warden only once broken).
    pub fn can_be_struck(&self) -> bool {
        self.enemy_type != EnemyType::Warden || self.broken
    }

    //? The tick of this Ringer's next strike: a beat of its pattern at least a beat away.
    fn next_hit_tick(&self, now: u64, tpb: u64) -> u64 {
        let mut b = now.div_ceil(tpb) + 1;
        while !RINGER_PATTERN.is_active(((b + self.beat_offset) % 8) as usize) {
            b += 1;
        }
        b * tpb
    }

    //? Stop at the edges of the platform the enemy stands on.
    fn keep_on_platform(&mut self) {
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
                if timer <= 1 {
                    self.state = EnemyState::Idle;
                } else {
                    self.state = EnemyState::Staggered { timer: timer - 1 };
                }
            }

            EnemyState::Dead | EnemyState::Approach | EnemyState::Ready { .. } => {}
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
        self.entity.velocity.x = 0.0;

        self.state = EnemyState::Staggered {
            timer: config::scale_ticks(self.config.stagger_ticks, self.tick_rate),
        };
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

    //? A Ringer that has noticed the player and is fighting.
    pub fn in_fight(&self) -> bool {
        matches!(self.enemy_type, EnemyType::Ringer | EnemyType::Warden)
            && matches!(
                self.state,
                EnemyState::Approach
                    | EnemyState::Ready { .. }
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
    pub fn freeze_stagger(&mut self) {
        if let EnemyState::Staggered { ref mut timer } = self.state {
            *timer = config::scale_ticks(self.config.stagger_ticks, self.tick_rate);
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

    //* Yellow: parry shield (3-sided, front-biased)
    if entity.combat.current_move == Some(MoveId::Parry)
        && entity.combat.phase == CombatPhase::Active
    {
        let parry_size = Vec2::new(PARRY_BOX_WIDTH, PARRY_BOX_HEIGHT);
        let flip = if entity.facing_right { 1.0 } else { -1.0 };
        let parry_center = entity.position + Vec2::new(PARRY_BOX_FRONT_OFFSET * flip, 0.0);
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
    fn stagger_halts_enemy() {
        let mut e = Enemy::new(Vec2::new(100.0, 180.0), EnemyType::Grunt);
        e.entity.velocity.x = 100.0;
        e.enter_stagger();
        assert!(e.is_staggered());
        assert_eq!(e.entity.velocity.x, 0.0);
    }

    //? CAST.md: every tell starts exactly one beat before the hit, and the hit lands on a beat.
    #[test]
    fn ringer_tells_one_beat_before_striking_on_the_beat() {
        let mut beat = Beat::new(100);
        let db = MoveDatabase::enemies();
        let floor = AABB::new(Vec2::new(100.0, 200.0), Vec2::new(400.0, 16.0));
        let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Ringer);
        e.bind_to_platform(&[floor]);
        let (mut tell, mut hit) = (None, None);
        for _ in 0..600 {
            beat.advance();
            e.beat = Some(beat);
            let player = Vec2::new(e.entity.position.x + 20.0, e.entity.position.y);
            e.fixed_update(1.0 / 60.0, player, &[floor], &[], 2000.0, 800.0, &db, 60);
            if tell.is_none() && matches!(e.state, EnemyState::MeleeWindup { .. }) {
                tell = Some(beat.tick());
            }
            if e.struck_this_tick {
                hit = Some(beat.tick());
                break;
            }
        }
        let (tell, hit) = (tell.expect("no tell"), hit.expect("no strike"));
        let tpb = beat.ticks_per_beat() as u64;
        assert_eq!(hit % tpb, 0, "hit at {hit} is not on a beat");
        assert_eq!(hit - tell, tpb, "tell at {tell}, hit at {hit}");
    }

    //? CAST.md: the Warden's bell rings a beat before its phrase; three strikes follow on
    //? consecutive beats, the first on the first beat of a two-bar cycle.
    #[test]
    fn warden_rings_then_strikes_three_beats_in_a_row() {
        let mut beat = Beat::new(100);
        let db = MoveDatabase::warden();
        let floor = AABB::new(Vec2::new(100.0, 200.0), Vec2::new(400.0, 16.0));
        let mut e = Enemy::new(Vec2::new(100.0, 176.0), EnemyType::Warden);
        e.bind_to_platform(&[floor]);
        let (mut bell, mut hits) = (None, Vec::new());
        for _ in 0..900 {
            beat.advance();
            e.beat = Some(beat);
            let player = Vec2::new(e.entity.position.x + 30.0, e.entity.position.y);
            e.fixed_update(1.0 / 60.0, player, &[floor], &[], 2000.0, 800.0, &db, 60);
            if e.rang_this_tick && bell.is_none() {
                bell = Some(beat.tick());
            }
            if e.struck_this_tick {
                hits.push(beat.tick());
                if hits.len() == 3 {
                    break;
                }
            }
        }
        let tpb = beat.ticks_per_beat() as u64;
        let bell = bell.expect("no bell");
        assert_eq!(hits.len(), 3, "strikes {hits:?}");
        assert_eq!(hits[0] - bell, tpb);
        assert_eq!(
            hits[0] % (tpb * 8),
            0,
            "phrase starts on a two-bar boundary"
        );
        assert_eq!(hits[1] - hits[0], tpb);
        assert_eq!(hits[2] - hits[1], tpb);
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
