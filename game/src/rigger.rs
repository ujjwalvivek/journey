/**--------------------------------------------------------------------------------
 *!  The Rigger's swing (step 12, CAST.md): a worker on the end of a chain.
 *?  It is a real weight on a real chain at all times: it pumps itself higher swing by
 *?  swing, turns only at the top of an arc, and its chain runs out or comes in no faster
 *?  than hands can manage. Once it is high enough it holds on at the top (the tell) and
 *?  comes down through wherever she is. The way down is fixed once it starts, so it can be
 *?  read; the hold is stretched a little so that it passes her on a 16th. Stunned, it is
 *?  only a weight on a chain, and she can hang from it.
 *--------------------------------------------------------------------------------**/
use crate::config::GRAVITY;
use engine::{AABB, Vec2};

pub const SHORTEST: f32 = 56.0;
pub const LONGEST: f32 = 240.0;
//? As far out as it ever swings (radians), and the least that is worth a pass.
const WIDEST: f32 = 1.05;
const LEAST: f32 = 0.4;
//? Share of gravity on the chain: the pace of its swoop.
const PACE: f32 = 0.8;
const BODY: Vec2 = Vec2::new(16.0, 30.0);
//? Its middle to its boots, where a hook holds it.
pub const FEET: f32 = 14.0;
//? Its weight against hers.
const WEIGHT: f32 = 2.0;
const DRAG: f32 = 0.5;
//? How hard it pumps (radians a second, each second), and how high is high enough.
const PUMP: f32 = 4.2;
const HIGH: f32 = 0.8;
const ENOUGH: f32 = 0.95;
//? Chain through its hands: the fastest it goes and how soon it gets there.
const RUN_OUT: f32 = 170.0;
const RUN_OUT_GATHER: f32 = 520.0;

#[derive(Debug, Clone, Copy)]
pub struct Hang {
    pub bolt: Vec2,
    pub len: f32,
    //* From straight down, right positive, and its speed.
    pub angle: f32,
    pub speed: f32,
    //* The chain's length it is working toward.
    pub want: f32,
    //* How fast it is running, longer positive.
    running: f32,
    //* The side it winds up on before its first pass: away from her.
    away: Option<f32>,
    //* A pass: from this side to the other, ticks in.
    from: f32,
    to: f32,
    t: u16,
}

impl Hang {
    pub fn new(at: Vec2, bolt_y: f32) -> Self {
        let len = (at.y - bolt_y).clamp(SHORTEST, LONGEST);
        Self {
            bolt: Vec2::new(at.x, bolt_y),
            len,
            angle: 0.0,
            speed: 0.0,
            want: len,
            running: 0.0,
            away: None,
            from: 0.0,
            to: 0.0,
            t: 0,
        }
    }

    fn at(&self, angle: f32, len: f32) -> Vec2 {
        self.bolt + Vec2::new(angle.sin(), angle.cos()) * len
    }

    pub fn body(&self) -> Vec2 {
        self.at(self.angle, self.len)
    }

    //? Where her hook holds.
    pub fn feet(&self) -> Vec2 {
        self.at(self.angle, self.len + FEET)
    }

    //? How far it can go out to one side on a chain this long before stone stops it.
    fn room(&self, len: f32, side: f32, solids: &[AABB]) -> f32 {
        let mut out = 0.0;
        while out < WIDEST {
            let next = out + 0.07;
            //* With a little air around it, so it never scrapes on the way.
            let body = AABB::new(self.at(side * next, len), BODY + Vec2::splat(6.0));
            if solids.iter().any(|s| s.check_collision(&body)) {
                break;
            }
            out = next;
        }
        out.min(WIDEST)
    }

    //? The chain it would need to pass through `her`: as long as she is far from the bolt,
    //? or the longest that clears the stone on the side it is on. None if she is out of reach.
    fn reach(&self, her: Vec2, solids: &[AABB]) -> Option<(f32, f32)> {
        let to_her = her - self.bolt;
        if to_her.y < 20.0 || to_her.length() > LONGEST + 24.0 {
            return None;
        }
        let side = if self.angle < 0.0 { -1.0 } else { 1.0 };
        let mut len = to_her.length().clamp(SHORTEST, LONGEST);
        while len >= SHORTEST {
            let near = self.room(len, side, solids);
            let far = self.room(len, -side, solids);
            if near + 0.08 >= self.angle.abs().min(WIDEST) && near >= LEAST && far >= LEAST * 0.6 {
                return Some((len, far));
            }
            len -= 8.0;
        }
        None
    }

    //? Whether it could get at her at all, from wherever it hangs now.
    pub fn can_reach(&self, her: Vec2, solids: &[AABB]) -> bool {
        self.reach(her, solids).is_some()
    }

    //? At the top of an arc: fix the pass it will make from here. False if it cannot.
    pub fn aim(&mut self, her: Vec2, solids: &[AABB]) -> bool {
        let Some((len, far)) = self.reach(her, solids) else {
            return false;
        };
        self.want = len;
        self.from = self.angle;
        self.to = -self.angle.signum() * far.min(self.angle.abs().max(HIGH));
        self.t = 0;
        self.speed = 0.0;
        true
    }

    //? Let the chain toward the length it wants, gathering speed and easing off.
    fn run_chain(&mut self, dt: f32) {
        let left = self.want - self.len;
        //* As fast as it can still stop from.
        let most = (2.0 * RUN_OUT_GATHER * left.abs()).sqrt().min(RUN_OUT);
        let goal = left.signum() * most;
        let step = RUN_OUT_GATHER * dt;
        self.running += (goal - self.running).clamp(-step, step);
        self.len += self.running * dt;
        let past = (self.want - self.len) * left <= 0.0;
        if past || (self.want - self.len).abs() < 0.5 {
            self.len = self.want;
            self.running = 0.0;
        }
    }

    fn rate(&self) -> f32 {
        (GRAVITY * PACE / self.want).sqrt()
    }

    //? Ticks a whole pass takes, and ticks until it is over `her`.
    pub fn pass_ticks(&self) -> u16 {
        (std::f32::consts::PI / self.rate() * 60.0) as u16
    }

    pub fn ticks_to(&self, her: Vec2) -> u16 {
        let d = her - self.bolt;
        let angle = d.x.atan2(d.y);
        let span = self.to - self.from;
        let part = ((angle - self.from) / span).clamp(0.1, 0.9);
        ((1.0 - 2.0 * part).acos() / self.rate() * 60.0) as u16
    }

    //? It has seen her: it goes off away from her first, whatever way it was drifting, so
    //? that its first pass comes down at her with the chain already run out.
    pub fn wind_up(&mut self, her: Vec2) {
        self.away = Some(if her.x >= self.bolt.x { -1.0 } else { 1.0 });
    }

    //? Ticks until the chain is as long as it wants to be.
    pub fn ticks_to_run(&self) -> u64 {
        let left = (self.want - self.len).abs();
        (left / RUN_OUT * 60.0 + left.min(RUN_OUT * 0.3) / RUN_OUT * 60.0) as u64
    }

    //? Pumping itself higher: pushing with the swing, never against it, and letting the
    //? chain toward her height. True at the top of an arc that is high enough.
    pub fn pump(&mut self, dt: f32, her: Vec2, solids: &[AABB]) -> bool {
        if let Some((len, _)) = self.reach(her, solids) {
            self.want = len;
        }
        self.run_chain(dt);
        let before = self.speed;
        //* From a dead hang it starts away from her, to come back through.
        let way = match self.away {
            Some(side) => side,
            None if self.speed.abs() > 0.05 => self.speed.signum(),
            None => (self.bolt.x - her.x).signum(),
        };
        //* How high this swing will carry it; past enough, it lets the swing die a little.
        let pull = GRAVITY * PACE / self.len;
        let top = self.angle.cos() - self.speed * self.speed / (2.0 * pull);
        if top > ENOUGH.cos() {
            self.speed += way * PUMP * dt;
        } else if top < WIDEST.cos() {
            self.speed -= way * PUMP * 0.5 * dt;
        }
        self.dangle(dt, solids);
        let topped = before * self.speed <= 0.0 && before != 0.0;
        if let Some(side) = self.away {
            if !topped || self.angle * side < LEAST {
                return false;
            }
            self.away = None;
        }
        topped && self.angle.abs() >= HIGH.min(LEAST * 2.0)
    }

    //? Holding on at the top, still letting the chain to the length it needs.
    pub fn hold(&mut self, dt: f32) {
        self.run_chain(dt);
        self.speed = 0.0;
    }

    //? One tick of a pass. True when it has reached the other side.
    pub fn swoop(&mut self, dt: f32) -> bool {
        self.run_chain(dt);
        self.t += 1;
        let phase = (f32::from(self.t) / 60.0 * self.rate()).min(std::f32::consts::PI);
        let before = self.angle;
        self.angle = self.from + (self.to - self.from) * (1.0 - phase.cos()) * 0.5;
        self.speed = (self.angle - before) * 60.0;
        phase >= std::f32::consts::PI
    }

    //? Hanging loose: a plain pendulum, until stone stops it.
    pub fn dangle(&mut self, dt: f32, solids: &[AABB]) {
        //* Chain still running stops in its hands.
        self.speed -= GRAVITY * PACE / self.len * self.angle.sin() * dt;
        self.speed *= 1.0 - DRAG * dt;
        let next = self.angle + self.speed * dt;
        let body = AABB::new(self.at(next, self.len), BODY);
        if solids.iter().any(|s| s.check_collision(&body)) {
            self.speed *= -0.3;
        } else {
            self.angle = next;
        }
    }

    //? Struck back by a parry: most of the way it came is lost.
    pub fn knocked(&mut self) {
        self.speed *= -0.35;
    }

    //? Her rope pulling on it.
    pub fn tug(&mut self, change: Vec2) {
        let along = Vec2::new(self.angle.cos(), -self.angle.sin());
        self.speed += change.dot(along) / WEIGHT / self.len;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    //? Pump up, hold, and come down at `her`; checks every step on the way is one a weight on
    //? a chain could make. Returns how near it came, when, and when it said it would.
    fn attack(h: &mut Hang, her: Vec2, solids: &[AABB]) -> (f32, u16, u16) {
        let mut last = (h.body(), h.speed);
        let mut check = |h: &Hang, what: &str| {
            let step = (h.body() - last.0).length();
            assert!(step < 14.0, "{what}: jumped {step:.1} px");
            assert!((h.speed - last.1).abs() < 0.6, "{what}: jerked");
            last = (h.body(), h.speed);
        };
        let mut ticks = 0;
        while !h.pump(DT, her, solids) {
            check(h, "pump");
            ticks += 1;
            assert!(ticks < 300, "never got up");
        }
        check(h, "top");
        assert!(h.aim(her, solids));
        check(h, "aim");
        for _ in 0..30 {
            h.hold(DT);
            check(h, "hold");
        }
        let due = h.ticks_to(her);
        let mut closest = (f32::MAX, 0);
        for t in 1..=h.pass_ticks() + 3 {
            let over = h.swoop(DT);
            check(h, "swoop");
            let d = (h.body() - her).length();
            if d < closest.0 {
                closest = (d, t);
            }
            if over {
                break;
            }
        }
        (closest.0, closest.1, due)
    }

    #[test]
    fn it_works_itself_up_and_comes_down_through_her_without_a_jump() {
        let mut h = Hang::new(Vec2::new(200.0, 150.0), 40.0);
        for her in [
            Vec2::new(200.0, 180.0),
            Vec2::new(260.0, 150.0),
            Vec2::new(180.0, 250.0),
        ] {
            let (near, when, due) = attack(&mut h, her, &[]);
            assert!(near < 16.0, "missed {her} by {near:.0}");
            assert!(when.abs_diff(due) <= 4, "at {when}, said {due}");
            //* It ends at the top of the other side, and can go again from there.
            assert!(h.angle.abs() > 0.7);
        }
    }

    #[test]
    fn it_winds_up_away_from_her_and_never_passes_over_her_first() {
        for (x, drift) in [(140.0, -0.4), (140.0, 0.4), (260.0, 0.4), (260.0, -0.4)] {
            let mut h = Hang::new(Vec2::new(200.0, 160.0), 40.0);
            h.speed = drift;
            let her = Vec2::new(x, 250.0);
            let toward = (her.x - h.bolt.x).signum();
            h.wind_up(her);
            let mut ticks = 0;
            while !h.pump(DT, her, &[]) {
                assert!(h.angle * toward < 0.15, "came at her first: {:.2}", h.angle);
                ticks += 1;
                assert!(ticks < 240);
            }
            assert!(h.angle * toward < -0.7, "wound up to {:.2}", h.angle);
        }
    }

    #[test]
    fn it_gets_at_her_anywhere_on_the_floor_under_it() {
        //? A floor 224 px under the bolt: she stands on it, here and there.
        let floor = AABB::new(Vec2::new(200.0, 312.0), Vec2::new(900.0, 96.0));
        for x in [120.0, 150.0, 180.0, 200.0, 220.0, 260.0, 280.0] {
            let mut h = Hang::new(Vec2::new(200.0, 160.0), 40.0);
            let her = Vec2::new(x, 252.0);
            for pass in 0..3 {
                let (near, ..) = attack(&mut h, her, &[floor]);
                assert!(near < 30.0, "pass {pass} misses {x} by {near:.0}");
            }
        }
    }

    #[test]
    fn stone_shortens_its_swing_and_no_room_means_no_pass() {
        let her = Vec2::new(210.0, 170.0);
        let wall = AABB::new(Vec2::new(300.0, 150.0), Vec2::new(40.0, 400.0));
        let mut h = Hang::new(Vec2::new(200.0, 150.0), 40.0);
        h.angle = -0.9;
        assert!(h.aim(her, &[wall]));
        assert!(h.to > 0.2 && h.to < 0.8, "to {}", h.to);
        let walls = [
            AABB::new(Vec2::new(235.0, 150.0), Vec2::new(40.0, 400.0)),
            AABB::new(Vec2::new(165.0, 150.0), Vec2::new(40.0, 400.0)),
        ];
        assert!(!Hang::new(Vec2::new(200.0, 150.0), 40.0).can_reach(her, &walls));
    }
}
