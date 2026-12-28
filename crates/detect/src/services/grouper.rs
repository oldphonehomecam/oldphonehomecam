//! Frames with change, grouped into recordings.

use crate::models::frame::Frame;
use crate::models::params::Params;
use crate::models::recording::{Closed, Peak, Recording};

/// Groups detector frames into recordings. `S` identifies a frame for the caller (file, offset...).
pub struct Grouper<S> {
    gap: f64,
    pub(crate) min_moving: u32,
    pub(crate) burst_secs: f64,
    pub(crate) max_secs: f64,
    open: Option<Recording<S>>,
}

impl<S> Grouper<S> {
    pub const fn new(p: &Params) -> Self {
        Self {
            gap: p.gap_secs,
            min_moving: p.min_moving,
            burst_secs: p.burst_secs,
            max_secs: p.max_secs,
            open: None,
        }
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
            let p = self.open.get_or_insert(Recording {
                start: t,
                end: t,
                moving: 0,
                burst: 0,
                run: 0,
                last_moving: f64::MIN,
                max_frac: 0.0,
                peak: None,
            });
            p.end = t;
            p.max_frac = p.max_frac.max(f.frac);
            if f.moving {
                p.moving += 1;
                p.run = if t - p.last_moving <= self.burst_secs {
                    p.run + 1
                } else {
                    1
                };
                p.burst = p.burst.max(p.run);
                p.last_moving = t;
                if p.peak.as_ref().is_none_or(|k| f.blocks > k.blocks) {
                    p.peak = Some(Peak {
                        blocks: f.blocks,
                        frac: f.frac,
                        boxes: f.boxes,
                        at: at(),
                    });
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
