//! What looking for movement keeps between frames.

use std::collections::HashMap;

use detect::{Detector, Grouper, Params};
use domain::Ms;

/// What looking for movement keeps: the detector, when the next look is due, and the JPEGs asked of
/// the host for the strongest moments (peaks) and the stills.
pub(super) struct Looking {
    pub(super) det: Detector,
    pub(super) grouper: Grouper<u32>,
    pub(super) next_det: f64,
    /// looks left before the detector starts over: the device turned its frames
    pub(super) turning: u8,
    pub(super) peaks: HashMap<u32, (f64, Vec<u8>)>,
    pub(super) next_peak: u32,
    pub(super) asks: HashMap<u64, Ask>,
    pub(super) next_ask: u64,
    pub(super) last_still: f64,
}

impl Looking {
    pub(super) fn new(params: &Params) -> Self {
        Self {
            det: Detector::new(params),
            grouper: Grouper::new(params),
            next_det: 0.0,
            turning: 0,
            peaks: HashMap::new(),
            next_peak: 0,
            asks: HashMap::new(),
            next_ask: 1,
            last_still: f64::MIN,
        }
    }
}

/// A JPEG the host was asked for.
pub(super) enum Ask {
    Peak(u32, f64),
    Still(Ms),
}
