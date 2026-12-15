/**--------------------------------------------------------------------------------
 *!  Chains and ropes: a line of points joined by fixed-length links (Verlet).
 *?  The top is pinned (a bolt in the vault, or a moving yoke); the far end can
 *?  be pinned too, or carry a weight that makes the links above it hang straighter.
 *?  Wind and a push from the player are just forces on the points.
 *--------------------------------------------------------------------------------**/
use engine::Vec2;

#[derive(Debug, Clone)]
pub struct Rope {
    pub points: Vec<Vec2>,
    prev: Vec<Vec2>,
    link: f32,
    //? How much heavier the end is than a link (a bell, a hook, a counterweight).
    end_weight: f32,
}

impl Rope {
    //? A rope hanging straight down from `top`, `length` long, in links of about `link`.
    pub fn hanging(top: Vec2, length: f32, link: f32, end_weight: f32) -> Self {
        let n = (length / link).round().max(1.0) as usize;
        let link = length / n as f32;
        let points: Vec<Vec2> = (0..=n)
            .map(|i| top + Vec2::new(0.0, i as f32 * link))
            .collect();
        Self {
            prev: points.clone(),
            points,
            link,
            end_weight,
        }
    }

    //? A rope between two points, its links just long enough to reach.
    pub fn between(a: Vec2, b: Vec2, link: f32, end_weight: f32) -> Self {
        let len = (b - a).length().max(link);
        let n = (len / link).round().max(1.0) as usize;
        let points: Vec<Vec2> = (0..=n)
            .map(|i| a + (b - a) * (i as f32 / n as f32))
            .collect();
        Self {
            prev: points.clone(),
            points,
            link: len / n as f32,
            end_weight,
        }
    }

    pub fn end(&self) -> Vec2 {
        *self.points.last().unwrap_or(&Vec2::ZERO)
    }

    //? Push every free point by `velocity` (pixels per second), e.g. when something hits it.
    pub fn push(&mut self, velocity: Vec2, dt: f32) {
        for q in self.prev.iter_mut().skip(1) {
            *q -= velocity * dt;
        }
    }

    //? Push only the points within `radius` of `at`, falling off with distance.
    pub fn push_near(&mut self, at: Vec2, radius: f32, velocity: Vec2, dt: f32) {
        for (p, q) in self.points.iter().zip(self.prev.iter_mut()).skip(1) {
            let d = (*p - at).length();
            if d < radius {
                *q -= velocity * dt * (1.0 - d / radius);
            }
        }
    }

    //? One step: gravity and `force` on every free point, `top` pinned, and the far end
    //? pinned to `end` if given.
    pub fn step(&mut self, dt: f32, gravity: f32, force: Vec2, top: Vec2, end: Option<Vec2>) {
        let n = self.points.len();
        let accel = Vec2::new(0.0, gravity) + force;
        for i in 1..n {
            let p = self.points[i];
            let v = (p - self.prev[i]) * 0.985;
            self.prev[i] = p;
            self.points[i] = p + v + accel * dt * dt;
        }
        self.points[0] = top;
        self.prev[0] = top;
        if let Some(e) = end {
            self.points[n - 1] = e;
        }
        //? Links keep their length; the heavy end moves less than the links above it.
        for _ in 0..12 {
            for i in 0..n - 1 {
                let (a, b) = (self.points[i], self.points[i + 1]);
                let d = b - a;
                let len = d.length().max(1e-4);
                let diff = (len - self.link) / len;
                let wa = if i == 0 { 0.0 } else { 1.0 };
                let mut wb = if i + 1 == n - 1 {
                    if end.is_some() {
                        0.0
                    } else {
                        1.0 / self.end_weight.max(1.0)
                    }
                } else {
                    1.0
                };
                if wa + wb == 0.0 {
                    wb = 0.0;
                }
                let total = wa + wb;
                if total == 0.0 {
                    continue;
                }
                self.points[i] += d * diff * (wa / total);
                self.points[i + 1] -= d * diff * (wb / total);
            }
            self.points[0] = top;
            if let Some(e) = end {
                self.points[n - 1] = e;
            }
        }
        //? A free chain never stretches: walk down from the bolt, setting each link's length.
        if end.is_none() {
            for i in 1..n {
                let d = self.points[i] - self.points[i - 1];
                let len = d.length();
                if len > self.link {
                    //? Move the point and its previous position together, so the fix
                    //? adds no speed of its own.
                    let fixed = self.points[i - 1] + d / len * self.link;
                    self.prev[i] += fixed - self.points[i];
                    self.points[i] = fixed;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pushed_chain_swings_back_under_its_bolt() {
        let top = Vec2::new(0.0, 0.0);
        let mut r = Rope::hanging(top, 60.0, 4.0, 6.0);
        r.push(Vec2::new(300.0, 0.0), 1.0 / 60.0);
        let mut max_x = 0.0f32;
        for _ in 0..30 {
            r.step(1.0 / 60.0, 1760.0, Vec2::ZERO, top, None);
            max_x = max_x.max(r.end().x);
        }
        assert!(max_x > 3.0, "it swung out: {max_x}");
        for _ in 0..1200 {
            r.step(1.0 / 60.0, 1760.0, Vec2::ZERO, top, None);
        }
        assert!(
            r.end().x.abs() < 1.0,
            "settled under the bolt: {:?}",
            r.end()
        );
        assert!(
            (r.end().y - 60.0).abs() < 2.0,
            "links kept their length: {:?}",
            r.end()
        );
    }
}
