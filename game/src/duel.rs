/**--------------------------------------------------------------------------------
 *!  Floor 5's two fighters (step 14, CAST.md): the Moulder, who waits for her to flinch,
 *?  and the Listener, who cannot be beaten by waiting.
 *?  One rule reads them both. A false drop never glints; the blow that is meant always
 *?  does, for its last GLINT ticks. A parry thrown at a false drop is spent when the real
 *?  one lands.
 *?  The Moulder watches her. A parry thrown before the glint stops its blow in the air, and
 *?  it comes down as the parry runs out. It stands packed in the mould it was working on:
 *?  no blade goes through that. Answer it, or come down on it, and the mould bursts; what
 *?  steps out is burnt, light and quick.
 *?  The Listener hears: a blade is caught wherever it comes from, and answered. Answer the
 *?  answer and strike again before it goes quiet. Enough of those in one breath and they
 *?  are open. Parrying what they start themselves only keeps the breath going.
 *--------------------------------------------------------------------------------**/
use crate::beat::Beat;
use crate::combat::fsm::CombatPhase;
use crate::combat::moves::MoveId;
use crate::enemy::{Enemy, EnemyState, Parried, next_hit_tick};
use crate::entity;
use engine::{AABB, Vec2};

//? From a false drop to what follows it. A parry is 20 ticks: one pressed as the false drop
//? comes down is not over yet.
pub const FALSE_GAP: u64 = 18;
pub const GLINT: u64 = 12;
const OUT: u16 = 4;
//? The last ticks of a tell, when it no longer turns after her.
const COMMIT: u16 = 8;

const MOULDER_SIGHT: f32 = 130.0;
const MOULDER_VERTICAL: f32 = 38.0;
//? In its mould, and out of it: how near, how fast, how long the blow takes to come.
const MOULDER_REACH: [f32; 2] = [32.0, 27.0];
const MOULDER_SPEED: [f32; 2] = [56.0, 165.0];
const MOULDER_TELL: [u64; 2] = [42, 26];
const MOULDER_RECOVERY: [u16; 2] = [30, 16];
//? False drops it makes of its own accord, attack by attack. Always one to begin with.
const MOULDER_FALSE: [[u8; 4]; 2] = [[1, 0, 2, 1], [0, 1, 0, 1]];
//? How often in one attack it can be drawn by a parry, and how soon after it the blow lands:
//? the parry is 20 ticks, and the glint is 12 of these.
const BAITS: [u8; 2] = [2, 1];
const BAIT: u64 = 17;
//? Bursting out: thrown back, and not to be touched until it has landed.
const EMERGES: u16 = 32;
const EMERGE_SPEED: f32 = 400.0;
//? Out of it, it slips a blade it sees coming, and comes straight back.
const SLIPS: u16 = 15;

const HEARS: f32 = 170.0;
const HOLDS: f32 = 46.0;
const REACH: f32 = 30.0;
//? They begin nothing from further off than a lunge carries.
const BEGINS: f32 = 80.0;
const PACES: f32 = 84.0;
const LUNGE: f32 = 250.0;
//? How long they wait for her to begin, by cracks, and the tell when they begin themselves.
const PATIENCE: [u16; 3] = [58, 46, 34];
const OWN_TELL: u64 = 34;
const OWN_GAPS: [u64; 3] = [3, 4, 3];
//? Answers to a caught blade: how long each takes, and the false drops in it, by cracks.
const ANSWERS: [u64; 5] = [26, 36, 26, 45, 30];
const ANSWER_FALSE: [[u8; 4]; 3] = [[0, 0, 0, 0], [0, 1, 0, 0], [1, 0, 2, 0]];
//? The breath after a parried blow, in which she has to strike again.
const BREATH: u16 = 48;
const RECOVERY: u16 = 24;
const SLIP: u16 = 11;
const SLIP_SPEED: f32 = 260.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct Duel {
    //? Answers she has given in this breath.
    pub chain: u8,
    //? The blow under way answers her blade.
    counter: bool,
    //? She parried the last blow.
    met: bool,
    idle: u16,
    //? Ticks left of a step back.
    pub slip: u16,
    //? Ticks since a blade was caught, for drawing it.
    pub caught: u16,
}

impl Duel {
    pub fn new() -> Self {
        Self {
            caught: u16::MAX,
            ..Self::default()
        }
    }
}

impl Enemy {
    //? Answers it takes to open the Listener.
    pub fn breaths(&self) -> u8 {
        3 + self.cracks
    }

    //? Ticks to the blow under way.
    pub fn hit_in(&self) -> Option<u64> {
        let now = self.beat?.tick();
        matches!(self.state, EnemyState::MeleeWindup { .. })
            .then(|| self.last_hit_tick.saturating_sub(now))
    }

    //? How far into a false drop it is, 0 to 1 and back.
    pub fn dip(&self) -> f32 {
        let Some(left) = self.hit_in() else {
            return 0.0;
        };
        (1..=u64::from(self.feints))
            .map(|k| {
                let d = (k * FALSE_GAP) as f32 - left as f32;
                if d <= 0.0 {
                    (1.0 + d / 6.0).max(0.0)
                } else {
                    (1.0 - d / 7.0).max(0.0)
                }
            })
            .fold(self.drawn_dip(), f32::max)
    }

    //? The same for a blow stopped because she flinched: down at once, and back.
    fn drawn_dip(&self) -> f32 {
        let since = self
            .beat
            .map_or(u64::MAX, |b| b.tick().saturating_sub(self.checked));
        match since {
            0..4 => 0.4 + 0.2 * since as f32,
            4..11 => 1.0 - (since - 3) as f32 / 8.0,
            _ => 0.0,
        }
    }

    //? Whether the blow now coming is the real one, and near.
    pub fn glints(&self) -> bool {
        self.hit_in().is_some_and(|t| t <= GLINT)
    }

    pub(crate) fn raise(&mut self, beat: &Beat, lead: u64, feints: u8) {
        let extra = u64::from(feints) * FALSE_GAP;
        self.feints = feints;
        self.last_hit_tick = next_hit_tick(beat, lead + extra);
        self.wind(beat);
    }

    pub(crate) fn wind(&mut self, beat: &Beat) {
        let timer = self.last_hit_tick.saturating_sub(beat.tick()).max(1) as u16;
        self.windup_total = timer;
        self.state = EnemyState::MeleeWindup { timer };
    }

    //? One tick of a tell. True as the blow lands. Held moments do not put it off.
    pub(crate) fn falls(&mut self, beat: &Beat, timer: u16, reach: Vec2, size: Vec2) -> bool {
        let left = (self.last_hit_tick + 1).saturating_sub(beat.tick()) as u16;
        let timer = timer.min(left);
        if timer > 1 {
            self.state = EnemyState::MeleeWindup { timer: timer - 1 };
            return false;
        }
        self.entity.combat.current_move = Some(MoveId::AttackHorizontal);
        self.entity.combat.phase = CombatPhase::Active;
        self.entity.combat.frame_timer = 0;
        self.entity.hit_landed = false;
        self.entity.hitbox_volume = Some(engine::BoxVolume::new(
            engine::CollisionLayer::Hitbox,
            reach,
            size,
        ));
        self.struck_this_tick = true;
        self.out = OUT;
        self.state = EnemyState::Attacking;
        true
    }

    //? One tick of a blow. True as it ends.
    pub(crate) fn lands(&mut self) -> bool {
        self.out = self.out.saturating_sub(1);
        if self.out > 0 {
            return false;
        }
        self.entity.combat = Default::default();
        self.entity.hit_landed = false;
        entity::despawn_hitbox(&mut self.entity);
        true
    }

    pub(crate) fn turns(&self) -> bool {
        match self.state {
            EnemyState::Attacking => false,
            EnemyState::MeleeWindup { timer } => timer > COMMIT,
            _ => self.fighting(),
        }
    }

    //? The Moulder (CAST.md).
    pub fn update_moulder(&mut self, her: Vec2, walls: &[AABB]) {
        let Some(beat) = self.beat else {
            return;
        };
        let d = her - self.entity.position;
        let (far, high) = (d.x.abs(), d.y.abs());
        if self.turns() {
            self.entity.facing_right = d.x > 0.0;
        }
        let ahead = (d.x > 0.0) == self.entity.facing_right;
        let on = if self.entity.facing_right { 1.0 } else { -1.0 };
        let k = usize::from(!self.mould);
        let drawn = std::mem::take(&mut self.sees_parry);
        self.emerging = self.emerging.saturating_sub(1);
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.patrol();
                if high < MOULDER_VERTICAL
                    && (far < 40.0 || ahead && far < MOULDER_SIGHT)
                    && crate::enemy::check_line_of_sight(self.entity.position, her, walls)
                {
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                self.entity.velocity.x = 0.0;
                if far > MOULDER_SIGHT * 1.7 || high > MOULDER_VERTICAL * 2.2 {
                    self.state = EnemyState::Idle;
                } else if far > MOULDER_REACH[k] + 22.0 * k as f32 {
                    self.entity.velocity.x = d.x.signum() * MOULDER_SPEED[k];
                    self.keep_on_platform();
                } else if high < MOULDER_VERTICAL {
                    let n = self.attacks % 4;
                    self.attacks += 1;
                    self.phrase_left = 1;
                    self.baits = BAITS[k];
                    self.strike_note = self.note();
                    self.raise(&beat, MOULDER_TELL[k], MOULDER_FALSE[k][n]);
                }
            }
            EnemyState::MeleeWindup { mut timer } => {
                if drawn && self.baits > 0 && !self.glints() {
                    //* She has flinched. It stops, and comes again when she cannot.
                    self.baits -= 1;
                    self.feints = 0;
                    self.checked = beat.tick();
                    self.last_hit_tick = beat.tick() + BAIT;
                    timer = BAIT as u16;
                    self.windup_total = self.windup_total.max(timer);
                }
                self.entity.velocity.x = if far > MOULDER_REACH[k] - 6.0 {
                    //* Out of the mould it goes in with the blow.
                    let quick: f32 = if k == 1 && timer < 12 { 230.0 } else { 34.0 };
                    on * quick.min((far - MOULDER_REACH[k] + 7.0) * 60.0)
                } else {
                    0.0
                };
                self.keep_on_platform();
                let (at, size) = if self.mould {
                    (Vec2::new(21.0, 0.0), Vec2::new(34.0, 32.0))
                } else {
                    (Vec2::new(18.0, 1.0), Vec2::new(26.0, 24.0))
                };
                self.falls(&beat, timer, at, size);
            }
            EnemyState::Attacking => {
                self.entity.velocity.x = 0.0;
                if self.lands() {
                    self.phrase_left = 0;
                    if self.emerging == 0 {
                        self.state = EnemyState::Cooldown {
                            timer: MOULDER_RECOVERY[k],
                        };
                    }
                }
            }
            EnemyState::Cooldown { timer } => {
                //* Thrown clear of its own mould.
                let left = f32::from(self.emerging + 8) / f32::from(EMERGES + 8);
                let left = if self.emerging > 0 { left } else { 0.0 };
                self.entity.velocity.x = -on * EMERGE_SPEED * left * left;
                self.keep_on_platform();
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

    //? Her blade, seen coming.
    pub fn slip(&mut self) {
        self.emerging = SLIPS;
        self.feints = 0;
        self.state = EnemyState::Cooldown { timer: SLIPS };
    }

    //? The mould bursts.
    pub fn break_mould(&mut self) {
        self.mould = false;
        self.burst = true;
        self.emerging = EMERGES;
        self.attacks = 0;
        self.feints = 0;
        self.phrase_left = 0;
        self.out = 0;
        self.entity.combat = Default::default();
        self.entity.hit_landed = false;
        entity::despawn_hitbox(&mut self.entity);
        self.state = EnemyState::Cooldown { timer: EMERGES };
    }

    //? The Listener. Keeps a pace out of reach and lets her come.
    pub fn update_listener(&mut self, her: Vec2) {
        let (Some(beat), Some(mut duel)) = (self.beat, self.duel) else {
            return;
        };
        let d = her - self.entity.position;
        let (far, side) = (d.x.abs(), if d.x > 0.0 { 1.0 } else { -1.0 });
        duel.caught = duel.caught.saturating_add(1);
        if self.turns() {
            self.entity.facing_right = d.x > 0.0;
        }
        let hard = usize::from(self.cracks.min(2));
        self.entity.velocity.x = 0.0;
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.state = EnemyState::Idle;
                if far < HEARS && d.y.abs() < 70.0 {
                    self.rang_this_tick = true;
                    self.state = EnemyState::Approach;
                }
            }
            EnemyState::Approach => {
                if far > HOLDS + 8.0 {
                    self.entity.velocity.x = side * PACES;
                } else if far < HOLDS - 14.0 {
                    self.entity.velocity.x = -side * PACES * 0.8;
                }
                if far < HEARS {
                    duel.idle += 1;
                }
                if duel.idle > PATIENCE[hard] && far < BEGINS && d.y.abs() < 60.0 {
                    duel.idle = 0;
                    duel.counter = false;
                    duel.chain = 0;
                    self.attacks += 1;
                    self.phrase_left = 1 + (self.attacks % 2) as u8;
                    self.strike_note = 0;
                    let feints = u8::from(hard > 0 && self.attacks.is_multiple_of(3));
                    self.raise(&beat, OWN_TELL, feints);
                }
            }
            EnemyState::MeleeWindup { timer } => {
                //* In at her only as it comes down, and a step while it is up.
                if far > REACH {
                    let quick = if timer < 13 { LUNGE } else { 40.0 };
                    let most = (far - REACH + 3.0) * 60.0;
                    self.entity.velocity.x = side * quick.min(most);
                }
                if timer <= COMMIT {
                    let on = if self.entity.facing_right { 1.0 } else { -1.0 };
                    self.entity.velocity.x = self.entity.velocity.x.abs() * on;
                }
                if self.falls(&beat, timer, Vec2::new(19.0, 1.0), Vec2::new(32.0, 26.0)) {
                    duel.met = false;
                    self.entity.velocity.x = 0.0;
                }
            }
            EnemyState::Attacking => {
                if self.lands() {
                    if self.phrase_left > 1 && duel.met {
                        self.phrase_left -= 1;
                        self.feints = 0;
                        self.last_hit_tick += OWN_GAPS[self.attacks % OWN_GAPS.len()]
                            * u64::from(beat.ticks_per_step());
                        self.wind(&beat);
                    } else {
                        self.phrase_left = 0;
                        duel.idle = 0;
                        self.state = EnemyState::Cooldown {
                            timer: if duel.met { BREATH } else { RECOVERY },
                        };
                        if !duel.met {
                            duel.chain = 0;
                        } else if duel.counter && duel.chain.is_multiple_of(2) {
                            //* Every other one they give ground, and she has to follow.
                            duel.slip = SLIP;
                        }
                    }
                }
            }
            EnemyState::Cooldown { timer } => {
                if duel.slip > 0 {
                    duel.slip -= 1;
                    self.entity.velocity.x = -side * SLIP_SPEED;
                }
                self.state = if timer <= 1 {
                    duel.chain = 0;
                    EnemyState::Approach
                } else {
                    EnemyState::Cooldown { timer: timer - 1 }
                };
            }
            EnemyState::Staggered { timer } => {
                duel.chain = 0;
                duel.idle = 0;
                duel.slip = 0;
                self.reel(timer);
            }
            _ => {}
        }
        self.keep_on_platform();
        self.duel = Some(duel);
    }

    //? Her blade, caught. Between blows it is answered; while they are already swinging it is
    //? only turned. Returns whether an answer is coming.
    pub fn catch(&mut self) -> bool {
        let (Some(beat), Some(mut duel)) = (self.beat, self.duel) else {
            return false;
        };
        duel.caught = 0;
        let free = matches!(
            self.state,
            EnemyState::Idle | EnemyState::Approach | EnemyState::Cooldown { .. }
        );
        if free {
            duel.idle = 0;
            duel.slip = 0;
            duel.counter = true;
            self.attacks += 1;
            let n = self.attacks;
            let hard = usize::from(self.cracks.min(2));
            //* With two cracks in them, now and then the answer is two blows.
            self.phrase_left = 1 + u8::from(hard == 2 && n.is_multiple_of(4));
            //* Each answer in a breath rings higher than the last.
            self.strike_note = duel.chain.min(7);
            self.raise(&beat, ANSWERS[n % ANSWERS.len()], ANSWER_FALSE[hard][n % 4]);
        }
        self.duel = Some(duel);
        free
    }

    //? She has parried one of their blows.
    pub fn met_blow(&mut self) -> Parried {
        let need = self.breaths();
        let Some(duel) = &mut self.duel else {
            return Parried::InPhrase;
        };
        duel.met = true;
        if duel.counter && self.phrase_left <= 1 {
            duel.chain += 1;
            if duel.chain >= need {
                self.phrase_left = 0;
                self.enter_stagger();
                return Parried::Opened;
            }
        }
        Parried::InPhrase
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::moves::MoveDatabase;
    use crate::enemy::EnemyType;

    const PARRY: u64 = 20;

    struct Bout {
        e: Enemy,
        beat: Beat,
        db: MoveDatabase,
        her: Vec2,
        blows: Vec<u64>,
    }

    impl Bout {
        fn new(kind: EnemyType) -> Self {
            let mut e = Enemy::new(Vec2::new(300.0, 100.0), kind);
            if kind == EnemyType::Warden {
                e.duel = Some(Duel::new());
            }
            Self {
                e,
                beat: Beat::new(100),
                db: MoveDatabase::warden(),
                her: Vec2::new(340.0, 100.0),
                blows: Vec::new(),
            }
        }

        fn tick(&mut self) {
            self.beat.advance();
            self.e.beat = Some(self.beat);
            let (her, db) = (self.her, &self.db);
            self.e
                .fixed_update(1.0 / 60.0, her, &[], &[], 0.0, 0.0, db, 60);
            if self.e.struck_this_tick {
                self.blows.push(self.beat.tick());
            }
        }

        fn reaches(&self) -> bool {
            let guard = AABB::new(self.her, Vec2::new(18.0, 32.0));
            entity::swing_meets_parry(&self.e.entity, &guard)
        }
    }

    #[test]
    fn a_parry_at_a_false_drop_is_spent_when_the_blow_lands() {
        const { assert!(FALSE_GAP < PARRY && FALSE_GAP > GLINT) };
        let mut b = Bout::new(EnemyType::Moulder);
        let (mut falses, mut glinted) = (0, 0u64);
        for _ in 0..2400 {
            b.tick();
            if b.e.dip() > 0.99 {
                falses += 1;
                assert!(!b.e.glints(), "a false drop glints");
            }
            glinted = if b.e.glints() { glinted + 1 } else { glinted };
            if b.e.struck_this_tick {
                assert!(b.reaches(), "out of reach");
                assert!(glinted >= GLINT - 1, "no warning: {glinted}");
                glinted = 0;
            }
        }
        assert!(
            falses >= 8 && b.blows.len() >= 15,
            "{falses}, {:?}",
            b.blows
        );
        for pair in b.blows.windows(2) {
            assert!(pair[1] - pair[0] >= 27, "{pair:?}");
        }
    }

    //? She parries `early` ticks before the blow would have landed. Ticks from her press to
    //? the blow that comes.
    fn flinch(near: f32, mould: bool, early: u64) -> u64 {
        let mut b = Bout::new(EnemyType::Moulder);
        b.e.mould = mould;
        b.her.x = 300.0 + near;
        //* Its second attack, which has no false drop of its own in the mould.
        b.e.attacks = usize::from(mould);
        for _ in 0..200 {
            b.tick();
            if b.e.hit_in() == Some(early) {
                let pressed = b.beat.tick();
                b.e.sees_parry = true;
                while !b.e.struck_this_tick {
                    b.tick();
                }
                return b.beat.tick() - pressed;
            }
        }
        panic!("it never swung");
    }

    #[test]
    fn it_waits_for_her_to_flinch_even_under_its_nose() {
        for near in [12.0, 22.0, 30.0] {
            for mould in [true, false] {
                for early in GLINT + 1..24 {
                    let after = flinch(near, mould, early);
                    //* Past the 7 ticks a parry catches for, before its 20 are over.
                    assert!((9..20).contains(&after), "{near} {mould} {early}: {after}");
                }
                //* Once it has glinted it is meant, and a parry in time is in time.
                for early in 1..=GLINT {
                    assert_eq!(flinch(near, mould, early), early);
                }
            }
        }
    }

    #[test]
    fn the_first_attack_of_every_life_has_a_false_drop_in_it() {
        let mut b = Bout::new(EnemyType::Moulder);
        b.her.x = 312.0;
        while !matches!(b.e.state, EnemyState::MeleeWindup { .. }) {
            b.tick();
        }
        assert_eq!(b.e.feints, 1);
    }

    #[test]
    fn only_an_answer_or_a_blow_from_above_breaks_the_mould() {
        for from_above in [true, false] {
            let mut b = Bout::new(EnemyType::Moulder);
            for _ in 0..600 {
                b.tick();
                assert!(!b.e.can_be_struck_from(b.her.x) && !b.e.can_be_struck_from(0.0));
            }
            if from_above {
                b.e.ring_helm();
            } else {
                while !b.e.struck_this_tick {
                    b.tick();
                }
                b.e.entity.hit_landed = true;
                assert_eq!(b.e.on_parried(), Parried::InPhrase);
            }
            assert!(!b.e.mould && b.e.is_alive());
            assert!(!b.e.can_be_struck_from(b.her.x), "not while it is bursting");
            let at = b.beat.tick();
            b.blows.clear();
            while b.blows.is_empty() {
                b.tick();
                assert!(!b.e.can_be_struck_from(b.her.x), "too quick for her");
            }
            assert!(b.blows[0] - at >= 50, "{} after", b.blows[0] - at);
            //* Let its blow go by and it is open for a moment.
            while !matches!(b.e.state, EnemyState::Cooldown { .. }) {
                b.tick();
            }
            assert!(b.e.can_be_struck_from(b.her.x));
            assert_eq!(b.e.on_parried(), Parried::Staggered);
            assert!(b.e.can_be_struck_from(b.her.x));
        }
    }

    //? `strikes`: she strikes as soon as she may. Every blow is parried.
    fn fight(strikes: bool, cracks: u8) -> (Bout, Option<usize>) {
        let mut b = Bout::new(EnemyType::Warden);
        b.e.cracks = cracks;
        let mut busy = 0u16;
        for t in 0..3000 {
            b.tick();
            busy = busy.saturating_sub(1);
            if b.e.struck_this_tick {
                assert!(b.reaches(), "out of reach at {t}");
                b.e.entity.hit_landed = true;
                if b.e.on_parried() == Parried::Opened {
                    return (b, Some(t));
                }
                busy = 25;
            }
            let free = !matches!(
                b.e.state,
                EnemyState::MeleeWindup { .. } | EnemyState::Attacking
            );
            if strikes && busy == 0 && free {
                //* She steps in after them.
                b.her.x = b.e.entity.position.x + 24.0;
                assert!(b.e.catch());
                busy = 14;
            }
        }
        (b, None)
    }

    #[test]
    fn the_listener_is_not_beaten_by_waiting() {
        for cracks in 0..3 {
            let (b, opened) = fight(false, cracks);
            assert!(opened.is_none(), "opened without a strike");
            assert!(b.blows.len() > 12, "they wait for ever");
        }
    }

    #[test]
    fn strike_and_answer_open_the_listener() {
        for cracks in 0..3 {
            let (b, opened) = fight(true, cracks);
            assert!(opened.is_some(), "never opened with {cracks} cracks");
            assert!(b.blows.len() >= usize::from(3 + cracks));
            for pair in b.blows.windows(2) {
                assert!(pair[1] - pair[0] >= 27, "{pair:?}");
            }
        }
    }

    #[test]
    fn going_quiet_loses_the_breath() {
        let mut b = Bout::new(EnemyType::Warden);
        (0..5).for_each(|_| b.tick());
        b.e.catch();
        while !b.e.struck_this_tick {
            b.tick();
        }
        b.e.entity.hit_landed = true;
        b.e.on_parried();
        assert_eq!(b.e.duel.unwrap().chain, 1);
        (0..BREATH + OUT + 2).for_each(|_| b.tick());
        assert_eq!(b.e.duel.unwrap().chain, 0);
    }
}
