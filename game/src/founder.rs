/**--------------------------------------------------------------------------------
 *!  The founder (step 15, CAST.md): the last fight, in three parts.
 *?  The rim. He swings a bell on a long chain. Near, he brings it down on her; far, it
 *?  comes out to wherever she is. Between blows he slams it into the floor, and that
 *?  cannot be parried, only jumped. Every blow of a phrase answered, he is open.
 *?  The bell. He leaps to the crown, the machine swings it, and he holds on to the rope.
 *?  His slams toll the bell: whoever stands on it is thrown off. Open, he loses his hold
 *?  and slides to the low side.
 *?  The rope. Beaten, he hangs on to it and fights no more. She cuts it.
 *?  As on floor 5, a false drop never glints and the blow that is meant always does.
 *--------------------------------------------------------------------------------**/
use crate::beat::Beat;
use crate::enemy::{Enemy, EnemyState, Parried};
use crate::great_swing::FLAT;
use crate::surge::Kind;
use engine::Vec2;

//? Blows it takes: on the rim, then on the bell.
pub const ON_RIM: u8 = 2;
pub const BLOWS: u8 = 5;
//? How high the machine swings the bell, by blows taken there.
pub const SWINGS: [f32; 3] = [0.16, 0.21, 0.26];
//? His leap to the crown, in ticks.
pub const LEAP: u16 = 64;

const WAKES: f32 = 150.0;
const WAKING: u16 = 46;
const TELL: u64 = 36;
//? Nearer than this he brings it down; further, it flies.
const NEAR: f32 = 78.0;
const COMES_TO: f32 = 100.0;
const WALK: f32 = 66.0;
//? As far as he begins a phrase, and as far as the chain goes.
const BEGINS: f32 = 220.0;
const CHAIN: f32 = 400.0;
//? Ticks before a blow when it is let go to where she is then.
const COMMIT: u16 = 8;
//? Between phrases, by blows taken.
const WAIT: [u16; 5] = [22, 16, 22, 16, 10];
const RECOVERY: u16 = 26;
//? She keeps away: a single throw this often.
const AWAY: u16 = 105;

//? Where he holds the bar whose end is in this tooth of the wheel.
pub fn hand_on_bar(feet: Vec2, tooth: Vec2) -> Vec2 {
    let shoulder = feet + Vec2::new(-4.0, -58.0);
    tooth + (shoulder - tooth).normalize_or(Vec2::Y) * 30.0
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stage {
    Rim,
    Leap { t: u16, from: Vec2 },
    Bell,
    Rope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Near,
    Far,
    Slam,
}

//? One move of a phrase: what, how many 16ths after the one before, how many false drops.
#[derive(Debug, Clone, Copy)]
struct Step {
    slam: bool,
    gap: u64,
    feints: u8,
}

const fn blow(gap: u64) -> Step {
    Step {
        slam: false,
        gap,
        feints: 0,
    }
}
const fn trick(gap: u64) -> Step {
    Step {
        slam: false,
        gap,
        feints: 1,
    }
}
const fn slam(gap: u64) -> Step {
    Step {
        slam: true,
        gap,
        feints: 0,
    }
}

//? His phrases, by blows taken. They all end on a blow she can answer.
static PHRASES: [&[&[Step]]; 5] = [
    &[
        &[blow(0), blow(3), blow(4)],
        &[blow(0), slam(5), blow(5)],
        &[blow(0), blow(3), slam(5), blow(5)],
        &[slam(0), blow(5), blow(3)],
    ],
    &[
        &[blow(0), trick(6), blow(3), slam(5), blow(5)],
        &[slam(0), blow(5), blow(3), trick(6)],
        &[blow(0), blow(3), blow(3), slam(5), blow(6)],
        &[blow(0), slam(4), slam(5), blow(5), blow(3)],
    ],
    &[
        &[blow(0), blow(4)],
        &[slam(0), blow(6)],
        &[blow(0), slam(5), blow(6)],
    ],
    &[
        &[blow(0), blow(3), slam(5), blow(6)],
        &[blow(0), trick(6), blow(3)],
        &[slam(0), blow(6), blow(3)],
    ],
    &[
        &[blow(0), trick(6), slam(5), blow(6)],
        &[slam(0), blow(6), slam(5), blow(6)],
        &[blow(0), blow(3), blow(4), trick(6)],
    ],
];
static LONE: &[Step] = &[blow(0)];

#[derive(Debug, Clone, Copy)]
pub struct Founder {
    pub stage: Stage,
    //? He does not hear her come: his back is to her until he feels her step or her rod.
    pub awake: bool,
    waking: u16,
    pub act: Act,
    //? Where the bell on his chain is, and where it is going.
    pub weapon: Vec2,
    pub aim: Vec2,
    whirl: f32,
    //? On the great bell: how far from the middle of its crown, and how it tilts there.
    pub along: f32,
    pub slope: f32,
    //? Set by the game: where on the wheel his free hand is, before he knows of her.
    pub grip: Option<Vec2>,
    //? Set by the game: she stands on the great bell.
    pub she_rides: bool,
    //? He tolled it this tick.
    pub tolled: bool,
    phrase: &'static [Step],
    step: usize,
    met: u8,
    idle: u16,
    away: u16,
}

impl Founder {
    pub fn new(at: Vec2) -> Self {
        Self {
            stage: Stage::Rim,
            awake: false,
            waking: 0,
            act: Act::Near,
            weapon: at,
            aim: at,
            whirl: 0.0,
            along: 0.0,
            slope: 0.0,
            grip: None,
            she_rides: false,
            tolled: false,
            phrase: LONE,
            step: 0,
            met: 0,
            idle: 0,
            away: 0,
        }
    }

    pub fn on_bell(&self) -> bool {
        matches!(self.stage, Stage::Bell | Stage::Rope)
    }

    //? How far he has turned round to her, 0 to 1.
    pub fn turned(&self) -> f32 {
        if self.awake {
            1.0 - f32::from(self.waking) / f32::from(WAKING)
        } else {
            0.0
        }
    }

    fn lone(&self) -> bool {
        std::ptr::eq(self.phrase, LONE)
    }

    fn blows(&self) -> u8 {
        self.phrase.iter().filter(|s| !s.slam).count() as u8
    }
}

impl Enemy {
    pub fn update_founder(&mut self, her: Vec2, dt: f32) {
        let (Some(beat), Some(mut f)) = (self.beat, self.founder) else {
            return;
        };
        f.tolled = false;
        let at = self.entity.position;
        let d = her - at;
        let (far, side) = (d.x.abs(), if d.x > 0.0 { 1.0 } else { -1.0 });
        self.entity.velocity.x = 0.0;
        if matches!(f.stage, Stage::Rope | Stage::Leap { .. }) {
            f.rest(at, self.entity.facing_right);
            self.founder = Some(f);
            return;
        }
        let on_bell = f.stage == Stage::Bell;
        if f.awake && self.turns() {
            self.entity.facing_right = d.x > 0.0;
        }
        let hard = usize::from(self.cracks.min(BLOWS - 1));
        match self.state {
            EnemyState::Idle | EnemyState::Patrol { .. } => {
                self.state = EnemyState::Idle;
                if !f.awake && (far < WAKES && d.y.abs() < 60.0 || self.rung_for < 2) {
                    f.awake = true;
                    f.waking = WAKING;
                }
                if f.awake {
                    f.waking = f.waking.saturating_sub(1);
                    if f.waking == 0 {
                        self.rang_this_tick = true;
                        self.state = EnemyState::Approach;
                    }
                }
            }
            EnemyState::Approach => {
                f.idle += 1;
                if on_bell {
                    //* Back along it to the rope.
                    f.along -= f.along.clamp(-70.0 * dt, 70.0 * dt);
                } else if far > COMES_TO {
                    self.entity.velocity.x = side * WALK;
                    self.keep_on_platform();
                }
                let there = if on_bell {
                    f.she_rides
                } else {
                    far < BEGINS && d.y.abs() < 110.0
                };
                f.away = if there { 0 } else { f.away + 1 };
                let set = !on_bell || f.along.abs() < 12.0;
                if there && set && f.idle > WAIT[hard] {
                    let all = PHRASES[hard];
                    self.attacks += 1;
                    f.begin(all[self.attacks % all.len()], her);
                    self.start(&beat, &f);
                } else if set && f.away > AWAY && d.length() < CHAIN {
                    f.begin(LONE, her);
                    self.start(&beat, &f);
                }
            }
            EnemyState::MeleeWindup { timer } => {
                if f.act != Act::Slam && timer > COMMIT {
                    f.act = if far > NEAR || d.y.abs() > 48.0 {
                        Act::Far
                    } else {
                        Act::Near
                    };
                    f.aim = her;
                }
                if !on_bell && f.act == Act::Near && far > 48.0 {
                    self.entity.velocity.x = side * 40.0;
                    self.keep_on_platform();
                }
                let facing = if self.entity.facing_right { 1.0 } else { -1.0 };
                let (reach, size) = match f.act {
                    Act::Far => {
                        let d = f.aim - at;
                        (Vec2::new(d.x * facing, d.y), Vec2::new(34.0, 34.0))
                    }
                    _ => (Vec2::new(44.0, -6.0), Vec2::new(84.0, 52.0)),
                };
                if self.falls(&beat, timer, reach, size) && f.act == Act::Slam {
                    self.entity.hitbox_volume = None;
                    if on_bell {
                        f.tolled = true;
                    } else {
                        let feet = at + Vec2::new(0.0, 16.0);
                        for way in [-1.0, 1.0] {
                            self.loosed.push((Kind::Shock, feet, way));
                        }
                    }
                }
            }
            EnemyState::Attacking => {
                if self.lands() {
                    f.step += 1;
                    //* Thrown off or gone: he lets the rest of it be.
                    let gone = on_bell && !f.she_rides && d.length() > 250.0;
                    if f.step < f.phrase.len() && !gone {
                        let s = f.phrase[f.step];
                        f.act = if s.slam { Act::Slam } else { Act::Far };
                        self.feints = s.feints;
                        self.phrase_left = (f.phrase.len() - f.step) as u8;
                        self.strike_note = f.note();
                        self.last_hit_tick += s.gap * u64::from(beat.ticks_per_step());
                        self.wind(&beat);
                    } else {
                        self.phrase_left = 0;
                        f.idle = 0;
                        f.away = 0;
                        self.state = EnemyState::Cooldown { timer: RECOVERY };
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
            EnemyState::Staggered { timer } => {
                f.idle = 0;
                f.away = 0;
                if on_bell {
                    //* Nothing to hold on to: down the tilt.
                    let most = FLAT - 14.0;
                    f.along = (f.along + f.slope * 560.0 * dt).clamp(-most, most);
                    self.state = if timer <= 1 {
                        EnemyState::Approach
                    } else {
                        EnemyState::Staggered { timer: timer - 1 }
                    };
                } else {
                    self.reel(timer);
                }
            }
            _ => {}
        }
        self.swing_weapon(&mut f);
        self.founder = Some(f);
    }

    fn start(&mut self, beat: &Beat, f: &Founder) {
        let s = f.phrase[0];
        self.phrase_left = f.phrase.len() as u8;
        self.strike_note = f.note();
        self.raise(beat, TELL, s.feints);
    }

    //? She has parried one of his blows.
    pub fn met_founder(&mut self) -> Parried {
        let Some(f) = &mut self.founder else {
            return Parried::InPhrase;
        };
        f.met += 1;
        let last = f.step + 1 == f.phrase.len();
        if last && !f.lone() && f.met >= f.blows() {
            self.phrase_left = 0;
            self.enter_stagger();
            return Parried::Opened;
        }
        Parried::InPhrase
    }

    //? A blow that bit. True once he has had enough.
    pub fn strike_founder(&mut self) -> bool {
        self.cracks += 1;
        let at = self.entity.position;
        let Some(f) = &mut self.founder else {
            return false;
        };
        f.idle = 0;
        f.away = 0;
        self.attacks = 0;
        if self.cracks >= BLOWS {
            f.stage = Stage::Rope;
            f.along = 0.0;
            self.state = EnemyState::Kneeling;
            return true;
        }
        self.state = EnemyState::Cooldown { timer: RECOVERY };
        if self.cracks == ON_RIM {
            f.stage = Stage::Leap { t: 0, from: at };
        }
        false
    }

    //? Where the bell on his chain is this tick.
    fn swing_weapon(&self, f: &mut Founder) {
        let at = self.entity.position;
        let side = if self.entity.facing_right { 1.0 } else { -1.0 };
        let p = |x: f32, y: f32| at + Vec2::new(x * side, y);
        match self.state {
            EnemyState::MeleeWindup { timer } => {
                let gone = f32::from(self.windup_total.saturating_sub(timer));
                let left = f32::from(timer);
                let up = (gone / 14.0).min(1.0);
                let dip = self.dip();
                let (held, hit) = match f.act {
                    Act::Near => (p(-52.0, -106.0), p(60.0, 0.0)),
                    Act::Slam => (p(10.0, -156.0), p(40.0, 6.0)),
                    Act::Far => {
                        //* Round over his head, faster and wider.
                        f.whirl += 0.16 + 0.22 * up;
                        let r = 26.0 + 32.0 * up;
                        (
                            at + Vec2::new(f.whirl.cos() * r * side, -122.0 + f.whirl.sin() * 11.0),
                            f.aim,
                        )
                    }
                };
                let goal = if left < f32::from(COMMIT) {
                    let t = 1.0 - left / f32::from(COMMIT);
                    held + (hit - held) * (t * t)
                } else {
                    held + (hit - held) * (dip * 0.55)
                };
                let k = if left < f32::from(COMMIT) { 1.0 } else { 0.34 };
                f.weapon += (goal - f.weapon) * k;
            }
            EnemyState::Attacking => {
                f.weapon = match f.act {
                    Act::Near => p(60.0, 4.0),
                    Act::Slam => p(40.0, 6.0),
                    Act::Far => f.aim,
                };
            }
            _ => f.rest(at, self.entity.facing_right),
        }
    }
}

impl Founder {
    fn begin(&mut self, phrase: &'static [Step], her: Vec2) {
        self.phrase = phrase;
        self.step = 0;
        self.met = 0;
        self.idle = 0;
        self.away = 0;
        self.aim = her;
        self.act = if phrase[0].slam { Act::Slam } else { Act::Far };
    }

    //? Each blow of a phrase rings lower than the last, down to the floor's lowest note.
    fn note(&self) -> u8 {
        let left = self.phrase[self.step..].iter().filter(|s| !s.slam).count() as u8;
        left.saturating_sub(1).min(6)
    }

    //? Hanging from his hand.
    pub(crate) fn rest(&mut self, at: Vec2, right: bool) {
        let side = if right { 1.0 } else { -1.0 };
        let goal = at + Vec2::new(45.0 * side, 6.0);
        self.weapon += (goal - self.weapon) * 0.22;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::moves::MoveDatabase;
    use crate::duel::FALSE_GAP;
    use crate::enemy::EnemyType;
    use engine::AABB;

    const PARRY_OVER: u64 = 27;

    struct Bout {
        e: Enemy,
        beat: Beat,
        db: MoveDatabase,
        her: Vec2,
    }

    impl Bout {
        fn new(cracks: u8, gap: f32) -> Self {
            let at = Vec2::new(300.0, 100.0);
            let mut e = Enemy::new(at, EnemyType::Warden);
            let mut f = Founder::new(at);
            f.she_rides = true;
            if cracks >= ON_RIM {
                f.stage = Stage::Bell;
                f.awake = true;
            }
            e.cracks = cracks;
            e.founder = Some(f);
            Self {
                e,
                beat: Beat::new(100),
                db: MoveDatabase::warden(),
                her: at + Vec2::new(gap, 0.0),
            }
        }

        fn tick(&mut self) {
            self.beat.advance();
            self.e.beat = Some(self.beat);
            let (her, db) = (self.her, &self.db);
            self.e
                .fixed_update(1.0 / 60.0, her, &[], &[], 0.0, 0.0, db, 60);
        }

        fn meets(&self) -> bool {
            let guard = AABB::new(self.her, Vec2::new(18.0, 32.0));
            crate::entity::swing_meets_parry(&self.e.entity, &guard)
        }
    }

    #[test]
    fn every_phrase_can_be_answered() {
        for p in PHRASES.iter().flat_map(|all| all.iter()) {
            assert!(!p[p.len() - 1].slam, "it ends on a slam: {p:?}");
            for (k, s) in p.iter().enumerate().skip(1) {
                let ticks = s.gap * 9;
                assert!(ticks >= PARRY_OVER, "{p:?}");
                //* A jump over a slam is 41 ticks: she is down, or nearly, for what follows.
                assert!(!p[k - 1].slam || ticks >= 45, "{p:?}");
                //* Time for a false drop to come and go before the blow.
                assert!(s.feints == 0 || ticks >= FALSE_GAP + 30, "{p:?}");
            }
        }
    }

    #[test]
    fn his_back_is_turned_until_she_is_near() {
        let mut b = Bout::new(0, 200.0);
        (0..300).for_each(|_| b.tick());
        assert!(!b.e.founder.unwrap().awake && !b.e.in_fight());
        b.her.x = 400.0;
        (0..60).for_each(|_| b.tick());
        assert!(b.e.in_fight());
    }

    #[test]
    fn near_or_far_every_blow_reaches_her_and_a_whole_phrase_opens_him() {
        for cracks in 0..BLOWS {
            for gap in [30.0, 90.0, 150.0] {
                let mut b = Bout::new(cracks, 100.0);
                b.her.x = 400.0;
                (0..60).for_each(|_| b.tick());
                let (mut blows, mut slams, mut opened) = (0, 0, 0);
                for _ in 0..2400 {
                    b.her.x = b.e.entity.position.x + gap;
                    b.tick();
                    if b.e.struck_this_tick {
                        if b.e.founder.unwrap().act == Act::Slam {
                            slams += 1;
                            assert!(!b.meets());
                        } else {
                            blows += 1;
                            assert!(b.meets(), "it missed her at {gap}");
                            b.e.entity.hit_landed = true;
                            if b.e.on_parried() == Parried::Opened {
                                opened += 1;
                                assert!(b.e.is_staggered() && b.e.can_be_struck());
                            }
                        }
                    }
                }
                println!("{cracks} at {gap}: {blows} blows, {slams} slams, open {opened}");
                assert!(opened >= 4 && slams >= 2);
            }
        }
    }

    #[test]
    fn one_blow_missed_and_the_phrase_opens_nothing() {
        let mut b = Bout::new(0, 60.0);
        let mut seen = 0;
        for _ in 0..1500 {
            b.tick();
            if b.e.struck_this_tick && b.e.founder.unwrap().act != Act::Slam {
                let f = b.e.founder.unwrap();
                let first = f.phrase[..f.step].iter().all(|s| s.slam);
                seen += 1;
                //* Not the first blow of any phrase.
                if !first {
                    assert_ne!(b.e.on_parried(), Parried::Opened);
                }
            }
        }
        assert!(seen > 10);
    }

    #[test]
    fn two_blows_send_him_to_the_bell_and_five_to_the_rope() {
        let mut b = Bout::new(0, 60.0);
        assert!(!b.e.take_strike());
        assert_eq!(b.e.founder.unwrap().stage, Stage::Rim);
        assert!(!b.e.take_strike());
        assert!(matches!(b.e.founder.unwrap().stage, Stage::Leap { .. }));
        b.e.founder.as_mut().unwrap().stage = Stage::Bell;
        assert!(!b.e.take_strike() && !b.e.take_strike());
        assert!(b.e.take_strike());
        assert_eq!(b.e.founder.unwrap().stage, Stage::Rope);
        assert!(b.e.is_kneeling());
    }
}
