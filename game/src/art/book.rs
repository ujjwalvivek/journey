/**--------------------------------------------------------------------------------
 *!  The drawings in the Listener's book (book.rs): scratched into a dark plate and lit by
 *?  whatever lamp was near, so all of them are in one metal, light out of dark. Whoever she
 *?  meets is posed from the game's own figures; the animals and things are drawn for it.
 *?  Hers is the one that is blue.
 *--------------------------------------------------------------------------------**/
use super::canvas::{Canvas, Rgb, fbm, mix, rand01, rgb};
use super::ringer::{self, Look};
use super::tuner::{disc, fill_polygon, line, outline};
use super::world::paint_bell;
use crate::book::{ENTRIES, Leaf};
use crate::enemy::{Enemy, EnemyState, EnemyType};
use engine::Vec2;

//? A drawing, in pixels twice the size of the screen's.
pub const W: i32 = 114;
pub const H: i32 = 56;
//? What the little one on the left leaf shows of it, at the screen's own size.
pub const SMALL: (i32, i32) = (36, 32);
const FLOOR: i32 = 51;

const ETCHED: [Rgb; 6] = [
    rgb(30, 19, 16),
    rgb(62, 40, 27),
    rgb(104, 69, 40),
    rgb(156, 109, 62),
    rgb(208, 160, 98),
    rgb(248, 218, 158),
];
const HERS: [Rgb; 6] = [
    rgb(20, 22, 34),
    rgb(38, 50, 82),
    rgb(62, 92, 150),
    rgb(104, 148, 212),
    rgb(162, 202, 246),
    rgb(232, 244, 255),
];

const fn grey(l: u8) -> Rgb {
    rgb(l, l, l)
}

fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn oval(c: &mut Canvas, mid: Vec2, r: Vec2, lean: f32, col: Rgb) {
    let (s, k) = lean.sin_cos();
    let points: Vec<Vec2> = (0..28)
        .map(|i| {
            let a = i as f32 / 28.0 * std::f32::consts::TAU;
            let p = at(a.cos() * r.x, a.sin() * r.y);
            mid + at(p.x * k - p.y * s, p.x * s + p.y * k)
        })
        .collect();
    fill_polygon(c, &points, col);
}

fn lay(c: &mut Canvas, from: &Canvas, off: (i32, i32)) {
    for y in 0..from.h as i32 {
        for x in 0..from.w as i32 {
            if let Some((col, a)) = from.get(x, y)
                && a > 0.0
            {
                c.set(x + off.0, y + off.1, col, 1.0);
            }
        }
    }
}

fn worker(kind: EnemyType, warden: bool) -> Canvas {
    let hung = kind == EnemyType::Rigger;
    let look = Look {
        pos: Vec2::ZERO,
        facing_right: true,
        //* With his hammer up, or there is none to be seen.
        state: if kind == EnemyType::Ringer {
            EnemyState::MeleeWindup { timer: 8 }
        } else {
            EnemyState::Idle
        },
        windup_t: 0.55,
        attack_t: 0.0,
        walking: false,
        targeted: false,
        dead_fade: 0.0,
        kind,
        warden,
        ring: 0.0,
        hang: hung.then_some((at(0.0, -60.0), 60.0, 0.2)),
        speed: 0.0,
        cracks: 0,
        stagger_t: 0.0,
        dip: 0.0,
        glints: false,
        mould: true,
        shade: 0.0,
        held: None,
    };
    ringer::picture(&look, 0.35)
}

fn shaft_warden() -> Canvas {
    let look = Look {
        hang: Some((at(0.0, -90.0), 90.0, 0.25)),
        kind: EnemyType::Warden,
        warden: true,
        ..plain()
    };
    ringer::picture(&look, 0.35)
}

fn plain() -> Look {
    let e = Enemy::new(Vec2::ZERO, EnemyType::Ringer);
    let mut look = Look::from_enemy(&e, &crate::combat::MoveDatabase::default(), false);
    look.facing_right = true;
    look
}

fn furnace_warden() -> Canvas {
    let mut e = Enemy::new(Vec2::ZERO, EnemyType::Warden);
    e.entity.facing_right = true;
    let wade = crate::wader::Wade::new(0.0, 600.0, 200.0);
    super::wader::picture(&e, &wade, 0.35).0
}

//? The figure or the thing itself, before it is scratched into the plate.
fn subject(leaf: Leaf) -> Canvas {
    let mut c = Canvas::new(W as u32, H as u32);
    let mid = W / 2;
    let stand = |c: &mut Canvas, from: &Canvas| {
        lay(c, from, (mid - 52, FLOOR - 90));
    };
    match leaf {
        Leaf::Tower | Leaf::Hall | Leaf::Shafts | Leaf::Furnaces | Leaf::Casting | Leaf::Pit => {
            let floor = leaf as usize;
            let from = [8, 96, 60, 20, 178, 108][floor];
            for y in 0..H {
                for x in 0..W {
                    let py = (y - 6).clamp(0, 43);
                    c.set(x, y, super::pages::storey(floor, from + x, py), 1.0);
                }
            }
        }
        Leaf::Ringer => stand(&mut c, &worker(EnemyType::Ringer, false)),
        Leaf::Caster => stand(&mut c, &worker(EnemyType::Caster, false)),
        Leaf::Bearer => stand(&mut c, &worker(EnemyType::Bearer, false)),
        Leaf::Stoker => stand(&mut c, &worker(EnemyType::Stoker, false)),
        Leaf::Moulder => stand(&mut c, &worker(EnemyType::Moulder, false)),
        Leaf::Rigger => lay(
            &mut c,
            &worker(EnemyType::Rigger, false),
            (mid - 52, FLOOR - 92),
        ),
        Leaf::TowerWarden => stand(&mut c, &worker(EnemyType::Warden, true)),
        Leaf::HallWarden => {
            let him = worker(EnemyType::Warden, true);
            for y in 0..him.h as i32 {
                for x in 0..him.w as i32 {
                    if let Some((col, a)) = him.get(x, y)
                        && a > 0.0
                    {
                        c.set(mid + 52 - x, y + FLOOR - 90, col, 1.0);
                    }
                }
            }
        }
        Leaf::ShaftWarden => lay(&mut c, &shaft_warden(), (mid - 52, FLOOR - 92)),
        Leaf::FurnaceWarden => lay(&mut c, &furnace_warden(), (mid - 100, -90)),
        Leaf::Listener => {
            //* Their forks, in a row.
            for x in [20, 50] {
                for y in 16..FLOOR {
                    c.set(x, y, grey(90), 1.0);
                }
            }
            for x in 17..54 {
                c.set(x, 16, grey(150), 1.0);
                c.set(x, 17, grey(70), 1.0);
            }
            for i in 0..6 {
                let (x, long) = (23 + i * 5, 18 - i);
                for y in 18..18 + long {
                    let prongs = y - 18 > long / 3;
                    for dx in if prongs { [-1, 1] } else { [0, 0] } {
                        c.set(x + dx, y, grey(230), 1.0);
                    }
                }
            }
            lay(
                &mut c,
                &super::tuner::portrait(true),
                (mid - 22, FLOOR - 52),
            );
        }
        Leaf::Founder => lay(&mut c, &super::founder::portrait(), (mid - 108, -97)),
        //* Under a bell with nobody else to ring it.
        Leaf::Tuner => {
            for y in 0..9 {
                c.set(mid + 12, y, grey(120), 1.0);
            }
            paint_bell(&mut c, mid + 4, 8, 17, 17, 1.0);
            lay(
                &mut c,
                &super::tuner::portrait(false),
                (mid - 40, FLOOR - 52),
            );
        }
        Leaf::Pigeons => {
            pigeon(&mut c, at(44.0, 50.0), 1.0);
            pigeon(&mut c, at(80.0, 50.0), -0.8);
        }
        Leaf::Mouse => mouse(&mut c),
        Leaf::Moths => moths(&mut c),
        Leaf::Bats => {
            for (x, k) in [(26.0, 0.8), (57.0, 1.0), (88.0, 0.8)] {
                bat(&mut c, at(x, 3.0), k);
            }
        }
        Leaf::Cat => cat(&mut c),
        Leaf::Rats => rat(&mut c),
        Leaf::Shrines => super::world::paint_shrine(&mut c, mid - 17, FLOOR - 43),
        Leaf::Hammers => {
            for x in -7..7 {
                for y in 0..14 {
                    c.set(mid + x, y, grey(if x < -4 { 170 } else { 104 }), 1.0);
                }
            }
            let head = super::hammer::head();
            lay(&mut c, head, (mid - head.w as i32 / 2, 8));
        }
        Leaf::Ladles => {
            let ladle = super::pour::ladle();
            for x in [mid - 22, mid + 18] {
                for y in 0..8 {
                    c.set(x, y, grey(if y % 4 < 2 { 170 } else { 70 }), 1.0);
                }
            }
            lay(&mut c, ladle, (mid - 34, 4));
            for y in 6..H {
                for x in 0..3 {
                    c.set(mid + 30 + x, y, grey(255), 1.0);
                }
            }
        }
        Leaf::GreatBell => paint_bell(&mut c, mid - 33, 2, 66, 60, 1.0),
    }
    if matches!(
        leaf,
        Leaf::Pigeons | Leaf::Mouse | Leaf::Moths | Leaf::Bats | Leaf::Cat | Leaf::Rats
    ) {
        outline(&mut c);
    }
    c
}

//? Its feet at `foot`; `k` its size, below 0 turned the other way.
fn pigeon(c: &mut Canvas, foot: Vec2, k: f32) {
    let p = |x: f32, y: f32| foot + at(x * k, y * k.abs());
    let z = k.abs();
    for x in [-1.0, 4.0] {
        line(c, p(x, -7.0), p(x + 0.5, 0.0), 1.4, grey(150));
        line(c, p(x - 1.0, 0.0), p(x + 3.5, 0.0), 1.0, grey(150));
    }
    fill_polygon(
        c,
        &[
            p(-9.0, -17.0),
            p(-21.0, -8.0),
            p(-18.0, -5.0),
            p(-6.0, -8.0),
        ],
        grey(88),
    );
    oval(
        c,
        p(0.0, -14.0),
        at(12.0, 8.2) * z,
        -0.35 * k.signum(),
        grey(150),
    );
    fill_polygon(
        c,
        &[p(4.0, -19.0), p(6.0, -29.0), p(12.0, -28.0), p(13.0, -14.0)],
        grey(120),
    );
    disc(c, p(9.5, -29.0), 4.6 * z, grey(176));
    oval(
        c,
        p(-4.0, -14.5),
        at(9.5, 4.8) * z,
        -0.45 * k.signum(),
        grey(104),
    );
    for i in 0..2 {
        let x = -8.0 + 4.0 * i as f32;
        line(c, p(x, -16.5), p(x + 2.5, -10.0), 1.4, grey(48));
    }
    fill_polygon(
        c,
        &[p(13.0, -30.0), p(17.5, -27.5), p(13.0, -27.0)],
        grey(220),
    );
    disc(c, p(11.0, -30.0), 1.2 * z, grey(12));
}

fn mouse(c: &mut Canvas) {
    //* The heap, curls over curls, and it sitting up beside it.
    for i in 0..190 {
        let r = |k: u32| rand01(i, 7, k);
        let x = 34.0 + (r(1) + r(2) - 1.0) * 30.0;
        let high = 22.0 * (1.0 - ((x - 34.0) / 30.0).powi(2));
        let p = at(x, FLOOR as f32 - r(3) * high);
        let turn = at(2.0 + 2.0 * r(4), -1.0 - 1.5 * r(5));
        line(c, p, p + turn, 1.0, grey((70.0 + 150.0 * r(6)) as u8));
    }
    let f = FLOOR as f32;
    line(c, at(70.0, f - 1.5), at(58.0, f - 1.0), 1.4, grey(140));
    line(c, at(58.0, f - 1.0), at(50.0, f - 4.0), 1.2, grey(120));
    oval(c, at(76.0, f - 8.0), at(8.5, 8.0), 0.0, grey(138));
    oval(c, at(80.0, f - 16.0), at(5.6, 6.0), 0.4, grey(150));
    oval(c, at(84.0, f - 21.0), at(6.4, 4.2), 0.35, grey(160));
    for x in [78.0, 83.0] {
        disc(c, at(x, f - 26.0), 3.4, grey(176));
        disc(c, at(x + 0.4, f - 25.6), 1.8, grey(110));
    }
    disc(c, at(85.0, f - 22.0), 1.1, grey(8));
    disc(c, at(90.5, f - 19.4), 1.0, grey(220));
    line(c, at(83.0, f - 14.0), at(88.0, f - 16.5), 1.6, grey(190));
    line(c, at(76.0, f - 0.5), at(83.0, f - 0.5), 1.6, grey(180));
}

fn moths(c: &mut Canvas) {
    let lamp = at(57.0, 24.0);
    for y in 36..H {
        c.set(57, y, grey(140), 1.0);
    }
    for (y, half) in [(10.0, 3.0), (12.0, 6.0), (14.0, 9.0)] {
        line(
            c,
            lamp + at(-half, y - 24.0),
            lamp + at(half, y - 24.0),
            2.0,
            grey(120),
        );
    }
    fill_polygon(
        c,
        &[
            lamp + at(-7.0, -8.0),
            lamp + at(7.0, -8.0),
            lamp + at(6.0, 11.0),
            lamp + at(-6.0, 11.0),
        ],
        grey(206),
    );
    oval(c, lamp + at(0.0, 2.0), at(2.6, 6.0), 0.0, grey(255));
    for x in [-7.0, 7.0] {
        line(
            c,
            lamp + at(x, -8.0),
            lamp + at(x * 0.86, 11.0),
            1.4,
            grey(90),
        );
    }
    line(
        c,
        lamp + at(-8.0, 12.0),
        lamp + at(8.0, 12.0),
        2.0,
        grey(120),
    );
    for (x, y, k, lean) in [
        (34.0, 17.0, 1.0, -0.4),
        (82.0, 12.0, 0.8, 0.5),
        (77.0, 33.0, 1.1, 0.2),
        (41.0, 37.0, 0.7, -0.9),
        (97.0, 25.0, 0.6, 0.9),
    ] {
        let turn = |p: Vec2| super::tuner::rotate(p * k, lean) + at(x, y);
        for s in [-1.0, 1.0] {
            let fore = [
                at(0.0, -2.0),
                at(9.0 * s, -8.0),
                at(10.0 * s, -2.0),
                at(1.0 * s, 2.0),
            ];
            let hind = [
                at(0.0, 0.0),
                at(7.0 * s, 1.0),
                at(5.5 * s, 6.5),
                at(0.5 * s, 4.0),
            ];
            fill_polygon(c, &hind.map(turn), grey(140));
            fill_polygon(c, &fore.map(turn), grey(206));
            disc(c, turn(at(6.5 * s, -4.0)), 1.1, grey(90));
        }
        line(c, turn(at(0.0, -3.0)), turn(at(0.0, 5.0)), 1.8, grey(90));
    }
}

fn bat(c: &mut Canvas, hook: Vec2, k: f32) {
    let p = |x: f32, y: f32| hook + at(x, y) * k;
    for x in [-2.0, 2.0] {
        line(c, p(x, 0.0), p(x, 6.0), 1.4, grey(150));
    }
    oval(c, p(0.0, 18.0), at(5.5, 13.0) * k, 0.0, grey(128));
    for s in [-1.0, 1.0] {
        fill_polygon(
            c,
            &[
                p(1.5 * s, 8.0),
                p(9.0 * s, 10.0),
                p(11.5 * s, 22.0),
                p(6.0 * s, 34.0),
                p(1.0 * s, 28.0),
            ],
            grey(74),
        );
        line(c, p(9.0 * s, 10.0), p(6.0 * s, 33.0), 1.0, grey(126));
        line(c, p(3.0 * s, 9.0), p(3.0 * s, 30.0), 1.0, grey(104));
        fill_polygon(
            c,
            &[p(1.2 * s, 38.0), p(5.0 * s, 37.0), p(5.4 * s, 45.0)],
            grey(140),
        );
    }
    oval(c, p(0.0, 36.0), at(5.0, 4.6) * k, 0.0, grey(164));
    for s in [-1.0, 1.0] {
        disc(c, p(2.0 * s, 37.0), 0.9, grey(10));
    }
}

fn cat(c: &mut Canvas) {
    let f = FLOOR as f32;
    oval(c, at(50.0, f - 11.0), at(27.0, 12.5), 0.05, grey(112));
    oval(c, at(34.0, f - 10.0), at(12.0, 11.0), 0.0, grey(128));
    for (x, y, w) in [(42.0, 19.0, 9.0), (51.0, 21.0, 9.0), (60.0, 19.5, 8.0)] {
        line(c, at(x, f - y), at(x + 3.0, f - y + w), 1.6, grey(60));
    }
    oval(c, at(80.0, f - 12.0), at(11.0, 8.5), 0.1, grey(140));
    for x in [73.5, 84.0] {
        fill_polygon(
            c,
            &[
                at(x - 1.5, f - 18.0),
                at(x + 1.5, f - 26.0),
                at(x + 5.5, f - 18.5),
            ],
            grey(140),
        );
        fill_polygon(
            c,
            &[
                at(x + 0.6, f - 19.0),
                at(x + 2.0, f - 23.0),
                at(x + 3.8, f - 19.0),
            ],
            grey(70),
        );
    }
    //* One shut, one not.
    line(c, at(75.0, f - 12.5), at(79.0, f - 11.8), 1.2, grey(16));
    oval(c, at(85.0, f - 12.6), at(2.6, 1.8), 0.0, grey(250));
    line(c, at(85.0, f - 14.0), at(85.0, f - 11.0), 1.0, grey(8));
    disc(c, at(81.2, f - 9.0), 1.1, grey(210));
    //* Round its feet.
    for i in 0..44 {
        let t = i as f32 / 43.0;
        let p = at(24.0 + 46.0 * t, f - 3.0 + (t * 3.1).sin() * 1.6);
        disc(
            c,
            p,
            2.4 - 0.7 * t,
            grey(if (i / 6) % 2 == 0 { 158 } else { 120 }),
        );
    }
}

fn rat(c: &mut Canvas) {
    let f = FLOOR as f32;
    let mut last = at(34.0, f - 7.0);
    for i in 1..24 {
        let t = i as f32 / 23.0;
        let p = at(34.0 - 26.0 * t, f - 7.0 + 5.0 * t + (t * 6.0).sin() * 2.0);
        line(c, last, p, 2.2 - 1.2 * t, grey(150));
        last = p;
    }
    oval(c, at(50.0, f - 11.0), at(18.0, 10.0), -0.06, grey(112));
    oval(c, at(68.0, f - 10.0), at(12.0, 7.4), 0.12, grey(124));
    fill_polygon(
        c,
        &[
            at(74.0, f - 16.0),
            at(91.0, f - 8.5),
            at(90.0, f - 6.0),
            at(72.0, f - 4.5),
        ],
        grey(136),
    );
    disc(c, at(72.5, f - 17.0), 4.0, grey(164));
    disc(c, at(73.0, f - 16.6), 2.2, grey(92));
    disc(c, at(80.0, f - 11.6), 1.3, grey(6));
    disc(c, at(91.0, f - 7.2), 1.4, grey(220));
    for (x, y) in [(99.0, -11.0), (100.0, -7.0), (98.0, -3.6)] {
        line(c, at(88.0, f - 7.0), at(x, f + y), 0.8, grey(120));
    }
    for x in [44.0, 56.0, 70.0] {
        line(c, at(x, f - 4.0), at(x + 2.0, f - 0.5), 2.2, grey(150));
        line(
            c,
            at(x + 1.0, f - 0.5),
            at(x + 6.0, f - 0.5),
            1.2,
            grey(170),
        );
    }
    for i in 0..40 {
        let p = at(
            36.0 + 34.0 * rand01(i, 1, 3),
            f - 18.0 + 12.0 * rand01(i, 2, 3),
        );
        if c.get(p.x as i32, p.y as i32).is_some_and(|q| q.1 > 0.0) {
            line(c, p, p + at(-2.5, 1.0), 0.8, grey(72));
        }
    }
}

//? A page's drawing, done: what it is of, cut light into the dark plate.
pub fn drawing(leaf: Leaf) -> Canvas {
    let from = subject(leaf);
    let hers = leaf == Leaf::Tuner;
    let whole = (leaf as usize) < crate::book::ACROSS;
    let mut c = Canvas::new(W as u32, H as u32);
    let seed = 1200 + leaf as u32;
    let bayer = |x: i32, y: i32| {
        const M: [[f32; 4]; 4] = [
            [0.0, 8.0, 2.0, 10.0],
            [12.0, 4.0, 14.0, 6.0],
            [3.0, 11.0, 1.0, 9.0],
            [15.0, 7.0, 13.0, 5.0],
        ];
        (M[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0
    };
    for y in 0..H {
        for x in 0..W {
            let edge = x.min(y).min(W - 1 - x).min(H - 1 - y) as f32;
            let tones = |l: f32, set: &[Rgb; 6]| {
                let f = l.clamp(0.0, 1.0) * 5.0;
                let i = (f as usize).min(4);
                set[if f - i as f32 > bayer(x, y) { i + 1 } else { i }]
            };
            let seen = from.get(x, y).filter(|p| p.1 > 0.0);
            let col = match seen {
                Some((p, _)) => {
                    let l = (0.30 * p[0] + 0.59 * p[1] + 0.11 * p[2]) / 255.0;
                    let l = if whole {
                        l.powf(0.75)
                    } else {
                        l.powf(0.5) * 1.12 - 0.08
                    };
                    tones(
                        l * 1.02,
                        if hers && x < W / 2 + 3 {
                            &HERS
                        } else {
                            &ETCHED
                        },
                    )
                }
                None => {
                    //* Strokes of the point, all one way, lighter round the middle.
                    let off = at(
                        (x - W / 2) as f32 / (W as f32 * 0.5),
                        (y - H / 2) as f32 / (H as f32 * 0.6),
                    );
                    let near = (1.0 - off.length()).max(0.0);
                    let wander = fbm(x as f32 * 0.09, y as f32 * 0.09, seed, 2) * 3.0;
                    let stroke = (x + y * 2 + wander as i32).rem_euclid(5) == 0;
                    let floor = y >= FLOOR && !matches!(leaf, Leaf::Bats);
                    let l = if y == FLOOR && floor && rand01(x / 3, 1, seed) < 0.86 {
                        0.42
                    } else if stroke {
                        0.10 + 0.22 * near
                    } else {
                        0.06 * near
                    };
                    tones(l, &ETCHED)
                }
            };
            c.set(
                x,
                y,
                mix(col, ETCHED[0], 0.5 * (1.0 - edge / 3.0).max(0.0)),
                1.0,
            );
        }
    }
    c
}

//? Where in its drawing the little one looks: its top left.
pub fn glance(leaf: Leaf) -> (i32, i32) {
    let mid = (W - SMALL.0) / 2;
    match leaf {
        Leaf::Pigeons => (28, 14),
        Leaf::Mouse => (62, 16),
        Leaf::Cat => (62, 14),
        Leaf::Rats => (58, 16),
        Leaf::Founder | Leaf::FurnaceWarden => (mid, 4),
        Leaf::Listener => (44, 20),
        Leaf::Tower => (26, 12),
        Leaf::Furnaces => (mid - 6, 14),
        Leaf::Casting => (70, 14),
        Leaf::Pit => (16, 10),
        Leaf::Hall | Leaf::Shafts => (mid, 10),
        Leaf::Ringer => (mid - 3, 6),
        Leaf::Caster | Leaf::Bearer | Leaf::Rigger | Leaf::Stoker => (mid, 12),
        Leaf::Moulder | Leaf::TowerWarden | Leaf::HallWarden | Leaf::ShaftWarden => (mid, 1),
        Leaf::Hammers => (mid, 4),
        Leaf::Ladles => (mid + 16, 2),
        Leaf::Tuner => (mid - 2, 14),
        Leaf::Bats | Leaf::Moths => (mid, 8),
        _ => (mid, FLOOR - SMALL.1 + 2),
    }
}

//? All of them, one under the other.
pub fn sheet() -> Canvas {
    let mut all = Canvas::new(W as u32, (H as usize * ENTRIES.len()) as u32);
    for (i, e) in ENTRIES.iter().enumerate() {
        lay(&mut all, &drawing(e.leaf), (0, i as i32 * H));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_something_drawn_on_it() {
        for e in &ENTRIES {
            let c = subject(e.leaf);
            let inked = (0..H)
                .flat_map(|y| (0..W).map(move |x| (x, y)))
                .filter(|&(x, y)| c.get(x, y).is_some_and(|p| p.1 > 0.0))
                .count();
            assert!(inked > 250, "{} has {inked}", e.name);
            let (x, y) = glance(e.leaf);
            assert!(x >= 0 && y >= 0 && x + SMALL.0 <= W && y + SMALL.1 <= H);
        }
    }
}
