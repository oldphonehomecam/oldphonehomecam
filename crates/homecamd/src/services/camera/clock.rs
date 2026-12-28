//! A camera's clock put on ours.

/// The camera's clock put on ours. A camera's own times are even, where frames arrive in bursts; but
/// its clock runs at its own pace.
#[derive(Default)]
pub(crate) struct Clock {
    pub(crate) offset: Option<f64>,
    pub(crate) last: i64,
}

impl Clock {
    /// Our time of a frame the camera made at `theirs` and that came at `now` (µs).
    pub(crate) fn ours(&mut self, theirs: i64, now: i64) -> i64 {
        let seen = (now - theirs) as f64;
        let offset = match self.offset {
            // the camera started over, or set its clock
            Some(o) if (seen - o).abs() > 5e6 => seen,
            // one that came sooner than all before was held up less: the times lean on those
            Some(o) if seen < o => o + (seen - o) * 0.1,
            Some(o) => o + (seen - o) * 0.002,
            None => seen,
        };
        self.offset = Some(offset);
        self.last = (theirs + offset as i64).max(self.last + 1000);
        self.last
    }
}
