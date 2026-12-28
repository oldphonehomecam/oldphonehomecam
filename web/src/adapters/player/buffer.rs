//! What of a video is here: more is added, and what is far from the playhead goes.

use crate::adapters::clock::sleep;
use crate::adapters::js;
use crate::adapters::js::msg;
use crate::adapters::player::open::{AppendError, Player};
use wasm_bindgen::JsCast;

/// when there's no room for more, this much stays behind the playhead, s
pub(crate) const KEEP_BEHIND: f64 = 10.0;

/// What a video or its buffer has: from, to, s.
pub fn ranges(r: &web_sys::TimeRanges) -> Vec<(f64, f64)> {
    (0..r.length())
        .filter_map(|i| Some((r.start(i).ok()?, r.end(i).ok()?)))
        .collect()
}

impl Player {
    pub(crate) async fn idle(&self) {
        while self.sb.updating() {
            sleep(10).await;
        }
    }

    pub async fn append(&self, bytes: &[u8]) -> Result<(), AppendError> {
        self.idle().await;
        let mut b = bytes.to_vec();
        if let Err(e) = self.sb.append_buffer_with_u8_array(&mut b) {
            let full = e
                .dyn_ref::<web_sys::DomException>()
                .is_some_and(|e| e.name() == "QuotaExceededError");
            return Err(if full {
                AppendError::Full
            } else {
                AppendError::Browser(msg(e))
            });
        }
        self.idle().await;
        Ok(())
    }

    /// A long video doesn't fit whole: only what is around the playhead stays, up to `end`.
    pub async fn make_room(&self, end: f64) {
        self.remove(0.0, self.now() - KEEP_BEHIND).await;
        self.remove(end, f64::INFINITY).await;
    }

    pub(crate) async fn remove(&self, from: f64, to: f64) {
        if to > from {
            let _ = self.sb.remove(from, to);
            self.idle().await;
        }
    }

    /// Say how long the video is before all of it is here, so any part can be asked for.
    pub async fn set_length(&self, secs: f64) {
        self.idle().await;
        js::set(&self.ms, "duration", secs);
    }

    /// `t` can play now.
    pub fn has(&self, t: f64) -> bool {
        self.ranges().iter().any(|r| r.0 <= t && t < r.1)
    }

    /// The first moment after `t` that can play, when `t` can't.
    pub fn next_after(&self, t: f64) -> Option<f64> {
        self.ranges().iter().map(|r| r.0).find(|&s| s > t)
    }

    pub(crate) fn ranges(&self) -> Vec<(f64, f64)> {
        self.sb.buffered().map_or_default(|r| ranges(&r))
    }

    /// Told that all of it is here ([`Self::finish`]); more may still come after a jump back.
    pub fn finished(&self) -> bool {
        js::get(&self.ms, "readyState").as_string().as_deref() == Some("ended")
    }

    /// Start of what is buffered (videos keep the camera's media time).
    pub fn start(&self) -> Option<f64> {
        self.ranges().first().map(|r| r.0)
    }

    pub fn end(&self) -> Option<f64> {
        self.ranges().last().map(|r| r.1)
    }

    pub fn finish(&self) {
        if let Ok(f) = js::get(&self.ms, "endOfStream").dyn_into::<js_sys::Function>() {
            let _ = f.call0(&self.ms);
        }
    }
}
