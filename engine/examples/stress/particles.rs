/**--------------------------------------------------------------------------------
 *!  The particles: up to 65,536 squares, a spatial grid, and two kinds of physics.
 *--------------------------------------------------------------------------------**/
use crate::Action;
use engine::{AABB, Context, FixedTime, Vec2};

pub(crate) const SPRITE_LIMIT: usize = 65_536;
pub(crate) const MAX_PARTICLES: usize = SPRITE_LIMIT;
pub(crate) const SPAWN_BATCH: usize = 128;
pub(crate) const LARGE_SPAWN_BATCH: usize = 2048;
pub(crate) const MAX_SPAWN_PER_FIXED_STEP: usize = 300;
pub(crate) const PARTICLE_SIZE: f32 = 4.0;
pub(crate) const GRID_CELL_SIZE: f32 = PARTICLE_SIZE;
pub(crate) const BURST_MIN_RADIUS: f32 = 12.0;
pub(crate) const BURST_MAX_RADIUS: f32 = 92.0;
pub(crate) const STABLE_FPS_INTERVAL: f32 = 0.35;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Particle {
    pub(crate) position: Vec2,
    pub(crate) velocity: Vec2,
    pub(crate) color: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PhysicsMode {
    Aabb,
    Fast,
}

pub struct Stress {
    pub(crate) particles: Vec<Particle>,
    pub(crate) grid_heads: Vec<Option<usize>>,
    pub(crate) grid_next: Vec<Option<usize>>,
    pub(crate) physics_enabled: bool,
    pub(crate) physics_mode: PhysicsMode,
    pub(crate) rng: u32,
    pub(crate) physics_checks: u32,
    pub(crate) physics_hits: u32,
    pub(crate) wall_hits: u32,
    pub(crate) pending_spawn: usize,
    pub(crate) total_spawned: usize,
    pub(crate) stable_fps: f32,
    pub(crate) stable_fps_timer: f32,
}

impl Stress {
    pub fn new() -> Self {
        Self {
            particles: Vec::with_capacity(4_096),
            grid_heads: Vec::new(),
            grid_next: Vec::new(),
            physics_enabled: false,
            physics_mode: PhysicsMode::Aabb,
            rng: 0x7a5f_123d,
            physics_checks: 0,
            physics_hits: 0,
            wall_hits: 0,
            pending_spawn: 0,
            total_spawned: 0,
            stable_fps: 0.0,
            stable_fps_timer: 0.0,
        }
    }

    pub fn fixed_update(&mut self, ctx: &mut Context<Action>, fixed_time: &FixedTime) {
        self.drain_spawn_queue(ctx.screen_center());
        self.step_particles(fixed_time.fixed_dt, ctx.screen_width, ctx.screen_height);
    }

    pub fn render(&self, ctx: &mut Context<Action>) {
        ctx.camera_offset_x = 0.0;
        ctx.camera_offset_y = 0.0;

        let half = Vec2::splat(PARTICLE_SIZE * 0.5);
        let size = Vec2::splat(PARTICLE_SIZE);
        for particle in &self.particles {
            ctx.draw_rect(particle.position - half, size, particle.color);
        }
    }

    pub(crate) fn queue_spawn(&mut self, count: usize) {
        let available = MAX_PARTICLES
            .saturating_sub(self.particles.len())
            .saturating_sub(self.pending_spawn);
        self.pending_spawn += count.min(available);
    }

    pub(crate) fn remove_particles(&mut self, count: usize) {
        let from_queue = count.min(self.pending_spawn);
        self.pending_spawn -= from_queue;

        let remaining = count - from_queue;
        if remaining == 0 {
            return;
        }

        let new_len = self.particles.len().saturating_sub(remaining);
        self.particles.truncate(new_len);
        self.grid_heads.clear();
        self.grid_next.clear();
    }

    pub(crate) fn drain_spawn_queue(&mut self, center: Vec2) {
        let count = self.pending_spawn.min(MAX_SPAWN_PER_FIXED_STEP);
        if count == 0 {
            return;
        }

        let spawned = self.spawn_burst(center, count);
        self.pending_spawn = self.pending_spawn.saturating_sub(spawned);
    }

    pub(crate) fn spawn_burst(&mut self, center: Vec2, count: usize) -> usize {
        let available = MAX_PARTICLES.saturating_sub(self.particles.len());
        let count = count.min(available);
        if count == 0 {
            return 0;
        }

        for i in 0..count {
            let angle = self.rand_unit() * std::f32::consts::TAU;
            let speed = 45.0 + self.rand_unit() * 180.0;
            let radius =
                BURST_MIN_RADIUS + self.rand_unit().sqrt() * (BURST_MAX_RADIUS - BURST_MIN_RADIUS);
            let jitter = Vec2::new(angle.cos(), angle.sin()) * radius;
            let color = self.particle_color(self.total_spawned + i);

            self.particles.push(Particle {
                position: center + jitter,
                velocity: Vec2::new(angle.cos(), angle.sin()) * speed,
                color,
            });
        }

        self.total_spawned += count;
        count
    }

    pub(crate) fn clear(&mut self) {
        self.particles.clear();
        self.grid_heads.clear();
        self.grid_next.clear();
        self.physics_checks = 0;
        self.physics_hits = 0;
        self.wall_hits = 0;
        self.pending_spawn = 0;
        self.total_spawned = 0;
    }

    pub(crate) fn step_particles(&mut self, dt: f32, width: f32, height: f32) {
        self.wall_hits = 0;
        self.physics_checks = 0;
        self.physics_hits = 0;

        let half = PARTICLE_SIZE * 0.5;
        for particle in &mut self.particles {
            particle.position += particle.velocity * dt;
            self.wall_hits += Self::bounce_walls(particle, width, height, half);
        }

        if self.physics_enabled {
            self.rebuild_grid(width, height);
            self.resolve_particle_physics(width, height);
        }

        for particle in &mut self.particles {
            self.wall_hits += Self::bounce_walls(particle, width, height, half);
        }
    }

    pub(crate) fn bounce_walls(particle: &mut Particle, width: f32, height: f32, half: f32) -> u32 {
        let mut hits = 0;
        if particle.position.x < half {
            particle.position.x = half;
            particle.velocity.x = particle.velocity.x.abs();
            hits += 1;
        } else if particle.position.x > width - half {
            particle.position.x = width - half;
            particle.velocity.x = -particle.velocity.x.abs();
            hits += 1;
        }

        if particle.position.y < half {
            particle.position.y = half;
            particle.velocity.y = particle.velocity.y.abs();
            hits += 1;
        } else if particle.position.y > height - half {
            particle.position.y = height - half;
            particle.velocity.y = -particle.velocity.y.abs();
            hits += 1;
        }
        hits
    }

    pub(crate) fn rebuild_grid(&mut self, width: f32, height: f32) {
        let (cols, rows) = self.grid_dims(width, height);
        let cell_count = cols * rows;
        self.grid_heads.clear();
        self.grid_heads.resize(cell_count, None);
        self.grid_next.clear();
        self.grid_next.resize(self.particles.len(), None);

        for (index, particle) in self.particles.iter().enumerate() {
            let cell = self.cell_index(particle.position, cols, rows);
            self.grid_next[index] = self.grid_heads[cell];
            self.grid_heads[cell] = Some(index);
        }
    }

    pub(crate) fn resolve_particle_physics(&mut self, width: f32, height: f32) {
        let (cols, rows) = self.grid_dims(width, height);
        let grid_heads = &self.grid_heads;
        let grid_next = &self.grid_next;
        let particles = &mut self.particles;
        let mut checks = 0u32;
        let mut hits = 0u32;

        for i in 0..particles.len() {
            let (cx, cy) = Self::cell_coords(particles[i].position, cols, rows);
            let min_x = cx.saturating_sub(1);
            let max_x = (cx + 1).min(cols - 1);
            let min_y = cy.saturating_sub(1);
            let max_y = (cy + 1).min(rows - 1);

            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let mut cursor = grid_heads[y * cols + x];
                    while let Some(j) = cursor {
                        cursor = grid_next[j];
                        if j <= i {
                            continue;
                        }

                        checks = checks.wrapping_add(1);
                        if Self::resolve_pair(particles, i, j, self.physics_mode) {
                            hits = hits.wrapping_add(1);
                        }
                    }
                }
            }
        }

        self.physics_checks = checks;
        self.physics_hits = hits;
    }

    pub(crate) fn resolve_pair(
        particles: &mut [Particle],
        i: usize,
        j: usize,
        physics_mode: PhysicsMode,
    ) -> bool {
        let (left, right) = particles.split_at_mut(j);
        let a = &mut left[i];
        let b = &mut right[0];

        let mtv = match physics_mode {
            PhysicsMode::Aabb => {
                let size = Vec2::splat(PARTICLE_SIZE);
                let aabb_a = AABB::new(a.position, size);
                let aabb_b = AABB::new(b.position, size);
                let Some(mtv) = AABB::resolve_collision(&aabb_a, &aabb_b) else {
                    return false;
                };
                mtv
            }
            PhysicsMode::Fast => {
                let delta = a.position - b.position;
                let overlap_x = PARTICLE_SIZE - delta.x.abs();
                let overlap_y = PARTICLE_SIZE - delta.y.abs();
                if overlap_x <= 0.0 || overlap_y <= 0.0 {
                    return false;
                }

                if overlap_x < overlap_y {
                    let sign = if delta.x >= 0.0 { 1.0 } else { -1.0 };
                    Vec2::new(overlap_x * sign, 0.0)
                } else {
                    let sign = if delta.y >= 0.0 { 1.0 } else { -1.0 };
                    Vec2::new(0.0, overlap_y * sign)
                }
            }
        };

        a.position += mtv * 0.5;
        b.position -= mtv * 0.5;

        if mtv.x.abs() > 0.0 {
            std::mem::swap(&mut a.velocity.x, &mut b.velocity.x);
        }
        if mtv.y.abs() > 0.0 {
            std::mem::swap(&mut a.velocity.y, &mut b.velocity.y);
        }

        true
    }

    pub(crate) fn grid_dims(&self, width: f32, height: f32) -> (usize, usize) {
        let cols = (width / GRID_CELL_SIZE).ceil().max(1.0) as usize;
        let rows = (height / GRID_CELL_SIZE).ceil().max(1.0) as usize;
        (cols, rows)
    }

    pub(crate) fn cell_index(&self, position: Vec2, cols: usize, rows: usize) -> usize {
        let (x, y) = Self::cell_coords(position, cols, rows);
        y * cols + x
    }

    pub(crate) fn cell_coords(position: Vec2, cols: usize, rows: usize) -> (usize, usize) {
        let x = (position.x / GRID_CELL_SIZE).floor() as isize;
        let y = (position.y / GRID_CELL_SIZE).floor() as isize;
        (
            x.clamp(0, cols as isize - 1) as usize,
            y.clamp(0, rows as isize - 1) as usize,
        )
    }

    pub(crate) fn is_full(&self) -> bool {
        self.particles.len() + self.pending_spawn >= MAX_PARTICLES
    }

    pub(crate) fn physics_mode_label(&self) -> &'static str {
        match self.physics_mode {
            PhysicsMode::Aabb => "AABB",
            PhysicsMode::Fast => "Fast",
        }
    }

    pub(crate) fn update_stable_fps(&mut self, ctx: &Context<Action>) {
        self.stable_fps_timer += ctx.delta_time;
        if self.stable_fps == 0.0 || self.stable_fps_timer >= STABLE_FPS_INTERVAL {
            self.stable_fps = ctx.average_fps();
            self.stable_fps_timer = 0.0;
        }
    }

    pub(crate) fn rand_unit(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }

    pub(crate) fn particle_color(&self, index: usize) -> [f32; 4] {
        match index % 6 {
            0 => [0.37, 0.95, 1.0, 0.92],
            1 => [1.0, 0.96, 0.42, 0.9],
            2 => [1.0, 0.42, 0.58, 0.9],
            3 => [0.55, 0.48, 1.0, 0.9],
            4 => [0.48, 1.0, 0.58, 0.88],
            _ => [1.0, 1.0, 1.0, 0.8],
        }
    }
}

impl Default for Stress {
    fn default() -> Self {
        Self::new()
    }
}
