/**--------------------------------------------------------------------------------
 *!  Fights whoever is nearest on flat ground by looking at them.
 *?  Only in builds with the `bot` feature, and only with JOURNEY_BOT set (tools/play).
 *--------------------------------------------------------------------------------**/
use crate::enemy::{EnemyState, EnemyType};
use crate::input::JourneyAction as A;
use engine::Context;

#[derive(Default)]
pub struct Hands {
    down: Vec<A>,
    tap: Vec<(A, u64)>,
    busy: u64,
    won: u64,
    said: String,
}
impl Hands {
    fn set(&mut self, ctx: &mut Context<A>, a: A, on: bool) {
        if self.down.contains(&a) == on {
            return;
        }
        if on {
            self.down.push(a)
        } else {
            self.down.retain(|b| *b != a)
        }
        ctx.input.set_virtual_action(a, on);
    }
    fn press(&mut self, t: u64, ctx: &mut Context<A>, a: A, long: u64) {
        if self.down.contains(&a) {
            return;
        }
        self.set(ctx, a, true);
        self.tap.push((a, t + long));
    }
}
pub fn run(b: &mut Hands, g: &mut crate::JourneyGame, ctx: &mut Context<A>, t: u64) {
    let due: Vec<A> = b.tap.iter().filter(|x| x.1 <= t).map(|x| x.0).collect();
    b.tap.retain(|x| x.1 > t);
    for a in due {
        b.set(ctx, a, false);
    }
    if g.player.is_dead {
        return;
    }
    let her = g.player.position();
    let boss = std::env::var("JOURNEY_BOT").is_ok_and(|v| v == "boss");
    let foe = g
        .enemies
        .iter()
        .filter(|e| e.is_alive() && !e.is_kneeling() && (e.entity.position.y - her.y).abs() < 60.0)
        .min_by(|x, y| {
            (x.entity.position.x - her.x)
                .abs()
                .total_cmp(&(y.entity.position.x - her.x).abs())
        });
    let Some(e) = foe else {
        if b.won == 0 {
            b.won = t;
            log::info!("BOT won at {t}");
        }
        b.set(ctx, A::MoveRight, false);
        b.set(ctx, A::MoveLeft, false);
        if t > b.won + 200 {
            ctx.request_exit = true;
        }
        return;
    };
    let d = e.entity.position.x - her.x;
    let word = format!(
        "{:?}{}{:?}",
        std::mem::discriminant(&e.state),
        e.cracks,
        e.duel.map(|d| d.chain)
    );
    if word != b.said {
        b.said = word;
        log::debug!(
            "BOT {t} {:?} {:?} d={d:.0} cracks={} duel={:?} feints={} hit_in={:?}",
            e.enemy_type,
            e.state,
            e.cracks,
            e.duel,
            e.feints,
            e.hit_in()
        );
    }
    //* Blows of anyone near enough.
    let mut soon = false;
    for q in g
        .enemies
        .iter()
        .filter(|q| q.is_alive() && (q.entity.position - her).length() < 75.0)
    {
        if let EnemyState::MeleeWindup { timer } = q.state {
            let left = if q.duel.is_some() || q.enemy_type == EnemyType::Moulder {
                q.hit_in().unwrap_or(99) as i32
            } else {
                i32::from(timer) + 3
            };
            //* JOURNEY_EARLY=n: flinches that many ticks before the blow, to see what comes of it.
            let early = std::env::var("JOURNEY_EARLY")
                .ok()
                .and_then(|v| v.parse().ok());
            if left <= early.unwrap_or(4) && t >= b.busy {
                b.press(t, ctx, A::Block, 3);
                b.busy = t + 22;
            }
            soon |= left < 24;
        }
    }
    for (p, vel) in g.molten.threats() {
        if t >= b.busy
            && (3..=6).any(|k| {
                let s = k as f32 / 60.0;
                let q = p + vel * s + engine::Vec2::new(0.0, 210.0 * s * s) - her;
                q.x.abs() < 14.0 && q.y.abs() < 20.0
            })
        {
            b.press(t, ctx, A::Block, 3);
            b.busy = t + 22;
        }
    }
    let rests = matches!(e.state, EnemyState::Approach | EnemyState::Cooldown { .. });
    let bare = e.enemy_type == EnemyType::Moulder && e.can_be_struck();
    let open = e.is_staggered() || rests && (e.duel.is_some() || bare);
    let reach = if e.is_staggered() { 60.0 } else { 26.0 };
    if open && !soon && t >= b.busy && d.abs() < reach && (d > 0.0) == g.player.facing_right() {
        b.press(t, ctx, A::Attack, 3);
        b.busy = t + 16;
    }
    let _ = boss;
    let want = if open {
        20.0
    } else if matches!(
        e.state,
        EnemyState::MeleeWindup { .. } | EnemyState::Attacking
    ) {
        d.abs()
    } else {
        30.0
    };
    let go = d.abs() > want + 2.0 && !(soon && d.abs() < 60.0);
    let turn = (d > 0.0) != g.player.facing_right() && d.abs() > 4.0;
    b.set(ctx, A::MoveRight, d > 0.0 && (go || turn));
    b.set(ctx, A::MoveLeft, d < 0.0 && (go || turn));
}
