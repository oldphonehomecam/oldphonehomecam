//! The room, what can be in it, and how a frame of it looks.

use detect::{H, W};

/// xorshift: deterministic noise without dependencies.
pub(crate) struct Rng(pub(crate) u64);
impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// A room: textured wall on the left, a flat white cabinet top right, a dark floor with light tiles.
pub(crate) fn room() -> Vec<f32> {
    let mut rng = Rng(42);
    let mut img = vec![0f32; W * H];
    for y in 0..H {
        for x in 0..W {
            let v = if y >= 120 {
                if (x % 40) < 10 && (y % 30) < 8 {
                    210.0
                } else {
                    28.0
                } // floor + tiles
            } else if x >= 190 && (15..95).contains(&y) {
                200.0 // cabinet
            } else {
                95.0 + 55.0 * ((x as f32 * 0.7).sin() * (y as f32 * 0.45).cos()) + 25.0 * rng.unit()
                // texture
            };
            img[y * W + x] = v;
        }
    }
    img
}

/// Something that can be in the scene for some frames.
pub(crate) struct Thing {
    /// position at frame i (top-left), or None when absent
    pub(crate) at: Box<dyn Fn(usize) -> Option<(usize, usize)>>,
    pub(crate) w: usize,
    pub(crate) h: usize,
}

/// A cat-like patch: light fur with dark spots.
const fn fur(x: usize, y: usize) -> f32 {
    if ((x / 4) + (y / 3)).is_multiple_of(3) {
        60.0
    } else {
        225.0
    }
}

/// Render frame i: room under `light(i, x, y)` gain, things on top, sensor noise.
pub(crate) fn render(
    bg: &[f32],
    i: usize,
    light: &dyn Fn(usize, usize, usize) -> f32,
    things: &[Thing],
    rng: &mut Rng,
    noise: f32,
) -> Vec<u8> {
    let mut f: Vec<f32> = bg.to_vec();
    for t in things {
        if let Some((tx, ty)) = (t.at)(i) {
            for y in ty..(ty + t.h).min(H) {
                for x in tx..(tx + t.w).min(W) {
                    f[y * W + x] = fur(x - tx, y - ty);
                }
            }
        }
    }
    (0..W * H)
        .map(|p| {
            let (x, y) = (p % W, p / W);
            let n = (rng.unit() + rng.unit() - 1.0) * noise;
            (f[p] * light(i, x, y) + n).round().clamp(0.0, 255.0) as u8
        })
        .collect()
}
