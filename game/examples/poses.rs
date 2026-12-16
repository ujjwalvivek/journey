//! Writes a sheet of the foundry's workers in their poses, without running the game:
//! `cargo run --release --example poses -- out.ppm`
use game::art::ringer::{Look, picture};
use game::enemy::{EnemyState, EnemyType};

const CELL: usize = 104;
const ZOOM: usize = 2;

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("poses.ppm".into());
    let tell = |t: f32| (EnemyState::MeleeWindup { timer: 1 }, t, 0.0, false);
    let blow = |t: f32| (EnemyState::Attacking, 0.0, t, false);
    let after = |timer: u16| (EnemyState::Cooldown { timer }, 0.0, 0.0, false);
    let poses = [
        (EnemyState::Idle, 0.0, 0.0, false),
        (EnemyState::Patrol { direction: 1 }, 0.0, 0.0, true),
        tell(0.3),
        tell(0.6),
        tell(1.0),
        blow(0.3),
        after(42),
        after(10),
        (EnemyState::Staggered { timer: 30 }, 0.0, 0.0, false),
    ];
    let kinds = [
        EnemyType::Ringer,
        EnemyType::Caster,
        EnemyType::Bearer,
        EnemyType::Rigger,
        EnemyType::Stoker,
        EnemyType::Moulder,
        EnemyType::Moulder,
    ];
    let (w, h) = (CELL * poses.len() * ZOOM, CELL * kinds.len() * ZOOM);
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    let sheet: Vec<Vec<_>> = kinds
        .iter()
        .enumerate()
        .map(|(n, &kind)| {
            let draw = |&(state, windup_t, attack_t, walking): &(EnemyState, f32, f32, bool)| {
                let look = Look {
                    pos: engine::Vec2::ZERO,
                    facing_right: true,
                    state,
                    windup_t,
                    attack_t,
                    walking,
                    targeted: false,
                    dead_fade: 0.0,
                    kind,
                    warden: kind == EnemyType::Warden,
                    ring: 0.0,
                    hang: None,
                    speed: 0.0,
                    cracks: 0,
                    stagger_t: 0.5,
                    dip: 0.0,
                    glints: windup_t > 0.9,
                    mould: n < 6,
                    shade: 0.0,
                    held: None,
                };
                picture(&look, 0.35)
            };
            poses.iter().map(draw).collect()
        })
        .collect();
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = (x / ZOOM, y / ZOOM);
            let c = &sheet[cy / CELL][cx / CELL];
            let at = c.get((cx % CELL) as i32, (cy % CELL) as i32);
            let px = match at {
                Some((col, a)) if a > 0.0 => col.map(|v| v as u8),
                _ => [58, 52, 54],
            };
            out.extend(px);
        }
    }
    std::fs::write(path, out)
}
