/**--------------------------------------------------------------------------------
 *!  A CPU pixel canvas, seeded noise and colour helpers for art drawn in code.
 *?  Colours are 8-bit sRGB as an artist would pick them, kept as f32 0..255
 *?  while mixing. Every random choice comes from a hash of position and seed,
 *?  so the same level always draws the same way.
 *--------------------------------------------------------------------------------**/
pub type Rgb = [f32; 3];

pub const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    [r as f32, g as f32, b as f32]
}

//? sRGB 0..255 to the renderer's linear colour, for rect and tint colours.
pub fn linear(c: Rgb, alpha: f32) -> [f32; 4] {
    let f = |v: f32| (v / 255.0).powf(2.2);
    [f(c[0]), f(c[1]), f(c[2]), alpha]
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub fn scale(c: Rgb, k: f32) -> Rgb {
    [c[0] * k, c[1] * k, c[2] * k]
}

pub fn add(a: Rgb, b: Rgb) -> Rgb {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

//? Painting a piece at a time. A painter asks `take` before each piece of work (a row, a
//? cell row, one bell) and skips the piece when told no. It is called again and again with
//? the same Steps: each call skips the pieces earlier calls did and stops at the deadline, so
//? every piece is done once and in order, and the picture is the same as painting it at once.
pub struct Steps {
    at: u32,
    done: u32,
    ran: u32,
    out: bool,
    until: Option<instant::Instant>,
}

impl Steps {
    //? No deadline: one call paints it all.
    pub fn all() -> Self {
        Self {
            at: 0,
            done: 0,
            ran: 0,
            out: false,
            until: None,
        }
    }

    //? Before each call: start from the first piece again, and stop at `until`.
    pub fn start(&mut self, until: Option<instant::Instant>) {
        self.at = 0;
        self.ran = 0;
        self.out = false;
        self.until = until;
    }

    //* At least one piece a call, so a piece longer than the time it has still gets done.
    pub fn take(&mut self) -> bool {
        let i = self.at;
        self.at += 1;
        if i < self.done || self.out {
            return false;
        }
        if self.ran > 0 && self.until.is_some_and(|t| instant::Instant::now() >= t) {
            self.out = true;
            return false;
        }
        self.ran += 1;
        self.done = i + 1;
        true
    }

    //? Whether the last call got to the end.
    pub fn finished(&self) -> bool {
        !self.out
    }
}

#[derive(Clone)]
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            w,
            h,
            px: vec![0; (w * h * 4) as usize],
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            None
        } else {
            Some(((y as u32 * self.w + x as u32) * 4) as usize)
        }
    }

    pub fn set(&mut self, x: i32, y: i32, c: Rgb, alpha: f32) {
        if let Some(i) = self.index(x, y) {
            for k in 0..3 {
                self.px[i + k] = c[k].round().clamp(0.0, 255.0) as u8;
            }
            self.px[i + 3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<(Rgb, f32)> {
        self.index(x, y).map(|i| {
            (
                [
                    self.px[i] as f32,
                    self.px[i + 1] as f32,
                    self.px[i + 2] as f32,
                ],
                self.px[i + 3] as f32 / 255.0,
            )
        })
    }

    //? Paint `c` over what is there with opacity `alpha`.
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        let Some((under, under_a)) = self.get(x, y) else {
            return;
        };
        let out_a = alpha + under_a * (1.0 - alpha);
        if out_a <= 0.0 {
            return;
        }
        let mut out = [0.0; 3];
        for k in 0..3 {
            out[k] = (c[k] * alpha + under[k] * under_a * (1.0 - alpha)) / out_a;
        }
        self.set(x, y, out, out_a);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, alpha: f32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, c, alpha);
            }
        }
    }

    //? Cut pixels out (make them transparent).
    //? Left for right.
    pub fn flipped(&self) -> Self {
        let mut out = Self::new(self.w, self.h);
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if let Some((c, a)) = self.get(x, y).filter(|p| p.1 > 0.0) {
                    out.set(self.w as i32 - 1 - x, y, c, a);
                }
            }
        }
        out
    }

    pub fn clear(&mut self, x: i32, y: i32) {
        if let Some(i) = self.index(x, y) {
            self.px[i..i + 4].fill(0);
        }
    }
}

//? Integer hash of a grid position and seed (PCG-style mixing).
pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        .wrapping_add((y as u32).wrapping_mul(0xd816_3841))
        .wrapping_add(seed.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    h
}

//? Uniform 0..1 for a grid position.
pub fn rand01(x: i32, y: i32, seed: u32) -> f32 {
    (hash(x, y, seed) & 0x00ff_ffff) as f32 / 16_777_215.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

//? Smooth value noise, 0..1, one lattice point per unit.
pub fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (tx, ty) = (smooth(x - x0 as f32), smooth(y - y0 as f32));
    let a = rand01(x0, y0, seed);
    let b = rand01(x0 + 1, y0, seed);
    let c = rand01(x0, y0 + 1, seed);
    let d = rand01(x0 + 1, y0 + 1, seed);
    let top = a + (b - a) * tx;
    let bottom = c + (d - c) * tx;
    top + (bottom - top) * ty
}

//? Layered value noise, 0..1.
pub fn fbm(x: f32, y: f32, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut total) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += value_noise(x * freq, y * freq, seed.wrapping_add(o * 101)) * amp;
        total += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_stable_and_spread() {
        assert_eq!(hash(3, 7, 1), hash(3, 7, 1));
        assert_ne!(hash(3, 7, 1), hash(4, 7, 1));
        let mean: f32 = (0..1000).map(|i| rand01(i, 0, 9)).sum::<f32>() / 1000.0;
        assert!((mean - 0.5).abs() < 0.05, "mean {mean}");
    }

    #[test]
    fn blend_over_transparent_takes_the_colour() {
        let mut c = Canvas::new(2, 2);
        c.blend(0, 0, rgb(200, 100, 50), 1.0);
        let (col, a) = c.get(0, 0).unwrap();
        assert_eq!(col, rgb(200, 100, 50));
        assert_eq!(a, 1.0);
        assert!(c.get(5, 5).is_none());
    }
}
