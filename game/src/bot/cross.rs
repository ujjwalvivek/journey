/**--------------------------------------------------------------------------------
 *!  Goes one way (JOURNEY_GO=1 or -1) and over whatever is in the way: jumps at edges and
 *?  steps, strikes down on a bell under her, hooks what is
 *?  ahead, climbs between two walls, dashes when there is nothing else. For checking that a
 *?  floor can be crossed (with JOURNEY_EMPTY=1).
 *?  Only in builds with the `bot` feature, and only with JOURNEY_BOT set (tools/play).
 *--------------------------------------------------------------------------------**/
use super::press::Keys;
use crate::input::JourneyAction as A;
use crate::player::PlayerState;
use engine::{Context, Vec2};

#[derive(Default)]
pub struct Hands {
    keys: Keys,
    jumped: u64,
    stuck: u64,
    kicked: u64,
    away: f32,
}

pub fn run(b: &mut Hands, g: &mut crate::JourneyGame, ctx: &mut Context<A>, t: u64) {
    b.keys.let_go(ctx, t);
    let way: f32 = std::env::var("JOURNEY_GO").map_or(1.0, |v| v.parse().unwrap_or(1.0));
    let p = &g.player;
    let (her, v, ground) = (p.position(), p.velocity(), p.is_grounded());
    if t.is_multiple_of(10) || p.is_dead {
        log::debug!("BOT {t} at {her} {:?} dead={}", p.state, p.is_dead);
    }
    if p.is_dead {
        return;
    }
    let solid = |at: Vec2| {
        let all = g.level.all_aabbs();
        all.iter()
            .any(|a| a.min().x < at.x && a.max().x > at.x && a.min().y < at.y && a.max().y > at.y)
    };
    let ahead = Vec2::new(her.x + way * 14.0, her.y + 14.0);
    let gap = ground && !solid(ahead) && !solid(ahead + Vec2::new(0.0, 14.0));
    let step = ground && solid(Vec2::new(her.x + way * 22.0, her.y));
    b.stuck = if v.x.abs() < 5.0 { b.stuck + 1 } else { 0 };
    if (gap || step || b.stuck > 20) && t > b.jumped + 12 {
        b.keys.press(ctx, t, A::Jump, 26);
        b.jumped = t;
        b.stuck = 0;
    }
    let held = matches!(
        p.state,
        PlayerState::GrapplePull | PlayerState::GrappleSlingshot
    );
    //* Up between two walls: off one, to the other.
    let on_wall = matches!(p.state, PlayerState::WallGrab | PlayerState::WallSlide);
    if on_wall && t > b.kicked + 8 {
        b.away = if p.entity.touching_wall_right {
            -1.0
        } else {
            1.0
        };
        b.kicked = t;
        b.keys.press(ctx, t, A::Jump, 20);
    }
    let kicking = t < b.kicked + 20 && b.away != 0.0;
    //* A bell right under her: down on it.
    let under = g.rigging.bells.iter().any(|q| {
        let d = q.centre() - her;
        d.x.abs() < 15.0 && (14.0..46.0).contains(&d.y)
    });
    //* One coming up that she can fall on to: the dash can wait.
    let soon = g.rigging.bells.iter().any(|q| {
        let d = q.centre() - her;
        (0.0..130.0).contains(&(d.x * way)) && (-60.0..140.0).contains(&d.y)
    });
    let ahead = p
        .grapple_target
        .filter(|a| (a.x - her.x) * way > 8.0 && a.y < her.y - 12.0);
    if !ground && !held && !on_wall && t > b.jumped + 10 {
        if under && v.y > 0.0 {
            b.keys.press(ctx, t, A::MoveDown, 8);
            b.keys.press(ctx, t, A::Attack, 3);
        } else if ahead.is_some() && !kicking && v.y > -150.0 {
            //* JOURNEY_HOLD=n holds the hook that long: a swing.
            let hold = std::env::var("JOURNEY_HOLD")
                .ok()
                .and_then(|v| v.parse().ok());
            b.keys.press(ctx, t, A::Grapple, hold.unwrap_or(3));
        } else if v.y > 60.0 && !soon && p.can_dash() && !kicking && t > b.kicked + 40 {
            b.keys.press(ctx, t, A::Dash, 3);
        }
    }
    let way = if kicking { b.away } else { way };
    b.keys.set(ctx, A::MoveRight, way > 0.0);
    b.keys.set(ctx, A::MoveLeft, way < 0.0);
}
