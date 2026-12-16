/**--------------------------------------------------------------------------------
 *!  Molten drops: what a Caster flings from its ladle (CAST.md).
 *?  A drop is lobbed so that it comes down where she stood, on a 16th note. A parry
 *?  sends it back along the very arc it came by, twice as fast, to the ladle it left;
 *?  what it meets there is staggered. Anything solid stops it in a splash that
 *?  glows and goes dark. A splash hurts nobody.
 *--------------------------------------------------------------------------------**/
use crate::art::world::WorldArt;
use crate::enemy::{EnemyHandle, Throw};
use crate::input::JourneyAction;
use engine::{AABB, Context, RenderLayer, Vec2};

const GRAVITY: f32 = 420.0;
const SIZE: f32 = 6.0;
const BIG: f32 = 17.0;
//? What a big one bursts into, and how fast they fly.
const PIECES: [f32; 4] = [-105.0, -48.0, 52.0, 110.0];
const PIECE_UP: f32 = 150.0;
//? A big one sent back goes straight for who threw it, wherever it has swung to.
const HOMING: f32 = 430.0;
const DT: f32 = 1.0 / 60.0;
//? Back along its arc at this many times the speed.
const RETURN: u32 = 2;
//? A returned drop is caught by the worker it came from within this distance.
const CATCH: f32 = 22.0;
const LIFE: u16 = 240;
const TRAIL: usize = 7;
const SPLASH_TICKS: u16 = 40;

#[derive(Debug, Clone)]
pub struct Drop {
    pub pos: Vec2,
    vel: Vec2,
    pub source: EnemyHandle,
    pub note: u8,
    pub returned: bool,
    age: u16,
    trail: [Vec2; TRAIL],
    alive: bool,
    //? The shafts' Warden's: a ball as big as her head that bursts where it lands.
    pub big: bool,
    lump: bool,
    //? On her hook; and after it, on its way to someone wherever they go.
    held: bool,
    homing: bool,
}

struct Splash {
    at: Vec2,
    age: u16,
}

#[derive(Default)]
pub struct Molten {
    drops: Vec<Drop>,
    splashes: Vec<Splash>,
}

impl Drop {
    fn body(&self) -> AABB {
        AABB::new(self.pos, Vec2::splat(if self.big { BIG } else { SIZE }))
    }

    fn looks(&self) -> f32 {
        if self.big { 3.3 } else { 1.0 }
    }

    //? On her hook, and off it: it draws air and burns, a round ball with one long tongue of
    //? fire after it all the way it has come.
    fn draw_whirled(&self, ctx: &mut Context<JourneyAction>, time: f32, art: Option<&WorldArt>) {
        let r = if self.big { 8.0 } else { 5.0 };
        let mut points = vec![self.pos];
        points.extend(self.trail);
        let whole = points.len() as f32 - 1.0;
        for (i, w) in points.windows(2).enumerate().rev() {
            let steps = ((w[1] - w[0]).length() / 1.5).ceil().max(1.0) as i32;
            for k in (0..steps).rev() {
                let t = 1.0 - (i as f32 + k as f32 / steps as f32) / whole;
                let p = w[0] + (w[1] - w[0]) * (k as f32 / steps as f32);
                let wide = (r * 1.7 * t).max(1.0).round();
                let lick =
                    ((time * 50.0 + (i as i32 * 7 + k) as f32).sin() * 1.2 * (1.0 - t)).round();
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    (p - Vec2::splat(wide / 2.0)).round() + Vec2::new(0.0, lick),
                    Vec2::splat(wide),
                    [0.55, 0.10 + 0.16 * t, 0.02, 0.12 + 0.22 * t],
                );
            }
        }
        let c = self.pos.round();
        let reach = r as i32;
        for y in -reach..=reach {
            for x in -reach..=reach {
                let off = ((x * x + y * y) as f32).sqrt() / (r + 0.4);
                if off > 1.0 {
                    continue;
                }
                let col = if off < 0.42 {
                    [1.0, 0.90, 0.58, 1.0]
                } else if off < 0.74 {
                    [1.0, 0.46, 0.07, 1.0]
                } else {
                    [0.70, 0.09, 0.01, 1.0]
                };
                let at = c + Vec2::new(x as f32, y as f32);
                ctx.draw_rect_layer(RenderLayer::Effects, at, Vec2::ONE, col);
            }
        }
        if let Some(art) = art {
            art.glow(ctx, c, r * 8.0, [1.0, 0.40, 0.10, 0.6]);
        }
    }

    //? One tick of flight. Run backwards it goes through exactly the same points.
    fn step(&mut self) {
        self.vel.y += GRAVITY * DT * 0.5;
        self.pos += self.vel * DT;
        self.vel.y += GRAVITY * DT * 0.5;
    }
}

impl Molten {
    //? Drops on their way to her: where and how fast (bot.rs).
    #[cfg(feature = "bot")]
    pub fn threats(&self) -> Vec<(Vec2, Vec2)> {
        let coming = self.drops.iter().filter(|d| !d.returned);
        coming.map(|d| (d.pos, d.vel)).collect()
    }

    pub fn throw(&mut self, t: Throw, source: EnemyHandle) {
        let time = f32::from(t.ticks.max(1)) * DT;
        let vel = (t.at - t.from) / time - Vec2::new(0.0, GRAVITY * time * 0.5);
        self.drops.push(Drop {
            pos: t.from,
            vel,
            source,
            note: t.note,
            returned: false,
            age: 0,
            trail: [t.from; TRAIL],
            alive: true,
            big: t.big,
            lump: t.lump,
            held: false,
            homing: false,
        });
    }

    //? Move everything. Returns the places where drops splashed this tick.
    pub fn update(&mut self, solids: &[AABB]) -> Vec<Vec2> {
        let mut hit = Vec::new();
        let mut pieces = Vec::new();
        for d in &mut self.drops {
            d.trail.rotate_right(1);
            d.trail[0] = d.pos;
            if d.held {
                continue;
            }
            for _ in 0..if d.returned { RETURN } else { 1 } {
                d.step();
            }
            d.age += 1;
            //* Going back it has already been through clear air.
            if !d.returned && solids.iter().any(|s| s.check_collision(&d.body())) {
                d.alive = false;
                hit.push(d.pos);
                if d.big {
                    //* Off whatever it hit, up and out.
                    let from = d.pos - d.vel * DT * 2.0;
                    for (k, side) in PIECES.into_iter().enumerate() {
                        pieces.push(Drop {
                            pos: from,
                            vel: Vec2::new(side, -PIECE_UP - 24.0 * (k % 2) as f32),
                            age: 0,
                            trail: [from; TRAIL],
                            big: false,
                            lump: false,
                            alive: true,
                            ..d.clone()
                        });
                    }
                }
            } else if d.age > LIFE {
                d.alive = false;
            }
        }
        self.drops.retain(|d| d.alive);
        self.drops.extend(pieces);
        self.cool();
        for at in &hit {
            self.splash(*at);
        }
        hit
    }

    //? Splashes spread and go dark, whatever else has stopped.
    pub fn cool(&mut self) {
        for s in &mut self.splashes {
            s.age += 1;
        }
        self.splashes.retain(|s| s.age < SPLASH_TICKS);
    }

    //? Whether a drop is in the air near a place.
    pub fn near(&self, at: Vec2, reach: f32) -> bool {
        let mut coming = self.drops.iter().filter(|d| !d.returned);
        coming.any(|d| (d.pos - at).length() < reach)
    }

    pub fn splash(&mut self, at: Vec2) {
        self.splashes.push(Splash { at, age: 0 });
    }

    //? Her parry meets a drop: it goes back the way it came. Returns its note and side.
    pub fn parried(&mut self, parry: &AABB) -> Option<(u8, Vec2)> {
        let mut answer = None;
        for d in self.drops.iter_mut().filter(|d| !d.returned) {
            if d.body().check_collision(parry) {
                //* From which side it came, before it turns round.
                answer = Some((d.note, -d.vel));
                d.returned = true;
                d.vel = -d.vel;
                d.age = 0;
            }
        }
        answer
    }

    //? The nearest drop on its way to somewhere, within reach of her hook.
    pub fn nearest(&self, her: Vec2, reach: f32) -> Option<Vec2> {
        let coming = self.drops.iter().filter(|d| !d.returned).map(|d| d.pos);
        coming
            .filter(|p| (*p - her).length() < reach)
            .min_by(|a, b| (*a - her).length().total_cmp(&(*b - her).length()))
    }

    //? Her hook takes that one out of the air: it stays on it until it is let go.
    pub fn catch(&mut self, her: Vec2, reach: f32) -> Option<(Vec2, EnemyHandle)> {
        let at = self.nearest(her, reach)?;
        let d = self.drops.iter_mut().find(|d| !d.returned && d.pos == at)?;
        d.returned = true;
        d.held = true;
        d.age = 0;
        Some((at, d.source))
    }

    //? The one on her hook, if there is one.
    pub fn held(&self) -> Option<Vec2> {
        self.drops.iter().find(|d| d.held).map(|d| d.pos)
    }

    //? Where it goes this tick.
    pub fn carry(&mut self, to: Vec2) {
        for d in self.drops.iter_mut().filter(|d| d.held) {
            d.pos = to;
        }
    }

    //? Off the hook, at whoever it is for; or, for nobody, straight on.
    pub fn let_fly(&mut self, at: Option<EnemyHandle>, on: Vec2) {
        for d in self.drops.iter_mut().filter(|d| d.held) {
            d.held = false;
            d.homing = at.is_some();
            d.source = at.unwrap_or(d.source);
            d.vel = on;
            d.age = if at.is_some() { 0 } else { LIFE - 40 };
        }
    }

    //? Whether a drop is going through her, without spending it.
    pub fn touches(&self, her: &AABB) -> bool {
        let mut coming = self.drops.iter().filter(|d| !d.returned);
        coming.any(|d| d.body().check_collision(her))
    }

    //? Put out the drops that are in a place.
    pub fn put_out(&mut self, there: impl Fn(Vec2) -> bool) {
        let mut out = Vec::new();
        self.drops.retain(|d| {
            let gone = !d.returned && there(d.pos);
            if gone {
                out.push(d.pos);
            }
            !gone
        });
        for at in out {
            self.splash(at);
        }
    }

    //? Her blade comes down on a drop in the air: it is spent under her.
    pub fn struck(&mut self, blade: &AABB) -> bool {
        let found = self
            .drops
            .iter()
            .position(|d| !d.held && d.body().check_collision(blade));
        if let Some(i) = found {
            let d = self.drops.remove(i);
            self.splash(d.pos);
        }
        found.is_some()
    }

    //? Whether a drop has landed on her. It is spent.
    pub fn hits(&mut self, her: &AABB) -> bool {
        let found = self
            .drops
            .iter()
            .position(|d| !d.returned && d.body().check_collision(her));
        if let Some(i) = found {
            let d = self.drops.remove(i);
            self.splash(d.pos);
        }
        found.is_some()
    }

    //? Returned drops back at the ladle they left: who each came from. `place` gives where
    //? that worker is, if it still stands.
    pub fn home(&mut self, place: impl Fn(EnemyHandle) -> Option<Vec2>) -> Vec<EnemyHandle> {
        for d in self
            .drops
            .iter_mut()
            .filter(|d| d.returned && !d.held && (d.big || d.homing))
        {
            if let Some(p) = place(d.source) {
                //* It is moved here, not by its arc: undo the fall it would take.
                let to = (p - d.pos).normalize_or(Vec2::NEG_Y);
                d.vel = to * HOMING / RETURN as f32;
            }
        }
        let mut back = Vec::new();
        let mut splashes = Vec::new();
        self.drops.retain(|d| {
            let there = d.returned
                && !d.held
                && place(d.source).is_some_and(|p| (p - d.pos).length() < CATCH);
            if there {
                back.push(d.source);
                splashes.push(d.pos);
            }
            !there
        });
        for at in splashes {
            self.splash(at);
        }
        back
    }

    #[cfg(test)]
    fn first(&self) -> Option<&Drop> {
        self.drops.first()
    }

    pub fn draw(&self, ctx: &mut Context<JourneyAction>, time: f32, art: Option<&WorldArt>) {
        for d in &self.drops {
            if d.held || d.homing && !d.big {
                d.draw_whirled(ctx, time, art);
                continue;
            }
            //? A string of cooling beads behind it, white hot at the front.
            for (i, p) in d.trail.iter().enumerate().rev() {
                let t = 1.0 - i as f32 / TRAIL as f32;
                let s = ((1.0 + 3.0 * t) * d.looks()).round();
                ctx.draw_rect_additive_layer(
                    RenderLayer::Effects,
                    (*p - Vec2::splat(s / 2.0)).round(),
                    Vec2::splat(s),
                    [1.0, 0.18 + 0.25 * t, 0.03, 0.55 * t],
                );
            }
            let c = d.pos.round();
            if d.lump {
                crate::art::wader::lump(ctx, RenderLayer::Effects, d.pos, 11.0, time);
            }
            let wobble = ((time * 40.0).sin() * 0.5).round();
            let k = d.looks();
            for (w, h, col) in [
                (7.0, 5.0, [0.75, 0.10, 0.01, 1.0]),
                (5.0, 7.0, [0.75, 0.10, 0.01, 1.0]),
                (5.0, 5.0, [1.0, 0.32, 0.04, 1.0]),
                (3.0, 3.0, [1.0, 0.80, 0.38, 1.0]),
            ] {
                let (w, h): (f32, f32) = (f32::round(w * k), f32::round(h * k));
                if d.lump {
                    continue;
                }
                let size = Vec2::new(w + wobble.max(0.0), h);
                ctx.draw_rect_layer(RenderLayer::Effects, c - Vec2::new(w, h) / 2.0, size, col);
            }
            if let Some(art) = art {
                art.glow(ctx, c, 16.0 + 12.0 * d.looks(), [1.0, 0.36, 0.08, 0.55]);
            }
        }
        for s in &self.splashes {
            let t = f32::from(s.age) / f32::from(SPLASH_TICKS);
            let secs = f32::from(s.age) * DT;
            for k in 0..9 {
                let side = (k as f32 - 4.0) / 4.0;
                let speed = Vec2::new(side * 62.0, -70.0 - 40.0 * ((k * 7 % 5) as f32 / 5.0));
                let p = s.at + speed * secs + Vec2::new(0.0, 0.5 * 520.0 * secs * secs);
                //* Beads land where the drop did and lie there cooling.
                let p = Vec2::new(p.x, p.y.min(s.at.y + SIZE / 2.0));
                let hot = (1.0 - t * 1.4).max(0.0);
                ctx.draw_rect_layer(
                    RenderLayer::Effects,
                    p.round(),
                    Vec2::splat(if k % 3 == 0 { 2.0 } else { 1.0 }),
                    [0.25 + 0.75 * hot, 0.03 + 0.45 * hot * hot, 0.02, 1.0 - t],
                );
            }
            if let (true, Some(art)) = (s.age < 16, art) {
                let a = 0.7 * (1.0 - f32::from(s.age) / 16.0);
                art.glow(ctx, s.at, 22.0, [1.0, 0.45, 0.12, a]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> EnemyHandle {
        EnemyHandle {
            index: 0,
            generation: 0,
        }
    }

    const THROW: Throw = Throw {
        from: Vec2::new(0.0, 0.0),
        at: Vec2::new(120.0, 30.0),
        ticks: 50,
        note: 5,
        big: false,
        lump: false,
    };

    #[test]
    fn a_slung_drop_goes_back_where_it_came_from() {
        let mut m = Molten::default();
        m.throw(THROW, source());
        for _ in 0..20 {
            m.update(&[]);
        }
        let her = THROW.at;
        assert!(m.catch(her, 10.0).is_none());
        assert!(m.catch(her, 192.0).is_some());
        //* Only once, and on the hook it goes nowhere by itself and burns nobody.
        assert!(m.catch(her, 192.0).is_none());
        m.carry(her);
        m.update(&[]);
        assert_eq!(m.first().unwrap().pos, her);
        assert!(!m.hits(&AABB::new(her, Vec2::splat(20.0))));
        assert!(m.home(|_| Some(her)).is_empty());
        m.let_fly(Some(source()), Vec2::ZERO);
        let mut home = Vec::new();
        for _ in 0..40 {
            home.extend(m.home(|_| Some(THROW.from)));
            m.update(&[]);
        }
        assert_eq!(home.len(), 1);
    }

    #[test]
    fn a_drop_comes_down_where_she_stood_when_it_is_due() {
        let mut m = Molten::default();
        m.throw(THROW, source());
        let mut highest = 0.0f32;
        for _ in 0..THROW.ticks {
            m.update(&[]);
            highest = highest.min(m.first().unwrap().pos.y);
        }
        let d = m.first().unwrap();
        assert!((d.pos - THROW.at).length() < 0.5, "at {}", d.pos);
        assert!(highest < -5.0, "no arc: {highest}");
        assert!(m.hits(&AABB::new(THROW.at, Vec2::new(8.0, 24.0))));
        assert!(m.first().is_none());
    }

    #[test]
    fn a_parried_drop_goes_back_to_the_ladle() {
        let mut m = Molten::default();
        m.throw(THROW, source());
        for _ in 0..THROW.ticks {
            m.update(&[]);
        }
        let her = AABB::new(THROW.at, Vec2::new(18.0, 32.0));
        let (note, from) = m.parried(&her).unwrap();
        assert_eq!(note, 5);
        assert!(from.x < 0.0, "it came from the left");
        //* Once answered it can neither hurt her nor be answered again.
        assert!(m.parried(&her).is_none() && !m.hits(&her));
        let mut back = None;
        for t in 1..=THROW.ticks {
            m.update(&[]);
            if !m.home(|_| Some(Vec2::new(-11.0, 14.0))).is_empty() {
                back = Some(t);
                break;
            }
        }
        assert!(back.is_some_and(|t| t <= THROW.ticks / 2 + 2), "{back:?}");
    }

    #[test]
    fn a_wall_stops_a_drop() {
        let mut m = Molten::default();
        m.throw(THROW, source());
        let wall = AABB::new(Vec2::new(60.0, 0.0), Vec2::new(16.0, 200.0));
        let hits: usize = (0..60).map(|_| m.update(&[wall]).len()).sum();
        assert_eq!(hits, 1);
        assert!(m.first().is_none());
    }

    #[test]
    fn a_big_one_bursts_and_sent_back_finds_him_wherever_he_is() {
        let big = Throw { big: true, ..THROW };
        let mut m = Molten::default();
        m.throw(big, source());
        let floor = AABB::new(Vec2::new(120.0, 60.0), Vec2::new(400.0, 30.0));
        let hits: usize = (0..70).map(|_| m.update(&[floor]).len()).sum();
        assert!(hits >= 1);
        assert_eq!(m.drops.iter().filter(|d| !d.big).count(), PIECES.len());

        let mut m = Molten::default();
        m.throw(big, source());
        for _ in 0..THROW.ticks {
            m.update(&[]);
        }
        assert!(m.parried(&AABB::new(THROW.at, Vec2::splat(20.0))).is_some());
        //* He has swung far from where he threw it, and is still swinging.
        let mut home = false;
        for t in 0..90 {
            m.update(&[]);
            let him = Vec2::new(-60.0 + t as f32 * 2.0, -80.0);
            home |= !m.home(|_| Some(him)).is_empty();
        }
        assert!(home);
    }
}
