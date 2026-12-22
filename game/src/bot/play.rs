/**--------------------------------------------------------------------------------
 *!  Plays a stretch of a floor the way a person does: runs, jumps, swings from hook to hook,
 *?  stops for whoever stands in the way, waits for the blow, answers it and strikes, and goes
 *?  on. It reads the game and presses her buttons, nothing else, and she can die.
 *--------------------------------------------------------------------------------**/
use crate::enemy::{Enemy, EnemyState, EnemyType};
use crate::input::JourneyAction as A;
use crate::player::PlayerState;
use engine::Vec2;

//? How near somebody ahead has to be before she thinks of them, and how far off her line.
const SEES: f32 = 150.0;
const LEVEL_WITH: f32 = 40.0;
//? The last ticks before a blow, when she raises the parry.
const LATE: i32 = 4;

//? The stretch she plays on each floor: where she starts and the places she makes for in
//? turn, in cells. On the floors as they are, with everybody at home.
pub struct Stretch {
    pub name: &'static str,
    pub from: (f32, f32),
    pub by: &'static [(f32, f32)],
}

pub const STRETCHES: [Stretch; 6] = [
    Stretch {
        name: "BELL TOWER",
        from: (58.0, 35.0),
        by: &[(18.0, 65.0), (52.0, 65.0)],
    },
    Stretch {
        name: "TUNING HALL",
        from: (60.0, 65.0),
        by: &[(6.0, 79.0), (62.0, 83.0)],
    },
    Stretch {
        name: "CHAIN SHAFTS",
        from: (12.0, 65.0),
        by: &[(106.0, 67.0), (106.0, 95.0)],
    },
    Stretch {
        name: "FURNACES",
        from: (34.0, 53.0),
        by: &[(117.0, 61.0)],
    },
    Stretch {
        name: "CASTING FLOOR",
        from: (17.0, 55.0),
        by: &[(103.0, 55.0)],
    },
    Stretch {
        name: "THE PIT",
        from: (112.0, 53.0),
        by: &[(26.0, 53.0), (90.0, 53.0)],
    },
];

//? The buttons she has down, and those that went down this tick. They go to her on the tick
//? they are pressed (Player::played): through the engine's input they would arrive a tick
//? early or late with the frame rate, and no two runs would be the same.
#[derive(Default)]
pub struct Buttons {
    down: Vec<A>,
    new: Vec<A>,
    taps: Vec<(A, u64)>,
}

impl Buttons {
    pub fn down(&self, a: A) -> bool {
        self.down.contains(&a)
    }

    pub fn hit(&self, a: A) -> bool {
        self.new.contains(&a)
    }

    fn let_go(&mut self, t: u64) {
        self.new.clear();
        for (a, _) in self.taps.extract_if(.., |x| x.1 <= t) {
            self.down.retain(|b| *b != a);
        }
    }

    fn set(&mut self, a: A, on: bool) {
        if on && !self.down(a) {
            self.down.push(a);
            self.new.push(a);
        } else if !on {
            self.down.retain(|b| *b != a);
        }
    }

    fn press(&mut self, t: u64, a: A, long: u64) {
        if !self.down(a) {
            self.set(a, true);
            self.taps.push((a, t + long));
        }
    }
}

#[derive(Default)]
pub struct Hands {
    //? How many of the stretch's places she has been to.
    pub been: usize,
    pub keys: Buttons,
    busy: u64,
    jumped: u64,
    kicked: u64,
    away: f32,
    stuck: u64,
    //? Something thrown is about to come down on her.
    falling: bool,
    said: String,
}

pub fn run(b: &mut Hands, g: &crate::JourneyGame, t: u64, stretch: usize) {
    b.keys.let_go(t);
    if g.player.is_dead {
        b.keys.set(A::MoveRight, false);
        b.keys.set(A::MoveLeft, false);
        return;
    }
    let her = g.player.position();
    let route = STRETCHES[stretch].by;
    let cell = |c: (f32, f32)| Vec2::new(c.0 * 16.0 + 8.0, g.level.top + c.1 * 16.0 + 4.0);
    let there = |to: Vec2| (to.x - her.x).abs() < 12.0 && (to.y - her.y).abs() < 24.0;
    if b.been < route.len() && there(cell(route[b.been])) {
        b.been += 1;
        log::debug!("BOT {t} been to {}", b.been);
    }
    let Some(to) = route.get(b.been).map(|c| cell(*c)) else {
        b.keys.set(A::MoveRight, false);
        b.keys.set(A::MoveLeft, false);
        return;
    };
    let way = if to.x > her.x { 1.0 } else { -1.0 };
    let soon = answer(b, g, t);
    let ground = g.player.is_grounded();
    let foe = g
        .enemies
        .iter()
        .filter(|e| in_the_way(e, her, way))
        .min_by(|x, y| {
            let d = |e: &Enemy| (e.entity.position.x - her.x).abs();
            d(x).total_cmp(&d(y))
        });
    let word = format!(
        "{:?} {:?} {:?}",
        g.player.state,
        foe.map(|e| e.enemy_type),
        foe.map(|e| std::mem::discriminant(&e.state))
    );
    if word != b.said {
        log::debug!("BOT {t} at {:.0},{:.0} {word}", her.x / 16.0, her.y / 16.0);
        b.said = word;
    }
    //* Fire along the floor: over it.
    let fire = g.surges.iter().any(|s| {
        let d = (her.x - s.head) * s.dir;
        (-8.0..44.0).contains(&d)
    });
    if fire && ground && t > b.jumped + 6 {
        b.keys.press(t, A::Jump, 24);
        b.jumped = t;
    }
    let go = match foe {
        Some(e) if !ground && e.is_staggered() && (e.entity.position.x - her.x).abs() > 40.0 => {
            (e.entity.position.x - her.x).signum()
        }
        Some(e) if e.enemy_type == EnemyType::Stoker && !e.is_staggered() => from_above(b, g, t, e),
        Some(e) if ground || (e.entity.position.x - her.x).abs() < 50.0 => fight(b, g, t, e, soon),
        _ => cross(b, g, t, to),
    };
    b.keys.set(A::MoveRight, go > 0.0);
    b.keys.set(A::MoveLeft, go < 0.0);
}

fn in_the_way(e: &Enemy, her: Vec2, way: f32) -> bool {
    let d = e.entity.position - her;
    e.is_alive()
        && !e.is_kneeling()
        && e.hang.is_none()
        && (-LEVEL_WITH..LEVEL_WITH * 2.5).contains(&d.y)
        && (-60.0..SEES).contains(&(d.x * way))
}

//? The parry: for any blow about to land on her, and anything thrown at her. Whether a blow
//? is on its way at all.
fn answer(b: &mut Hands, g: &crate::JourneyGame, t: u64) -> bool {
    let her = g.player.position();
    let mut soon = false;
    for e in &g.enemies {
        //* One on a chain: the blow is all of its swoop, so she goes by how fast it comes.
        if let Some(h) = e.hang.filter(|_| e.is_alive() && !e.is_kneeling()) {
            let far = (h.body() - her).length();
            let swoops = matches!(e.state, EnemyState::Attacking);
            let pace = (h.speed * h.len).abs().max(1.0);
            if swoops && far < 130.0 && (far - 34.0) / pace * 60.0 <= 4.0 && t >= b.busy {
                b.keys.press(t, A::Block, 3);
                b.busy = t + 22;
            }
            soon |= far < 230.0 && (swoops || matches!(e.state, EnemyState::MeleeWindup { .. }));
            continue;
        }
        if !e.is_alive() || (e.entity.position - her).length() > 75.0 {
            continue;
        }
        if let EnemyState::MeleeWindup { timer } = e.state {
            let left = if e.duel.is_some() || e.enemy_type == EnemyType::Moulder {
                e.hit_in().unwrap_or(99) as i32
            } else {
                i32::from(timer) + 3
            };
            if left <= LATE && t >= b.busy {
                b.keys.press(t, A::Block, 3);
                b.busy = t + 22;
            }
            soon |= left < 24;
        }
    }
    let drops = g.molten.threats();
    let lands = |from: u8, to: u8| {
        drops.iter().any(|&(p, v)| {
            (from..=to).any(|k| {
                let s = f32::from(k) / 60.0;
                let d = p + v * s + Vec2::new(0.0, 210.0 * s * s) - her;
                d.x.abs() < 14.0 && d.y.abs() < 20.0
            })
        })
    };
    b.falling = lands(1, 20);
    let thrown = lands(3, 6);
    if thrown && t >= b.busy {
        b.keys.press(t, A::Block, 3);
        b.busy = t + 22;
    }
    soon
}

//? A Stoker is too hot to strike and its fire cannot be parried: over it, and down on its lid.
fn from_above(b: &mut Hands, g: &crate::JourneyGame, t: u64, e: &Enemy) -> f32 {
    let p = &g.player;
    let d = e.entity.position - p.position();
    if p.is_grounded() {
        if d.x.abs() < 74.0 && t > b.jumped + 12 {
            b.keys.press(t, A::Jump, 24);
            b.jumped = t;
        }
        return d.x.signum();
    }
    //* She carries on a little after letting go: she steers by where she is about to be.
    let v = p.velocity().x;
    let near = d.x - v * v.abs() / 16000.0 - v / 40.0;
    if near.abs() < 13.0 && (16.0..64.0).contains(&d.y) && p.velocity().y > 0.0 && t >= b.busy {
        b.keys.press(t, A::MoveDown, 8);
        b.keys.press(t, A::Attack, 3);
        b.busy = t + 16;
    }
    if near.abs() > 7.0 { near.signum() } else { 0.0 }
}

//? Up to them, and a blow when they are open. Which way she goes.
fn fight(b: &mut Hands, g: &crate::JourneyGame, t: u64, e: &Enemy, soon: bool) -> f32 {
    let her = g.player.position();
    let d = e.entity.position.x - her.x;
    let faces = (d > 0.0) == g.player.facing_right();
    let waits = matches!(e.enemy_type, EnemyType::Ringer | EnemyType::Moulder);
    let open = e.is_staggered()
        || e.can_be_struck_from(her.x) && !waits
        || e.enemy_type == EnemyType::Moulder && e.can_be_struck();
    let reach = if e.is_staggered() { 60.0 } else { 22.0 };
    let quick = e.enemy_type == EnemyType::Caster;
    if open && (!soon || quick) && !b.falling && faces && d.abs() < reach && t >= b.busy {
        b.keys.press(t, A::Attack, 3);
        b.busy = t + 16;
    }
    let blow = matches!(
        e.state,
        EnemyState::MeleeWindup { .. } | EnemyState::Attacking
    );
    let want = match (open, e.is_staggered()) {
        (true, true) => 20.0,
        (true, false) => 16.0,
        _ => 30.0,
    };
    if blow && d.abs() < 60.0 && !open {
        return if faces { 0.0 } else { d.signum() };
    }
    if d.abs() > want + 2.0 || !faces && d.abs() > 4.0 {
        d.signum()
    } else {
        0.0
    }
}

//? Over whatever is in the way: jumps at edges and steps, hooks what is ahead, climbs between
//? two walls, dashes when there is nothing else.
fn cross(b: &mut Hands, g: &crate::JourneyGame, t: u64, to: Vec2) -> f32 {
    let p = &g.player;
    let (her, v, ground) = (p.position(), p.velocity(), p.is_grounded());
    let d = to - her;
    let way = d.x.signum();
    let all = g.level.all_aabbs();
    let solid = |at: Vec2| {
        all.iter()
            .any(|a| a.min().x < at.x && a.max().x > at.x && a.min().y < at.y && a.max().y > at.y)
    };
    //* Straight down from here: she lets herself fall, and steers.
    if d.y > 60.0 && d.x.abs() < 230.0 && !ground {
        return if d.x.abs() > 6.0 { way } else { 0.0 };
    }
    if let Some(bell) = &g.great_swing
        && ground
        && !g.riding
    {
        //* The great bell swings to her and away: she waits at the edge for it.
        let off = bell.at(Vec2::ZERO).x - her.x;
        let near = off.abs() - 184.0;
        let brink = !solid(her + Vec2::new(way * 14.0, 20.0));
        let edge = off * way > 0.0 && near < 260.0 && brink;
        if edge && !(near < 172.0 && bell.velocity(bell.at(Vec2::ZERO)).x * off < 0.0) {
            return 0.0;
        }
    }
    let ahead = Vec2::new(her.x + way * 14.0, her.y + 14.0);
    let gap = ground && !solid(ahead) && !solid(ahead + Vec2::new(0.0, 14.0));
    let step = ground && solid(Vec2::new(her.x + way * 22.0, her.y));
    b.stuck = if v.x.abs() < 5.0 { b.stuck + 1 } else { 0 };
    if (gap || step || b.stuck > 20) && (b.jumped == 0 || t > b.jumped + 12) {
        b.keys.press(t, A::Jump, 26);
        b.jumped = t;
        b.stuck = 0;
    }
    let held = matches!(
        p.state,
        PlayerState::GrapplePull | PlayerState::GrappleSlingshot | PlayerState::Swing
    );
    let on_wall = matches!(p.state, PlayerState::WallGrab | PlayerState::WallSlide);
    if on_wall && t > b.kicked + 8 {
        let right = p.entity.touching_wall_right;
        b.away = if right { -1.0 } else { 1.0 };
        b.kicked = t;
        b.keys.press(t, A::Jump, 20);
    }
    //* One wall alone: off it and straight back on, higher.
    let long = if b.away == -way { 9 } else { 20 };
    let kicking = t < b.kicked + long && b.away != 0.0;
    let hook = p
        .grapple_target
        .filter(|a| (a.x - her.x) * way > -8.0 && a.y < her.y - 12.0);
    //* A hook coming up: the dash can wait for it.
    let coming = g.rigging.bells.iter().any(|q| {
        let d = q.centre() - her;
        (0.0..130.0).contains(&(d.x * way)) && (-60.0..140.0).contains(&d.y)
    });
    if !ground && !held && !on_wall && !kicking && t > b.jumped + 10 {
        //* A bell she is about to come down on: where she is when the rod reaches it.
        let under = g.rigging.bells.iter().any(|q| {
            let d = q.centre() - her;
            let soon = ((d.y - 36.0) / v.y.max(1.0)).max(0.034);
            soon < 0.07 && d.y > 16.0 && (d.x - v.x * soon).abs() < 17.0
        });
        if under && v.y > 0.0 {
            b.keys.press(t, A::MoveDown, 8);
            b.keys.press(t, A::Attack, 3);
        } else if hook.is_some() && v.y > -150.0 {
            b.keys.press(t, A::Grapple, 3);
        } else if v.y > 60.0 && !coming && p.can_dash() && t > b.kicked + 40 {
            //* Only over a drop: on to a floor she just lands.
            let below = (1..7).any(|k| solid(her + Vec2::new(way * 30.0, 16.0 * k as f32)));
            if !below {
                b.keys.press(t, A::Dash, 3);
            }
        }
    }
    if kicking { b.away } else { way }
}
