/**--------------------------------------------------------------------------------
 *!  The game clock: fixed ticks, the beat, and hitstop.
 *?  Everything that must line up with the music counts fixed ticks. A step (one
 *?  16th note) is a whole number of ticks, so the beat never drifts against the
 *?  simulation. Hitstop holds gameplay but never the clock: the music keeps time
 *?  through a freeze, and enemies that strike on the beat stay on it.
 *--------------------------------------------------------------------------------**/
use crate::config::SIM_HZ;

//? Steps per beat: 4 means a step is a 16th note.
pub const STEPS_PER_BEAT: u32 = 4;

//? Tempos at which a 16th note is a whole number of ticks at 60 Hz.
//? 75 BPM = 12 ticks, 90 = 10, 100 = 9, 150 = 6, 180 = 5.
pub fn ticks_per_step(bpm: u32) -> Option<u32> {
    let ticks_per_minute = SIM_HZ * 60;
    let steps_per_minute = bpm * STEPS_PER_BEAT;
    if bpm == 0 || !ticks_per_minute.is_multiple_of(steps_per_minute) {
        return None;
    }
    Some(ticks_per_minute / steps_per_minute)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beat {
    ticks_per_step: u32,
    tick: u64,
}

impl Beat {
    //? Panics in debug builds for a tempo that does not land on whole ticks.
    pub fn new(bpm: u32) -> Self {
        let ticks_per_step = ticks_per_step(bpm).unwrap_or_else(|| {
            debug_assert!(false, "{bpm} BPM is not a whole number of ticks per step");
            9
        });
        Self {
            ticks_per_step,
            tick: 0,
        }
    }

    pub fn advance(&mut self) {
        self.tick += 1;
    }

    pub fn reset(&mut self) {
        self.tick = 0;
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn ticks_per_step(&self) -> u32 {
        self.ticks_per_step
    }

    pub fn ticks_per_beat(&self) -> u32 {
        self.ticks_per_step * STEPS_PER_BEAT
    }

    pub fn bpm(&self) -> u32 {
        SIM_HZ * 60 / self.ticks_per_beat()
    }

    //? Index of the current step (16th note) since the clock started.
    pub fn step(&self) -> u64 {
        self.tick / self.ticks_per_step as u64
    }

    //? True on the first tick of a step.
    pub fn on_step(&self) -> bool {
        self.tick.is_multiple_of(self.ticks_per_step as u64)
    }

    //? True on the first tick of a beat.
    pub fn on_beat(&self) -> bool {
        self.tick.is_multiple_of(self.ticks_per_beat() as u64)
    }

    //? Ticks from now until `step` starts; 0 if it has started or passed.
    pub fn ticks_until_step(&self, step: u64) -> u64 {
        (step * self.ticks_per_step as u64).saturating_sub(self.tick)
    }

    //? Signed distance in ticks to the nearest step start: negative means the
    //? step is still ahead, positive means it just passed. Used to judge whether
    //? an action landed on the beat.
    pub fn offset_from_nearest_step(&self) -> i32 {
        let tps = self.ticks_per_step as i64;
        let into = (self.tick % self.ticks_per_step as u64) as i64;
        if into * 2 <= tps {
            into as i32
        } else {
            (into - tps) as i32
        }
    }
}

//? The game's clock for one session of play: the beat plus hitstop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameClock {
    pub beat: Beat,
    hitstop: u16,
    //* Ticks in which gameplay ran. Timers that should pause during hitstop
    //* (input buffers, coyote time) count these, not raw ticks.
    play_tick: u64,
}

impl GameClock {
    pub fn new(bpm: u32) -> Self {
        Self {
            beat: Beat::new(bpm),
            hitstop: 0,
            play_tick: 0,
        }
    }

    //? Another tempo, from its first beat. Gameplay's own timers run on.
    pub fn set_bpm(&mut self, bpm: u32) {
        self.beat = Beat::new(bpm);
    }

    //? Hold gameplay for `ticks` fixed ticks. Overlapping hitstops keep the longer one.
    pub fn hitstop(&mut self, ticks: u16) {
        self.hitstop = self.hitstop.max(ticks);
    }

    pub fn hitstop_remaining(&self) -> u16 {
        self.hitstop
    }

    pub fn play_tick(&self) -> u64 {
        self.play_tick
    }

    //? Call once per fixed tick. The beat always advances; returns false while
    //? hitstop holds gameplay this tick.
    pub fn tick(&mut self) -> bool {
        self.beat.advance();
        if self.hitstop > 0 {
            self.hitstop -= 1;
            return false;
        }
        self.play_tick += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::FixedTime;

    #[test]
    fn whole_tick_tempos() {
        assert_eq!(ticks_per_step(75), Some(12));
        assert_eq!(ticks_per_step(90), Some(10));
        assert_eq!(ticks_per_step(100), Some(9));
        assert_eq!(ticks_per_step(150), Some(6));
        assert_eq!(ticks_per_step(180), Some(5));
        assert_eq!(ticks_per_step(120), None); //* 7.5 ticks
        assert_eq!(Beat::new(100).bpm(), 100);
    }

    #[test]
    fn steps_and_beats_line_up() {
        let mut beat = Beat::new(100); //* 9 ticks per step, 36 per beat
        assert!(beat.on_step() && beat.on_beat());
        for _ in 0..9 {
            beat.advance();
        }
        assert_eq!(beat.step(), 1);
        assert!(beat.on_step() && !beat.on_beat());
        for _ in 0..27 {
            beat.advance();
        }
        assert_eq!(beat.step(), 4);
        assert!(beat.on_beat());
        assert_eq!(beat.ticks_until_step(6), 18);
    }

    #[test]
    fn offset_from_nearest_step_is_signed() {
        let mut beat = Beat::new(100); //* 9 ticks per step
        assert_eq!(beat.offset_from_nearest_step(), 0);
        beat.advance();
        beat.advance();
        assert_eq!(beat.offset_from_nearest_step(), 2); //* 2 ticks late
        for _ in 0..5 {
            beat.advance();
        }
        assert_eq!(beat.offset_from_nearest_step(), -2); //* 2 ticks early for the next
    }

    #[test]
    fn hitstop_holds_gameplay_not_the_beat() {
        let mut clock = GameClock::new(100);
        clock.hitstop(5);
        let ran: Vec<bool> = (0..8).map(|_| clock.tick()).collect();
        assert_eq!(ran, [false, false, false, false, false, true, true, true]);
        assert_eq!(clock.beat.tick(), 8);
        assert_eq!(clock.play_tick(), 3);
    }

    //? The step 1 check: the same play at 60 Hz and 144 Hz gives the same sequence
    //? of ticks, beats and hitstops. Only when each tick happens in wall time differs.
    #[test]
    fn same_ticks_and_beat_at_60_and_144_hz() {
        fn run(display_hz: f32) -> Vec<(u64, u64, bool)> {
            let mut fixed = FixedTime::new(SIM_HZ);
            let mut clock = GameClock::new(100);
            let mut log = Vec::new();
            let dt = 1.0 / display_hz;
            for _ in 0..(display_hz as usize * 3) {
                let steps = fixed.accumulate(dt);
                for _ in 0..steps {
                    //? Scripted hits at fixed ticks, as gameplay would trigger them.
                    if matches!(clock.beat.tick(), 30 | 90 | 92) {
                        clock.hitstop(5);
                    }
                    let ran = clock.tick();
                    log.push((clock.beat.tick(), clock.beat.step(), ran));
                    fixed.advance();
                }
            }
            log
        }
        let at_60 = run(60.0);
        let at_144 = run(144.0);
        let n = at_60.len().min(at_144.len());
        assert!(n >= 175, "only {n} ticks in 3 s");
        assert_eq!(at_60[..n], at_144[..n]);
        //? Both ran about 3 s worth of ticks; at most one tick apart from float rounding.
        assert!(at_60.len().abs_diff(at_144.len()) <= 1);
    }
}
