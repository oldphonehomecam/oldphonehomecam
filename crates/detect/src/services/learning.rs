//! What the detector learns from each frame: the noise, the blocks to leave out, the background.

use crate::models::frame::{B, GH, GW, NB, W};
use crate::services::detector::Detector;

impl Detector {
    /// Sensor noise: median frame-to-frame residual (most blocks are still).
    pub(super) fn measure_noise(&mut self) {
        let mut d: Vec<f32> = self.s_prev.iter().map(|s| s.dsd / std::f32::consts::SQRT_2).collect();
        d.sort_by(f32::total_cmp);
        self.noise = 0.9 * self.noise + 0.1 * d[NB / 2];
    }

    /// Mute blocks that keep changing alone (burned-in clocks, LEDs) or all day (screens, trees).
    pub(super) fn mute(&mut self, b: usize, mov_raw: &[bool]) {
        let (x, y) = (b % GW, b / GW);
        let mut neigh = 0;
        for ny in y.saturating_sub(1)..(y + 2).min(GH) {
            for nx in x.saturating_sub(1)..(x + 2).min(GW) {
                neigh += u32::from(ny * GW + nx != b && mov_raw[ny * GW + nx]);
            }
        }
        let lone = u32::from(mov_raw[b] && neigh <= 1) as f32;
        self.flicker[b] += (lone - self.flicker[b]) / 60.0;
        self.activity[b] += (u32::from(mov_raw[b]) as f32 - self.activity[b]) * self.slow_alpha;
        let m = &mut self.auto_mask[b];
        if !*m && (self.flicker[b] > 0.35 || self.activity[b] > 0.5) {
            *m = true;
        } else if *m && self.flicker[b] < 0.1 && self.activity[b] < 0.3 {
            *m = false;
        }
    }

    /// Background: follow unchanged blocks; absorb differences that stopped moving.
    pub(super) fn learn_background(&mut self, chg: &[bool], mov: &[bool]) {
        for b in 0..NB {
            let (bx, by) = (b % GW, b / GW);
            let absorb = if chg[b] && !mov[b] {
                self.still[b] += 1;
                self.still[b] >= self.absorb
            } else {
                self.still[b] = 0;
                false
            };
            let alpha = if absorb {
                1.0
            } else if chg[b] {
                0.0
            } else {
                0.05
            };
            if absorb {
                self.still[b] = 0;
            }
            if alpha > 0.0 {
                for y in by * B..(by + 1) * B {
                    let r = y * W + bx * B;
                    for (g, &c) in self.bg[r..r + B].iter_mut().zip(&self.cur[r..r + B]) {
                        *g += alpha * (c - *g);
                    }
                }
            }
        }
    }
}
