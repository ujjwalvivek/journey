/**--------------------------------------------------------------------------------
 *!  The workshop's own levels and its benchmark. The tuning panel is panel.rs.
 *?  workshop.ldtk holds the tuning playground. The benchmark is cut from the real floors as
 *?  it runs: a stretch of each, painted as the floor itself is. Neither is a floor: no
 *?  saves, no shrines counted, no book pages.
 *--------------------------------------------------------------------------------**/
use crate::art::world::Painted;
#[cfg(target_arch = "wasm32")]
use crate::art::world::Painting;
use crate::bot::play::{self, Hands, STRETCHES, Stretch};
use crate::ldtk::{self, LdtkEntity, LdtkLevel};
use engine::FrameStats;
use std::collections::VecDeque;

#[cfg(not(target_arch = "wasm32"))]
pub const WORKSHOP_PATH: &str = "game/assets/levels/workshop.ldtk";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Playground,
    Benchmark,
}

//? The levels a place in the workshop needs, painted while its board still hangs: all of the
//? benchmark's before it starts, so no floor is made, and nothing waits, in the middle of it.
pub struct GettingReady {
    pub place: Place,
    levels: usize,
    #[cfg(not(target_arch = "wasm32"))]
    jobs: Vec<(LdtkLevel, std::thread::JoinHandle<Painted>)>,
    //* No threads there: one after the other, a piece in each frame.
    #[cfg(target_arch = "wasm32")]
    jobs: std::collections::VecDeque<(LdtkLevel, Painting)>,
    #[cfg(target_arch = "wasm32")]
    done: Vec<(LdtkLevel, Painted)>,
}

impl GettingReady {
    pub fn new(place: Place, levels: Vec<LdtkLevel>, view: engine::Vec2) -> Self {
        Self {
            place,
            levels: levels.len(),
            #[cfg(not(target_arch = "wasm32"))]
            jobs: levels
                .into_iter()
                .map(|level| {
                    let source = level.clone();
                    let job = std::thread::spawn(move || Painted::paint(&source, view));
                    (level, job)
                })
                .collect(),
            #[cfg(target_arch = "wasm32")]
            jobs: levels
                .into_iter()
                .map(|level| {
                    let painting = Painting::new(&level, view);
                    (level, painting)
                })
                .collect(),
            #[cfg(target_arch = "wasm32")]
            done: Vec::new(),
        }
    }

    //? Shown beside the choice on the board.
    pub fn progress(&self) -> String {
        #[cfg(not(target_arch = "wasm32"))]
        let done = self.jobs.iter().filter(|(_, j)| j.is_finished()).count();
        #[cfg(target_arch = "wasm32")]
        let done = self.done.len();
        format!("PAINTING {done}/{}", self.levels)
    }

    //? Every level with its art, once the last is done.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll(&mut self) -> Option<Vec<(LdtkLevel, Painted)>> {
        if !self.jobs.iter().all(|(_, j)| j.is_finished()) {
            return None;
        }
        let jobs = std::mem::take(&mut self.jobs).into_iter();
        Some(
            jobs.filter_map(|(level, job)| Some((level, job.join().ok()?)))
                .collect(),
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub fn poll(&mut self) -> Option<Vec<(LdtkLevel, Painted)>> {
        let until = instant::Instant::now() + std::time::Duration::from_millis(30);
        if let Some((_, painting)) = self.jobs.front_mut()
            && painting.step(Some(until))
            && let Some((level, painting)) = self.jobs.pop_front()
        {
            self.done.push((level, painting.finish()));
        }
        self.jobs.is_empty().then(|| std::mem::take(&mut self.done))
    }
}

//? The tuning playground. Natively it is read from disk, so a save in LDtk shows the next
//? time it is opened.
pub fn playground() -> Option<LdtkLevel> {
    #[cfg(not(target_arch = "wasm32"))]
    let json = std::fs::read_to_string(WORKSHOP_PATH)
        .unwrap_or_else(|_| include_str!("../assets/levels/workshop.ldtk").to_string());
    #[cfg(target_arch = "wasm32")]
    let json = include_str!("../assets/levels/workshop.ldtk");
    ldtk::read_level(&json, Some(PLAYGROUND))
        .inspect_err(|e| log::error!("{PLAYGROUND}: {e}"))
        .ok()
}

//? A floor cut for the benchmark is named for it after this, so that it is painted as that
//? floor while the game does not take it for the floor itself.
pub const CUT: &str = "Workshop_";
const PLAYGROUND: &str = "Workshop_Playground";

//? The real floor as it is, but for her start and what would end the run or stop it: no
//? bosses, exits, offerings or moves to find.
pub fn cut(stretch: &Stretch, floor: LdtkLevel) -> LdtkLevel {
    let mut level = floor;
    let tile = level.grid_size as f32;
    level.entities.retain(|e| {
        !matches!(
            e.identifier.as_str(),
            "PlayerStart" | "Exit" | "Unlock" | "Offering"
        ) && LdtkLevel::field(e, "kind").as_deref() != Some("Warden")
    });
    let (col, row) = stretch.from;
    level.entities.push(LdtkEntity {
        identifier: "PlayerStart".to_string(),
        px: [col * tile + tile / 2.0, (row + 1.0) * tile],
        size: [tile, tile * 2.0],
        fields: Vec::new(),
    });
    level.identifier = format!("{CUT}{}", level.identifier);
    level
}

//? Recent frame times, for the numbers an average hides: the 1% low and the slowest frame.
#[derive(Debug, Clone, Default)]
pub struct Frames {
    ms: VecDeque<f32>,
    keep: usize,
}

impl Frames {
    pub fn new(keep: usize) -> Self {
        Self {
            ms: VecDeque::new(),
            keep,
        }
    }

    pub fn push(&mut self, ms: f32) {
        if self.ms.len() == self.keep {
            self.ms.pop_front();
        }
        self.ms.push_back(ms);
    }

    pub fn clear(&mut self) {
        self.ms.clear();
    }

    pub fn len(&self) -> usize {
        self.ms.len()
    }

    pub fn average_fps(&self) -> f32 {
        let total: f32 = self.ms.iter().sum();
        if total > 0.0 {
            1000.0 * self.ms.len() as f32 / total
        } else {
            0.0
        }
    }

    pub fn slowest_ms(&self) -> f32 {
        self.ms.iter().copied().fold(0.0, f32::max)
    }

    //? The frame rate of the slowest 1% of frames.
    pub fn one_percent_low(&self) -> f32 {
        if self.ms.is_empty() {
            return 0.0;
        }
        let mut sorted: Vec<f32> = self.ms.iter().copied().collect();
        sorted.sort_by(|a, b| b.total_cmp(a));
        let worst = sorted.len().div_ceil(100);
        let mean = sorted[..worst].iter().sum::<f32>() / worst as f32;
        if mean > 0.0 { 1000.0 / mean } else { 0.0 }
    }
}

//? One scene of the workshop goes over into the next, pixel by pixel.
pub const DISSOLVE_SECONDS: f32 = 0.5;

//? The benchmark: she plays a stretch of each floor (bot/play.rs) while every frame is
//? counted. The first moments of each, while it is painted and comes out of the dark, are not.
#[derive(Default)]
pub struct Bench {
    pub scene: usize,
    pub hands: Hands,
    //* Ticks she has played of this stretch.
    ticks: u64,
    scene_time: f32,
    //* Frames still to pass over after a scene is put in: its painting lands in one of them.
    settle: u8,
    frames: Frames,
    update_ms: f64,
    //* Ticks run in those frames: most frames have none when it runs fast.
    steps: u64,
    draw_ms: f64,
    sprites: u64,
    most_sprites: usize,
    //* Each scene's frames, their total time and the game's part of it, in milliseconds.
    floors: Vec<(usize, f32, f32)>,
    //* She died or stood still somewhere: the figures do not cover the whole of it.
    cut_short: bool,
}

//? A browser never draws faster than the screen.
pub const CAPPED: bool = cfg!(target_arch = "wasm32");

//? What the benchmark found, for the results board.
#[derive(Debug, Clone, PartialEq)]
pub struct Results {
    pub finished: bool,
    pub seconds: f32,
    pub frames: usize,
    pub average_fps: f32,
    pub one_percent_low: f32,
    pub slowest_ms: f32,
    pub average_ms: f32,
    pub update_ms: f32,
    pub draw_ms: f32,
    pub sprites: usize,
    pub most_sprites: usize,
    //* Each floor's average frame rate, and what the game itself takes of a frame, in ms.
    pub floors: Vec<(&'static str, f32, f32)>,
}

impl Results {
    //? The board's lines: a name and its figure.
    pub fn lines(&self) -> Vec<(&'static str, String)> {
        let mut lines = vec![
            ("AVERAGE FPS", format!("{:.0}", self.average_fps)),
            ("1% LOW", format!("{:.0} FPS", self.one_percent_low)),
            ("SLOWEST FRAME", format!("{:.1} MS", self.slowest_ms)),
            ("AVERAGE FRAME", format!("{:.2} MS", self.average_ms)),
            ("ONE TICK", format!("{:.2} MS", self.update_ms)),
            ("DRAWING", format!("{:.2} MS", self.draw_ms)),
            ("SPRITES", self.sprites.to_string()),
            ("MOST SPRITES", self.most_sprites.to_string()),
            (
                if self.finished {
                    "RUN"
                } else {
                    "RUN - CUT SHORT"
                },
                format!("{:.1} S - {} FRAMES", self.seconds, self.frames),
            ),
        ];
        if CAPPED {
            //* The frame rate only says what the screen does: the game's own part comes first.
            let work = self.update_ms + self.draw_ms;
            lines[3..6].rotate_left(1);
            lines[..6].rotate_left(3);
            lines.insert(0, ("WORK IN A FRAME", format!("{work:.2} MS")));
        }
        lines
    }

    //? Each floor's average frame rate, for the board's other side.
    pub fn by_floor(&self) -> Vec<(&'static str, String)> {
        self.floors
            .iter()
            .map(|(name, fps, ms)| {
                let figure = if CAPPED {
                    format!("{ms:.2}")
                } else {
                    format!("{fps:.0}")
                };
                (*name, figure)
            })
            .collect()
    }
}

//? Longest she may take over any one floor, in ticks; past it she is moved on to the next.
const LONGEST: u64 = 20 * 60;
const BENCH_WARMUP: f32 = 0.6;

//? What happens after this tick of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Run,
    Scene(usize),
    Done,
}

impl Bench {
    pub fn new() -> Self {
        Self {
            settle: 2,
            //* Two minutes at a thousand frames a second.
            frames: Frames::new(120_000),
            floors: vec![(0, 0.0, 0.0); STRETCHES.len()],
            ..Default::default()
        }
    }

    //? Count one frame. `dt` is this frame's time in seconds.
    pub fn record(&mut self, dt: f32, perf: FrameStats) {
        if self.settle > 0 {
            self.settle -= 1;
            return;
        }
        self.scene_time += dt;
        if self.scene_time < BENCH_WARMUP {
            return;
        }
        let ms = dt * 1000.0;
        self.frames.push(ms);
        let floor = &mut self.floors[self.scene];
        floor.0 += 1;
        floor.1 += ms;
        floor.2 += perf.update_ms + perf.draw_ms;
        self.update_ms += f64::from(perf.update_ms);
        self.steps += u64::from(perf.fixed_steps);
        self.draw_ms += f64::from(perf.draw_ms);
        self.sprites += perf.sprites as u64;
        self.most_sprites = self.most_sprites.max(perf.sprites);
    }

    //? One tick of her playing.
    pub fn play(&mut self, g: &crate::JourneyGame) {
        play::run(&mut self.hands, g, self.ticks, self.scene);
        self.ticks += 1;
    }

    //? Whether she is through this stretch, and what comes next.
    pub fn progress(&mut self, dead: bool, at: engine::Vec2) -> Next {
        let there = self.hands.been >= STRETCHES[self.scene].by.len();
        let late = self.ticks > LONGEST;
        if !there && !dead && !late {
            return Next::Run;
        }
        let how = match (there, dead) {
            (true, _) => "through",
            (_, true) => "DIED",
            _ => "STUCK",
        };
        let name = STRETCHES[self.scene].name;
        log::debug!("BENCH {name}: {how} after {} ticks at {at}", self.ticks);
        self.cut_short |= !there;
        if self.scene + 1 < STRETCHES.len() {
            self.scene += 1;
            self.hands = Hands::default();
            self.ticks = 0;
            self.scene_time = 0.0;
            self.settle = 2;
            Next::Scene(self.scene)
        } else {
            Next::Done
        }
    }

    pub fn results(&self) -> Results {
        let n = self.frames.len();
        let per = |total: f64| {
            if n > 0 {
                (total / n as f64) as f32
            } else {
                0.0
            }
        };
        let total_ms: f32 = self.frames.ms.iter().sum();
        Results {
            finished: !self.cut_short,
            seconds: total_ms / 1000.0,
            frames: n,
            average_fps: self.frames.average_fps(),
            one_percent_low: self.frames.one_percent_low(),
            slowest_ms: self.frames.slowest_ms(),
            average_ms: if n > 0 { total_ms / n as f32 } else { 0.0 },
            update_ms: (self.update_ms / self.steps.max(1) as f64) as f32,
            draw_ms: per(self.draw_ms),
            sprites: if n > 0 {
                (self.sprites / n as u64) as usize
            } else {
                0
            },
            most_sprites: self.most_sprites,
            floors: STRETCHES
                .iter()
                .zip(&self.floors)
                .map(|(scene, &(count, ms, work))| {
                    let fps = if ms > 0.0 {
                        1000.0 * count as f32 / ms
                    } else {
                        0.0
                    };
                    (scene.name, fps, work / count.max(1) as f32)
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_percent_low_is_the_slowest_frames() {
        let mut f = Frames::new(1000);
        for _ in 0..198 {
            f.push(10.0);
        }
        f.push(50.0);
        f.push(30.0);
        //* 200 frames: the worst 2 average 40 ms.
        assert!((f.one_percent_low() - 25.0).abs() < 0.01);
        assert_eq!(f.slowest_ms(), 50.0);
    }

    #[test]
    fn frames_keep_only_the_last() {
        let mut f = Frames::new(3);
        for ms in [1.0, 2.0, 3.0, 4.0] {
            f.push(ms);
        }
        assert_eq!(f.len(), 3);
        assert_eq!(f.slowest_ms(), 4.0);
    }

    #[test]
    fn workshop_levels_read() {
        let level = playground().expect("the playground reads");
        assert_eq!(
            level
                .entities
                .iter()
                .filter(|e| e.identifier == "PlayerStart")
                .count(),
            1
        );
        for scene in &STRETCHES {
            let n = STRETCHES.iter().position(|s| s.name == scene.name).unwrap();
            let floor = crate::level::Level::read_floor(n).expect("the floor reads");
            let materials = floor.materials.clone();
            let cut = cut(scene, floor);
            assert!(cut.materials == materials, "{} is changed", scene.name);
            let starts = cut
                .entities
                .iter()
                .filter(|e| e.identifier == "PlayerStart")
                .count();
            assert_eq!(starts, 1, "{}", scene.name);
            assert!(
                !cut.entities.iter().any(|e| e.identifier == "Exit"),
                "{}",
                scene.name
            );
        }
    }
}
