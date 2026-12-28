//! A run of change, its peak, and how it ended.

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
    pub(crate) run: u32,
    pub(crate) last_moving: f64,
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
