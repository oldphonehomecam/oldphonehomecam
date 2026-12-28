//! The settings of the detector and the grouper.

use crate::models::frame::{GH, GW, NB};

/// Settings for [`Detector`](crate::Detector) and [`Grouper`](crate::Grouper).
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
        Self {
            fps: 2.0,
            min_blocks: 2,
            absorb_secs: 10.0,
            masks: vec![],
            gap_secs: 15.0,
            min_moving: 3,
            burst_secs: 3.0,
            max_secs: 600.0,
        }
    }
}

impl Params {
    /// The blocks in `masks`.
    pub(crate) fn masked_blocks(&self) -> Vec<bool> {
        let mut owner_mask = vec![false; NB];
        for m in &self.masks {
            let (x0, y0) = ((m[0] * GW as f32) as usize, (m[1] * GH as f32) as usize);
            let (x1, y1) = (
                (((m[0] + m[2]) * GW as f32).ceil() as usize).min(GW),
                (((m[1] + m[3]) * GH as f32).ceil() as usize).min(GH),
            );
            for y in y0..y1 {
                for x in x0..x1 {
                    owner_mask[y * GW + x] = true;
                }
            }
        }
        owner_mask
    }
}
