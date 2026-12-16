/**--------------------------------------------------------------------------------
 *!  Fights the founder from the rim to the rope (JOURNEY_BOT=founder): parries what
 *?  glints, jumps the slams, strikes when he is open, crosses to the bell after him, hooks
 *?  her way back up when she is off it, and cuts the rope.
 *--------------------------------------------------------------------------------**/
use super::press::Keys;
use crate::enemy::EnemyState;
use crate::founder::{Act, Stage};
use crate::great_swing::CROWN;
use crate::input::JourneyAction as A;
use crate::player::PlayerState;
use engine::{Context, Vec2};

#[derive(Default)]
pub struct Hands {
    keys: Keys,
    busy: u64,
    jumped: u64,
    hooked: u64,
    said: String,
    deaths: u32,
    down: bool,
}

pub fn run(b: &mut Hands, g: &mut crate::JourneyGame, ctx: &mut Context<A>, t: u64) {
    b.keys.let_go(ctx, t);
    if g.state == crate::GameState::End {
        if b.said != "end" {
            b.said = "end".into();
            log::info!("BOT won at {t} with {} deaths", b.deaths);
        }
        return;
    }
    let p = &g.player;
    if p.is_dead {
        if !b.down {
            b.down = true;
            b.deaths += 1;
            log::debug!("BOT {t} died at {}", p.position());
        }
        b.keys.set(ctx, A::MoveLeft, false);
        b.keys.set(ctx, A::MoveRight, false);
        return;
    }
    b.down = false;
    let (Some(e), Some(bell)) = (g.enemies.first(), &g.great_swing) else {
        return;
    };
    let Some(f) = e.founder else {
        return;
    };
    let her = p.position();
    let (grounded, v) = (p.is_grounded(), p.velocity());
    let word = format!(
        "{:?} {} {:?} rides={} {:?}",
        std::mem::discriminant(&f.stage),
        e.cracks,
        std::mem::discriminant(&e.state),
        g.riding,
        p.state
    );
    if word != b.said {
        log::debug!(
            "BOT {t} at {her:.0} {:?} he {:?} {:?} {:?} at {:.0} cracks {} rides {} tilt {:.2}",
            p.state,
            std::mem::discriminant(&f.stage),
            e.state,
            f.act,
            e.entity.position,
            e.cracks,
            g.riding,
            bell.angle
        );
        b.said = word;
    }
    let crown = bell.at(Vec2::ZERO);
    let mut go = 0.0f32;

    //* What is coming: parry it late, or be in the air for it.
    let hit = e.hit_in().unwrap_or(99);
    let winding = matches!(e.state, EnemyState::MeleeWindup { .. });
    if winding && f.act != Act::Slam && hit <= 4 && t >= b.busy {
        b.keys.press(ctx, t, A::Block, 3);
        b.busy = t + 22;
    }
    let shock = g.surges.iter().any(|s| {
        let d = (her.x - s.head) * s.dir;
        (0.0..36.0).contains(&d)
    });
    let x = bell.local(her).x;
    let toll_near = g.riding
        && (bell.since_toll < 30 && {
            let out = (x - bell.tolled_from()).abs()
                - f32::from(bell.since_toll) * crate::great_swing::TOLL_SPEED;
            (0.0..50.0).contains(&out)
        } || winding
            && f.act == Act::Slam
            && hit <= 3
            && (her - e.entity.position).x.abs() < 55.0);
    let slam_near =
        winding && f.act == Act::Slam && hit <= 4 && (her - e.entity.position).length() < 100.0;
    //* JOURNEY_HOLD=1: stands still for the tolls, to be thrown off and climb back.
    let toll_near = toll_near && std::env::var_os("JOURNEY_HOLD").is_none();
    if (shock || toll_near || slam_near && !f.on_bell()) && grounded && t > b.jumped + 20 {
        b.keys.press(ctx, t, A::Jump, 16);
        b.jumped = t;
    }

    let safe = !winding || hit > 26;
    if matches!(f.stage, Stage::Leap { .. }) {
        b.keys.set(ctx, A::MoveRight, false);
        b.keys.set(ctx, A::MoveLeft, false);
        return;
    }
    let d = e.entity.position.x - her.x;
    if f.stage == Stage::Rope && g.riding {
        //* At the rope, facing it.
        let to = crown.x - her.x;
        go = if to.abs() > 20.0 { to.signum() } else { 0.0 };
        let faces = (to > 0.0) == p.facing_right();
        if to.abs() < 22.0 && !faces {
            go = to.signum();
        } else if to.abs() < 22.0 && t >= b.busy {
            b.keys.press(ctx, t, A::Attack, 3);
            b.busy = t + 26;
        }
    } else if f.on_bell() && !g.riding && !(g.over_swing && (her.x - crown.x).abs() < 170.0) {
        //* Back to it: off the rim with a run, or by the hook from below.
        let to = crown.x - her.x;
        go = to.signum();
        let held = matches!(
            p.state,
            PlayerState::GrapplePull | PlayerState::GrappleSlingshot
        );
        let gap = to.abs() - 184.0;
        let coming = bell.speed * to < 0.0;
        if grounded && her.y < crown.y + 40.0 {
            //* Wait at the edge for it to come.
            let edge = gap < 340.0
                && !g.level.all_aabbs().iter().any(|a| {
                    let q = her + Vec2::new(to.signum() * 12.0, 16.0);
                    a.min().x < q.x && a.max().x > q.x && a.min().y < q.y && a.max().y > q.y
                });
            if edge {
                if gap < 175.0 && coming && t > b.jumped + 30 {
                    b.keys.press(ctx, t, A::Jump, 26);
                    b.jumped = t;
                } else if t > b.jumped + 30 {
                    go = 0.0;
                }
            }
        } else if !held && p.grapple_great.is_some() && t > b.hooked + 10 {
            let rising = v.y < -140.0 && p.grapple_great != Some(CROWN);
            let there = p.grapple_great == Some(CROWN) && her.y < crown.y && v.y < 200.0;
            if !rising && !there {
                b.keys.press(ctx, t, A::Grapple, 3);
                b.hooked = t;
            }
        }
    } else {
        let open = e.is_staggered() && e.can_be_struck();
        let want = if open { 24.0 } else { 62.0 };
        if open && d.abs() < 40.0 && t >= b.busy {
            if (d > 0.0) == p.facing_right() {
                b.keys.press(ctx, t, A::Attack, 3);
                b.busy = t + 18;
            } else {
                go = d.signum();
            }
        } else if (d.abs() - want).abs() > 5.0 && (safe || d.abs() > 120.0) {
            go = (d.abs() - want).signum() * d.signum();
        }
        //* Not off his end of it.
        if g.riding && !open && (x + go * 12.0).abs() > 112.0 {
            go = if x.abs() > 118.0 { -x.signum() } else { 0.0 };
        }
    }
    b.keys.set(ctx, A::MoveRight, go > 0.0);
    b.keys.set(ctx, A::MoveLeft, go < 0.0);
}
