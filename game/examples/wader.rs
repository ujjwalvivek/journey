//! Writes a sheet of the furnaces' Warden in his poses, without running the game:
//! `cargo run --release --example wader -- out.ppm`
use engine::Vec2;
use game::art::wader::{H, W, WAIST, picture};
use game::enemy::{Enemy, EnemyState, EnemyType};
use game::wader::{Act, Wade};

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("wader.ppm".into());
    let aim = |t: u16| EnemyState::Aim { timer: t };
    let up = |t: u16| EnemyState::MeleeWindup { timer: t };
    let after = EnemyState::Cooldown { timer: 20 };
    let bowed = EnemyState::Staggered { timer: 60 };
    use Act::{Ball, Hammer, Wave};
    //* State, act, ticks since, thrown from behind, bowed, cracks, wading.
    let poses = [
        (EnemyState::Approach, Hammer, 99, 0.0, 0.0, 0, 70.0),
        (up(30), Hammer, 99, 0.0, 0.0, 0, 0.0),
        (up(12), Hammer, 99, 0.0, 0.0, 0, 0.0),
        (up(4), Hammer, 99, 0.0, 0.0, 0, 0.0),
        (EnemyState::Attacking, Hammer, 1, 0.0, 0.0, 1, 0.0),
        (after, Hammer, 12, 0.0, 0.0, 1, 0.0),
        (aim(34), Ball, 99, 0.0, 0.0, 1, 0.0),
        (aim(24), Ball, 99, 0.0, 0.0, 1, 0.0),
        (aim(10), Ball, 99, 0.0, 0.0, 1, 0.0),
        (aim(3), Ball, 99, 0.0, 0.0, 1, 0.0),
        (aim(1), Ball, 99, 0.0, 0.0, 1, 0.0),
        (aim(1), Ball, 99, 1.0, 0.0, 1, 0.0),
        (after, Ball, 3, 1.0, 0.0, 2, 0.0),
        (after, Ball, 10, 1.0, 0.0, 2, 0.0),
        (after, Ball, 18, 1.0, 0.0, 2, 0.0),
        (aim(14), Wave, 99, 0.0, 0.0, 2, 0.0),
        (aim(3), Wave, 99, 0.0, 0.0, 2, 0.0),
        (after, Wave, 1, 0.0, 0.0, 2, 0.0),
        (bowed, Hammer, 99, 0.0, 0.5, 2, 0.0),
        (bowed, Hammer, 99, 0.0, 1.0, 2, 0.0),
    ];
    const ACROSS: usize = 5;
    let (cw, ch) = (W as usize, 200usize);
    let (w, h) = (cw * ACROSS, ch * poses.len().div_ceil(ACROSS));
    let mut px = vec![[96u8, 58, 44]; w * h];
    for (n, &(state, act, since, behind, bow, cracks, speed)) in poses.iter().enumerate() {
        let mut e = Enemy::new(Vec2::new(300.0, 162.0), EnemyType::Warden);
        let mut wade = Wade::new(0.0, 600.0, 200.0);
        (wade.act, wade.since, wade.behind, wade.bow) = (act, since, behind, bow);
        (e.state, e.cracks) = (state, cracks);
        e.windup_total = 46;
        e.entity.facing_right = true;
        e.entity.velocity = Vec2::new(speed, 0.0);
        let (c, _) = picture(&e, &wade, 0.35 + n as f32 * 0.21);
        for y in 0..ch {
            for x in 0..cw {
                let Some((col, a)) = c.get(x as i32, y as i32) else {
                    continue;
                };
                let i = ((n / ACROSS) * ch + y) * w + (n % ACROSS) * cw + x;
                if a > 0.0 {
                    px[i] = col.map(|v| v as u8);
                }
                //* The surface, to see what stands over it.
                if y == WAIST.y as usize && x % 4 == 0 || y > WAIST.y as usize && (x + y) % 2 == 0 {
                    px[i] = [236, 120, 40];
                }
            }
        }
    }
    let _ = H;
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    out.extend(px.iter().flatten());
    std::fs::write(path, out)
}
