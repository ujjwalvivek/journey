/**--------------------------------------------------------------------------------
 *!  Beats the furnaces' Warden by looking at him: which plate, when to parry, when to jump.
 *?  Only in builds with the `bot` feature, and only with JOURNEY_BOT set (tools/play).
 *--------------------------------------------------------------------------------**/
use crate::input::JourneyAction as A;
use crate::{enemy::EnemyState, pour::Part, wader::Act};
use engine::{Context, Vec2};

#[derive(Default)]
pub struct Hands {
    down: Vec<A>,
    tap: Vec<(A, u64)>,
    ended: u64,
    high: bool,
    said: String,
    parried: u64,
    cut: u64,
}

impl Hands {
    fn set(&mut self, t: u64, ctx: &mut Context<A>, a: A, on: bool) {
        let is = self.down.contains(&a);
        if is == on {
            return;
        }
        if on {
            self.down.push(a)
        } else {
            self.down.retain(|b| *b != a)
        }
        ctx.input.set_virtual_action(a, on);
        log::info!("BOTREC {t} {} {a:?}", if on { "hold" } else { "release" });
    }
    fn press(&mut self, t: u64, ctx: &mut Context<A>, a: A, long: u64) {
        if self.tap.iter().any(|x| x.0 == a) || self.down.contains(&a) {
            return;
        }
        self.set(t, ctx, a, true);
        self.tap.push((a, t + long));
    }
}

pub fn run(b: &mut Hands, g: &mut crate::JourneyGame, ctx: &mut Context<A>, t: u64) {
    let due: Vec<A> = b.tap.iter().filter(|x| x.1 <= t).map(|x| x.0).collect();
    b.tap.retain(|x| x.1 > t);
    for a in due {
        b.set(t, ctx, a, false);
    }
    let Some(e) = g.enemies.iter().find(|e| e.wade.is_some()) else {
        return;
    };
    let w = e.wade.unwrap();
    let (ex, right, state, cracks) = (
        e.entity.position.x,
        e.entity.facing_right,
        e.state,
        e.cracks,
    );
    if b.ended == 0 && e.is_kneeling() {
        b.ended = t;
        log::info!("BOT won at {t}");
    }
    if b.ended > 0 && t > b.ended + 240 {
        ctx.request_exit = true;
        return;
    }
    let her = g.player.position();
    let v = g.player.velocity();
    let ground = g.player.is_grounded();
    let feet = her.y + 12.0;
    let word =
        format!("{:?}", std::mem::discriminant(&state)) + &format!("{cracks}{}", g.player.is_dead);
    if word != b.said || t.is_multiple_of(60) {
        b.said = word;
        log::debug!(
            "BOT {t} {state:?} {:?} cracks={cracks} ex={ex:.0} her={:.0},{:.0} up={:.0} pour={:?}/{:.2} ground={ground} {:?} dead={}",
            w.act,
            her.x,
            her.y,
            w.surface - feet,
            g.pours
                .iter()
                .find(|p| p.fills(Vec2::new(ex, w.still)))
                .map(|p| p.part),
            g.pours
                .iter()
                .find(|p| p.fills(Vec2::new(ex, w.still)))
                .map_or(0.0, |p| p.through),
            g.player.state,
            g.player.is_dead
        );
    }
    if g.player.is_dead {
        b.high = false;
        return;
    }
    let Some((part, through)) = g
        .pours
        .iter()
        .find(|p| p.fills(Vec2::new(ex, w.still)))
        .map(|p| (p.part, p.through))
    else {
        return;
    };
    let busy = matches!(
        state,
        EnemyState::MeleeWindup { .. } | EnemyState::Attacking
    );
    let bowed = e.is_staggered() && !e.is_kneeling();

    //* Low or high plate.
    let flood =
        matches!(part, Part::Rising | Part::Full) || part == Part::Draining && through < 0.5;
    let soon = part == Part::Tipping
        || part == Part::Dry && through > [0.5, 0.35, 0.75][usize::from(cracks.min(2))];
    if (flood || soon && !busy && !bowed) && (ground || v.y < 0.0 && feet < w.still - 50.0) {
        b.high = true
    }
    let early = !matches!(state, EnemyState::MeleeWindup { timer } if timer < 27)
        && !matches!(state, EnemyState::Attacking);
    if !flood && !soon && early && !bowed && ground {
        b.high = false
    }
    let under = bowed
        && ground
        && feet < w.still - 60.0
        && w.surface - feet > 66.0
        && !matches!(part, Part::Rising);
    if under {
        b.high = false
    }
    let home = if b.high { 1288.0 } else { 1192.0 };
    let top = w.still - if b.high { 80.0 } else { 32.0 };

    let mut to = if her.x < 1130.0 && (flood || soon) {
        1078.0
    } else {
        home
    };
    let mut jump = false;
    let side = if right { 1.0 } else { -1.0 };
    let helm = Vec2::new(ex + side * 26.0, w.surface - 48.0);
    if let (true, EnemyState::Staggered { timer }) =
        (bowed && !under && !(!b.high && (ex > 1262.0)), state)
    {
        let on_top = feet < helm.y - 8.0;
        if timer > 24 || on_top {
            if ground && timer < 104 {
                jump = true;
            }
            if !ground {
                to = helm.x;
            }
            let gap = helm.y - 12.0 - feet;
            if !ground
                && v.y > 0.0
                && gap > -4.0
                && gap < 16.0 + v.y / 60.0 * 5.0
                && (her.x - helm.x).abs() < 26.0
            {
                b.cut = t;
                b.press(t, ctx, A::MoveDown, 8);
                b.press(t, ctx, A::Attack, 3);
            }
        }
    }
    //* Up a step.
    if ground && !bowed && b.high && feet > top + 8.0 && her.x < 1240.0 {
        jump = true;
    }
    //* Waves.
    let landing = !ground && v.y > 0.0 && (top - feet) < v.y / 60.0 * 5.0 && feet <= top;
    if (ground || landing) && !bowed {
        for s in &g.surges {
            let front = (her.x - s.head) * s.dir;
            if w.surface - feet < 60.0
                && front > -20.0
                && front / 140.0 * 60.0 < if landing { 14.0 } else { 16.0 }
                && s.spent == 0
            {
                jump = true;
            }
        }
        if let EnemyState::Aim { timer } = state
            && w.act == Act::Wave
            && timer <= 3
            && (her.x - ex).abs() < 60.0
            && w.surface - feet < 60.0
        {
            jump = true;
        }
    }
    //* Parries.
    if let EnemyState::MeleeWindup { timer } = state
        && timer == 4
        && (her.x - ex).abs() < 90.0
    {
        b.press(t, ctx, A::Block, 3);
        b.parried = t;
    }
    for (p, vel) in g.molten.threats() {
        if (3..=6).any(|k| {
            let s = k as f32 / 60.0;
            let q = p + vel * s + Vec2::new(0.0, 210.0 * s * s) - her - v * s;
            q.x.abs() < 17.0 && q.y.abs() < 24.0
        }) {
            b.press(t, ctx, A::Block, 3);
            b.parried = t;
        }
    }
    if jump && t > b.parried + 18 {
        b.press(t, ctx, A::Jump, 24);
    }

    let dx = to - her.x;
    let (l, r) = if dx.abs() < 10.0 && ground {
        (false, false)
    } else {
        let want = (dx * 10.0).clamp(-300.0, 300.0);
        (v.x > want + 40.0, v.x < want - 40.0)
    };
    b.set(t, ctx, A::MoveLeft, l);
    b.set(t, ctx, A::MoveRight, r);
}
