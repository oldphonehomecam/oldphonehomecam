//! Light-invariant change detection for fixed cameras, and grouping into recordings.
//!
//! Input: gray frames of [`W`] x [`H`] pixels at a steady rate (2 fps by default). No I/O here.
//!
//! The frame is cut into 8x8 blocks. Each block is compared with a background model by
//! *structure* rather than brightness:
//!   - textured blocks: zero-mean normalized correlation, which ignores gain and offset, so
//!     lamps, sun, clouds and auto-exposure do not count as change;
//!   - flat blocks: mean difference after a *local* gain (median brightness ratio of the
//!     5x5 neighbourhood), so uneven light (a lamp in one corner) does not count either.
//!
//! A block "changed" differs from the background; it "moves" if it also differs from the
//! previous frame. A recording needs some frames with movement, so a light switching on (one
//! frame of movement, then a static difference) is reported as [`Closed::Light`], not as
//! motion. Static differences are absorbed into the background after `absorb_secs`. Blocks
//! that flicker on their own (clocks burned into the picture, LEDs) or stay busy for hours
//! (screens, trees) are muted.

/// Analysis frame width.
pub const W: usize = 320;
/// Analysis frame height.
pub const H: usize = 184;
/// Block size in pixels.
pub const B: usize = 8;
/// Blocks per row.
pub const GW: usize = W / B;
/// Blocks per column.
pub const GH: usize = H / B;
/// Blocks per frame.
pub const NB: usize = GW * GH;

/// Settings for [`Detector`] and [`Grouper`].
#[derive(Clone, Debug)]
pub struct Params {
    /// Frames per second the frames arrive at.
    pub fps: f64,
    /// Smallest changed area, in connected blocks.
    pub min_blocks: usize,
    /// A difference that stops moving joins the background after this many seconds.
    pub absorb_secs: f64,
    /// Areas never looked at: x, y, w, h as fractions of the frame.
    pub masks: Vec<[f32; 4]>,
    /// Quiet seconds that end a recording.
    pub gap_secs: f64,
    /// Frames with movement a recording needs to count as motion, each within `burst_secs` of the
    /// previous one: real movement comes in bursts, flicker in scattered frames.
    pub min_moving: u32,
    /// Largest pause between moving frames of the same burst.
    pub burst_secs: f64,
    /// Longest recording: one that runs longer (a TV, a fan, trees) is closed and a new one starts,
    /// so footage keeps flowing out and no file grows without end.
    pub max_secs: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self { fps: 2.0, min_blocks: 2, absorb_secs: 10.0, masks: vec![], gap_secs: 15.0, min_moving: 3, burst_secs: 3.0, max_secs: 600.0 }
    }
}

/// What one frame showed.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Something differs from the background.
    pub active: bool,
    /// ...and it is moving right now.
    pub moving: bool,
    /// Blocks in the changed areas.
    pub blocks: usize,
    /// Share of the watched frame that changed.
    pub frac: f32,
    /// Changed areas, in block coordinates: x0, y0, x1, y1 (inclusive).
    pub boxes: Vec<[usize; 4]>,
}

/// A box in block coordinates as fractions of the frame: x, y, w, h.
pub fn box_fraction(b: &[usize; 4]) -> [f64; 4] {
    [(b[0] * B) as f64 / W as f64, (b[1] * B) as f64 / H as f64, ((b[2] - b[0] + 1) * B) as f64 / W as f64, ((b[3] - b[1] + 1) * B) as f64 / H as f64]
}

#[derive(Clone, Copy, Default)]
struct BlockPair {
    ma: f32,
    sa: f32,
    mb: f32,
    sb: f32,
    corr: f32,
    dsd: f32, // std of (a - b) with the mean removed
}

fn block_stats(a: &[f32], b: &[f32], out: &mut [BlockPair]) {
    let n = (B * B) as f64;
    for by in 0..GH {
        for bx in 0..GW {
            let (mut sa, mut sb, mut saa, mut sbb, mut sab) = (0f64, 0f64, 0f64, 0f64, 0f64);
            for y in by * B..(by + 1) * B {
                let r = y * W + bx * B;
                for (&p, &q) in a[r..r + B].iter().zip(&b[r..r + B]) {
                    let (p, q) = (f64::from(p), f64::from(q));
                    sa += p;
                    sb += q;
                    saa += p * p;
                    sbb += q * q;
                    sab += p * q;
                }
            }
            let (ma, mb) = (sa / n, sb / n);
            let (va, vb, cov) = ((saa / n - ma * ma).max(0.0), (sbb / n - mb * mb).max(0.0), sab / n - ma * mb);
            let corr = if va > 0.0 && vb > 0.0 { cov / (va * vb).sqrt() } else { 0.0 };
            out[by * GW + bx] = BlockPair { ma: ma as f32, sa: va.sqrt() as f32, mb: mb as f32, sb: vb.sqrt() as f32, corr: corr as f32, dsd: (va + vb - 2.0 * cov).max(0.0).sqrt() as f32 };
        }
    }
}

/// Per block, the median brightness ratio a/b over its 5x5 neighbourhood: the local light change.
fn local_gain(s: &[BlockPair], out: &mut [f32]) {
    let ratio: Vec<f32> = s.iter().map(|b| (b.ma + 4.0) / (b.mb + 4.0)).collect();
    let mut win = Vec::with_capacity(25);
    for by in 0..GH {
        for bx in 0..GW {
            win.clear();
            for y in by.saturating_sub(2)..(by + 3).min(GH) {
                for x in bx.saturating_sub(2)..(bx + 3).min(GW) {
                    win.push(ratio[y * GW + x]);
                }
            }
            win.sort_by(f32::total_cmp);
            out[by * GW + bx] = win[win.len() / 2].clamp(0.1, 10.0);
        }
    }
}

/// Is block a different from block b, allowing for light change g and noise n?
fn differs(s: &BlockPair, g: f32, n: f32) -> bool {
    let tex = (3.0 * n).max(4.0); // below this std a block has no usable structure
    let expect = g * s.sb; // b's contrast under a's light
    match (s.sa >= tex, expect >= tex) {
        (true, true) => s.corr < 0.5,                                                                   // same texture?
        (false, false) => (s.ma - g * s.mb).abs() > (4.0 * n).max(12.0).max(0.25 * s.ma.max(g * s.mb)), // same tone?
        _ => s.sa > 2.5 * expect.max(tex) || expect > 2.5 * s.sa.max(tex),                              // texture appeared or vanished
    }
}

struct Comp {
    blocks: Vec<usize>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

/// 8-connected groups of set blocks with at least `min` blocks.
fn components(mask: &[bool], min: usize) -> Vec<Comp> {
    let mut seen = vec![false; NB];
    let mut res = vec![];
    for start in 0..NB {
        if !mask[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let mut c = Comp { blocks: vec![], x0: GW, y0: GH, x1: 0, y1: 0 };
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let (x, y) = (i % GW, i / GW);
            c.blocks.push(i);
            (c.x0, c.y0, c.x1, c.y1) = (c.x0.min(x), c.y0.min(y), c.x1.max(x), c.y1.max(y));
            for ny in y.saturating_sub(1)..(y + 2).min(GH) {
                for nx in x.saturating_sub(1)..(x + 2).min(GW) {
                    let j = ny * GW + nx;
                    if mask[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        if c.blocks.len() >= min {
            res.push(c);
        }
    }
    res
}

/// The background model and per-block state for one camera.
pub struct Detector {
    bg: Vec<f32>,
    prev: Vec<f32>,
    cur: Vec<f32>,
    frames: u64,
    noise: f32,
    still: Vec<u32>,
    flicker: Vec<f32>,
    activity: Vec<f32>,
    auto_mask: Vec<bool>,
    owner_mask: Vec<bool>,
    s_bg: Vec<BlockPair>,
    s_prev: Vec<BlockPair>,
    g_bg: Vec<f32>,
    g_prev: Vec<f32>,
    warmup: u64,
    min_blocks: usize,
    absorb: u32,
    slow_alpha: f32,
}

impl Detector {
    pub fn new(p: &Params) -> Self {
        let mut owner_mask = vec![false; NB];
        for m in &p.masks {
            let (x0, y0) = ((m[0] * GW as f32) as usize, (m[1] * GH as f32) as usize);
            let (x1, y1) = ((((m[0] + m[2]) * GW as f32).ceil() as usize).min(GW), (((m[1] + m[3]) * GH as f32).ceil() as usize).min(GH));
            for y in y0..y1 {
                for x in x0..x1 {
                    owner_mask[y * GW + x] = true;
                }
            }
        }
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
            owner_mask,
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

        // sensor noise: median frame-to-frame residual (most blocks are still)
        let mut d: Vec<f32> = self.s_prev.iter().map(|s| s.dsd / std::f32::consts::SQRT_2).collect();
        d.sort_by(f32::total_cmp);
        self.noise = 0.9 * self.noise + 0.1 * d[NB / 2];

        let n = self.noise;
        let mov_raw: Vec<bool> = (0..NB).map(|b| differs(&self.s_prev[b], self.g_prev[b], n)).collect();
        let mut chg = vec![false; NB];
        let mut mov = vec![false; NB];
        let mut watched_n = 0;
        for b in 0..NB {
            // mute blocks that keep changing alone (burned-in clocks, LEDs) or all day (screens, trees)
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

        // background: follow unchanged blocks; absorb differences that stopped moving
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
        std::mem::swap(&mut self.prev, &mut self.cur);
        if self.frames <= self.warmup {
            return Frame::default();
        }
        f
    }
}

/// The frame with the most moving area in a recording, and where it came from (`at`).
#[derive(Clone, Debug)]
pub struct Peak<S> {
    pub blocks: usize,
    pub frac: f32,
    pub boxes: Vec<[usize; 4]>,
    pub at: S,
}

/// A run of change: `start` and `end` are in whatever time unit the caller pushes (seconds).
#[derive(Clone, Debug)]
pub struct Recording<S> {
    pub start: f64,
    pub end: f64,
    /// Frames with movement.
    pub moving: u32,
    /// Longest run of moving frames, each within `burst_secs` of the previous one.
    pub burst: u32,
    run: u32,
    last_moving: f64,
    /// Largest share of the frame that changed.
    pub max_frac: f32,
    pub peak: Option<Peak<S>>,
}

impl<S> Recording<S> {
    /// `large` when more than 35% of the frame changed at the peak (usually someone close), else `motion`.
    pub fn kind(&self) -> &'static str {
        match &self.peak {
            Some(p) if p.frac > 0.35 => "large",
            _ => "motion",
        }
    }
}

/// How a recording ended.
#[derive(Clone, Debug)]
pub enum Closed<S> {
    /// Something moved: worth a picture.
    Motion(Recording<S>),
    /// A big change that never moved (a light switched on): worth a log line, no picture.
    Light(Recording<S>),
}

/// Groups detector frames into recordings. `S` identifies a frame for the caller (file, offset...).
pub struct Grouper<S> {
    gap: f64,
    min_moving: u32,
    burst_secs: f64,
    max_secs: f64,
    open: Option<Recording<S>>,
}

impl<S> Grouper<S> {
    pub const fn new(p: &Params) -> Self {
        Self { gap: p.gap_secs, min_moving: p.min_moving, burst_secs: p.burst_secs, max_secs: p.max_secs, open: None }
    }

    /// Add the frame seen at time `t`; `at` is only called when the frame becomes the peak.
    /// A recording that reached `max_secs` is returned closed, and this frame may already open the
    /// next one: callers see a close and `is_open()` in the same call.
    pub fn push(&mut self, t: f64, f: Frame, at: impl FnOnce() -> S) -> Option<Closed<S>> {
        if self.open.as_ref().is_some_and(|p| t - p.start >= self.max_secs) {
            let closed = self.flush();
            let _ = self.push(t, f, at);
            return closed;
        }
        if f.active {
            let p = self.open.get_or_insert(Recording { start: t, end: t, moving: 0, burst: 0, run: 0, last_moving: f64::MIN, max_frac: 0.0, peak: None });
            p.end = t;
            p.max_frac = p.max_frac.max(f.frac);
            if f.moving {
                p.moving += 1;
                p.run = if t - p.last_moving <= self.burst_secs { p.run + 1 } else { 1 };
                p.burst = p.burst.max(p.run);
                p.last_moving = t;
                if p.peak.as_ref().is_none_or(|k| f.blocks > k.blocks) {
                    p.peak = Some(Peak { blocks: f.blocks, frac: f.frac, boxes: f.boxes, at: at() });
                }
            }
            None
        } else if self.open.as_ref().is_some_and(|p| t - p.end > self.gap) {
            self.flush()
        } else {
            None
        }
    }

    /// Close the open recording now (end of input, or a gap in the recording).
    pub fn flush(&mut self) -> Option<Closed<S>> {
        let p = self.open.take()?;
        if p.burst >= self.min_moving && p.peak.is_some() {
            Some(Closed::Motion(p))
        } else if p.max_frac > 0.3 {
            Some(Closed::Light(p))
        } else {
            None
        }
    }

    pub const fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

#[cfg(test)]
mod max_tests {
    use super::*;

    #[test]
    fn long_recordings_are_split() {
        let mut g = Grouper::new(&Params { max_secs: 60.0, ..Params::default() });
        let moving = || Frame { active: true, moving: true, blocks: 5, frac: 0.1, ..Frame::default() };
        let mut closed = 0;
        for i in 0..300 {
            if let Some(Closed::Motion(p)) = g.push(f64::from(i) * 0.5, moving(), || i) {
                assert!(p.end - p.start < 60.0);
                closed += 1;
            }
        }
        assert_eq!(closed, 2);
        assert!(g.is_open());
    }
}
