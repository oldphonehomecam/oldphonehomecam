//! What differs from the background, and what of it moves.

use crate::models::frame::{Frame, H, NB, W};
use crate::models::params::Params;
use crate::services::areas::components;
use crate::services::blocks::{block_stats, differs, local_gain, BlockPair};

/// The background model and per-block state for one camera.
pub struct Detector {
    pub(super) bg: Vec<f32>,
    pub(super) prev: Vec<f32>,
    pub(super) cur: Vec<f32>,
    pub(super) frames: u64,
    pub(super) noise: f32,
    pub(super) still: Vec<u32>,
    pub(super) flicker: Vec<f32>,
    pub(super) activity: Vec<f32>,
    pub(super) auto_mask: Vec<bool>,
    pub(super) owner_mask: Vec<bool>,
    pub(super) s_bg: Vec<BlockPair>,
    pub(super) s_prev: Vec<BlockPair>,
    pub(super) g_bg: Vec<f32>,
    pub(super) g_prev: Vec<f32>,
    pub(super) warmup: u64,
    pub(super) min_blocks: usize,
    pub(super) absorb: u32,
    pub(super) slow_alpha: f32,
}

impl Detector {
    pub fn new(p: &Params) -> Self {
        Self {
            bg: vec![0.0; W * H],
            prev: vec![0.0; W * H],
            cur: vec![0.0; W * H],
            frames: 0,
            noise: 2.0,
            still: vec![0; NB],
            flicker: vec![0.0; NB],
            activity: vec![0.0; NB],
            auto_mask: vec![false; NB],
            owner_mask: p.masked_blocks(),
            s_bg: vec![BlockPair::default(); NB],
            s_prev: vec![BlockPair::default(); NB],
            g_bg: vec![1.0; NB],
            g_prev: vec![1.0; NB],
            warmup: (p.fps * 15.0) as u64,
            min_blocks: p.min_blocks,
            absorb: (p.absorb_secs * p.fps).max(1.0) as u32,
            slow_alpha: (1.0 / (p.fps * 7200.0)) as f32, // ~2 h memory for "always busy" areas
        }
    }

    /// Feed the next frame (`W * H` gray bytes). The first 15 s only teach the background.
    pub fn push(&mut self, gray: &[u8]) -> Frame {
        assert_eq!(gray.len(), W * H, "frames must be {W}x{H} gray");
        for (d, &s) in self.cur.iter_mut().zip(gray) {
            *d = f32::from(s);
        }
        self.frames += 1;
        if self.frames == 1 {
            self.bg.copy_from_slice(&self.cur);
            self.prev.copy_from_slice(&self.cur);
            return Frame::default();
        }
        block_stats(&self.cur, &self.bg, &mut self.s_bg);
        block_stats(&self.cur, &self.prev, &mut self.s_prev);
        local_gain(&self.s_bg, &mut self.g_bg);
        local_gain(&self.s_prev, &mut self.g_prev);

        self.measure_noise();

        let n = self.noise;
        let mov_raw: Vec<bool> = (0..NB).map(|b| differs(&self.s_prev[b], self.g_prev[b], n)).collect();
        let mut chg = vec![false; NB];
        let mut mov = vec![false; NB];
        let mut watched_n = 0;
        for b in 0..NB {
            self.mute(b, &mov_raw);
            let watched = !self.owner_mask[b] && !self.auto_mask[b];
            watched_n += usize::from(watched);
            chg[b] = watched && differs(&self.s_bg[b], self.g_bg[b], n);
            mov[b] = watched && mov_raw[b];
        }

        let comps = components(&chg, self.min_blocks);
        let mut f = Frame::default();
        let mut moving_blocks = 0;
        for c in &comps {
            f.blocks += c.blocks.len();
            moving_blocks += c.blocks.iter().filter(|&&b| mov[b]).count();
            f.boxes.push([c.x0, c.y0, c.x1, c.y1]);
        }
        f.frac = f.blocks as f32 / watched_n.max(1) as f32;
        f.active = !comps.is_empty();
        f.moving = moving_blocks >= self.min_blocks;

        self.learn_background(&chg, &mov);
        std::mem::swap(&mut self.prev, &mut self.cur);
        if self.frames <= self.warmup {
            return Frame::default();
        }
        f
    }
}
