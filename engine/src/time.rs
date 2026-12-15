/**--------------------------------------------------------------------------------
 *!  Fixed-timestep timing system for deterministic game logic.
 *?  Provides a monotonic tick counter and accumulator that drives fixed-rate
 *?  updates independently of the display framerate.
 *--------------------------------------------------------------------------------**/
pub const DEFAULT_FIXED_HZ: u32 = 60;
pub const MAX_STEPS: u32 = 5; //* Cap to prevent spiral of death on very slow frames.

//? Fixed-timestep timing state.
#[derive(Debug, Clone)]
pub struct FixedTime {
    //* Monotonic tick counter
    pub tick: u64,
    pub fixed_dt: f32,
    tick_rate: u32,
    //* Leftover time from the previous frame, carried into the next.
    accumulator: f32,
    //* Freeze counter in fixed ticks. While > 0, no fixed steps run; each tick of
    //* time that passes uses one up, so a freeze lasts the same at any frame rate.
    freeze_ticks: u16,
}

impl FixedTime {
    pub fn new(hz: u32) -> Self {
        Self {
            tick: 0,
            fixed_dt: 1.0 / hz as f32,
            tick_rate: hz,
            accumulator: 0.0,
            freeze_ticks: 0,
        }
    }

    //? Feed wall-clock delta time. Returns the number of fixed steps to run
    //? this frame. A freeze swallows whole fixed steps of time without running
    //? them, so N ticks of freeze last N / tick_rate seconds on any display.
    pub fn accumulate(&mut self, dt: f32) -> u32 {
        self.accumulator += dt;
        while self.freeze_ticks > 0 && self.accumulator >= self.fixed_dt {
            self.accumulator -= self.fixed_dt;
            self.freeze_ticks -= 1;
        }
        if self.freeze_ticks > 0 {
            return 0;
        }
        self.pending_steps().min(MAX_STEPS)
    }

    //? Call this once per fixed_update invocation.
    pub fn advance(&mut self) {
        self.accumulator -= self.fixed_dt;
        self.tick += 1;
    }

    //? Fraction of a fixed step remaining after all whole steps have been consumed.
    //? Useful for render-time interpolation between physics states.
    pub fn interpolation_alpha(&self) -> f32 {
        (self.accumulator / self.fixed_dt).clamp(0.0, 1.0)
    }

    pub fn tick_rate(&self) -> u32 {
        self.tick_rate
    }

    pub fn max_steps(&self) -> u32 {
        MAX_STEPS
    }

    pub fn pending_steps(&self) -> u32 {
        (self.accumulator / self.fixed_dt) as u32
    }

    pub fn accumulator_seconds(&self) -> f32 {
        self.accumulator
    }

    pub fn set_tick_rate(&mut self, hz: u32) {
        self.tick_rate = hz;
        self.fixed_dt = 1.0 / hz as f32;
    }

    //? Pause fixed steps (FSM and physics) for `ticks` fixed ticks of wall time.
    pub fn freeze(&mut self, ticks: u16) {
        self.freeze_ticks = self.freeze_ticks.max(ticks);
    }

    pub fn is_frozen(&self) -> bool {
        self.freeze_ticks > 0
    }

    pub fn freeze_remaining(&self) -> u16 {
        self.freeze_ticks
    }
}

impl Default for FixedTime {
    fn default() -> Self {
        Self::new(DEFAULT_FIXED_HZ)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_step_at_exact_dt() {
        let mut ft = FixedTime::new(60);
        let steps = ft.accumulate(1.0 / 60.0);
        assert_eq!(steps, 1);
        ft.advance();
        assert_eq!(ft.tick, 1);
    }

    #[test]
    fn no_step_below_threshold() {
        let mut ft = FixedTime::new(60);
        let steps = ft.accumulate(0.005); //* ~5ms, less than 16.67ms
        assert_eq!(steps, 0);
        assert_eq!(ft.tick, 0);
    }

    #[test]
    fn multiple_steps_on_slow_frame() {
        let mut ft = FixedTime::new(60);
        let steps = ft.accumulate(1.0 / 30.0); //* 33ms → 2 steps at 60Hz
        assert_eq!(steps, 2);
        ft.advance();
        ft.advance();
        assert_eq!(ft.tick, 2);
    }

    #[test]
    fn accumulator_carries_remainder() {
        let mut ft = FixedTime::new(60);
        let dt = 1.0 / 60.0;
        //* Feed 1.5 fixed steps worth of time
        ft.accumulate(dt * 1.5);
        ft.advance(); //* consume one step
        assert_eq!(ft.tick, 1);
        //* Remaining should be ~0.5 * dt
        let alpha = ft.interpolation_alpha();
        assert!((alpha - 0.5).abs() < 0.01, "alpha was {alpha}");
    }

    #[test]
    fn set_tick_rate_changes_dt() {
        let mut ft = FixedTime::new(60);
        ft.set_tick_rate(30);
        assert_eq!(ft.tick_rate(), 30);
        assert!((ft.fixed_dt - 1.0 / 30.0).abs() < f32::EPSILON);
    }

    #[test]
    fn tick_monotonically_increases() {
        let mut ft = FixedTime::new(60);
        let dt = 1.0 / 60.0;
        for expected in 1..=100u64 {
            ft.accumulate(dt);
            ft.advance();
            assert_eq!(ft.tick, expected);
        }
    }

    #[test]
    fn freeze_blocks_accumulation() {
        let mut ft = FixedTime::new(60);
        ft.freeze(3);
        assert!(ft.is_frozen());
        //? Each accumulate call during freeze returns 0 and decrements counter
        assert_eq!(ft.accumulate(1.0 / 60.0), 0);
        assert_eq!(ft.freeze_remaining(), 2);
        assert_eq!(ft.accumulate(1.0 / 60.0), 0);
        assert_eq!(ft.freeze_remaining(), 1);
        assert_eq!(ft.accumulate(1.0 / 60.0), 0);
        assert_eq!(ft.freeze_remaining(), 0);
        assert!(!ft.is_frozen());
        //? After freeze, normal accumulation resumes
        assert_eq!(ft.accumulate(1.0 / 60.0), 1);
    }

    //? A freeze must last the same wall time whatever the display rate.
    #[test]
    fn freeze_lasts_the_same_at_60_and_144_hz() {
        fn frozen_seconds(display_hz: f32) -> f32 {
            let mut ft = FixedTime::new(60);
            ft.freeze(5);
            let dt = 1.0 / display_hz;
            //? Time until the first fixed step runs again: 5 frozen ticks plus the step itself.
            let mut elapsed = dt;
            while ft.accumulate(dt) == 0 {
                elapsed += dt;
            }
            elapsed
        }
        let at_60 = frozen_seconds(60.0);
        let at_144 = frozen_seconds(144.0);
        //? 6 ticks at 60 Hz is 100 ms; each display lands within one of its own frames of that.
        assert!(
            (at_60 - 6.0 / 60.0).abs() <= 1.0 / 60.0 + 1e-4,
            "60 Hz took {at_60}"
        );
        assert!(
            (at_144 - 6.0 / 60.0).abs() <= 1.0 / 144.0 + 1e-4,
            "144 Hz took {at_144}"
        );
    }

    #[test]
    fn freeze_stacks_by_max() {
        let mut ft = FixedTime::new(60);
        ft.freeze(3);
        ft.freeze(5);
        assert_eq!(ft.freeze_remaining(), 5);
        ft.freeze(2); //* smaller, ignored
        assert_eq!(ft.freeze_remaining(), 5);
    }
}
