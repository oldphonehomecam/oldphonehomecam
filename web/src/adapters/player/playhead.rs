//! Where a video is, and following a live one.

use crate::adapters::player::open::Player;
use crate::adapters::{js, video_element};

impl Player {
    /// Where the video is.
    pub fn now(&self) -> f64 {
        self.video.current_time()
    }

    pub fn go(&self, t: f64) {
        self.video.set_current_time(t);
    }

    /// Live: play a little behind the newest frame (by about what one append adds, so playback
    /// never runs dry between appends), and keep only the last half minute buffered.
    pub async fn follow(&self) {
        let Some(end) = self.end() else { return };
        let grew = end - self.last_end.get();
        if grew > 0.0 && grew < 10.0 {
            self.step.set(grew.max(self.step.get() * 0.9));
        }
        self.last_end.set(end);
        let lag = (self.step.get() + 0.3).max(0.5);
        let now = self.video.current_time();
        if now < end - lag - 3.0 || now > end {
            self.video.set_current_time((end - lag).max(0.0));
        }
        if let Some(start) = self.start()
            && end - start > 60.0
            && !self.sb.updating()
        {
            let _ = self.sb.remove(start, end - 30.0);
            self.idle().await;
        }
        if self.video.paused() {
            video_element::play(&self.video);
        }
    }

    /// Play a video from 0:00, as its saved file does: the fragments appended from now on move
    /// back by where the video's first fragment (`first`, after `init`) starts.
    pub fn start_at_zero(&self, init: &[u8], first: &[u8]) {
        let start = media::split(&[init, first].concat())
            .ok()
            .and_then(|s| s.fragments.first().map(|f| f.start))
            .unwrap_or(0);
        js::set(&self.sb, "timestampOffset", -(start as f64) / 1e6);
    }

    pub fn seek_start(&self) {
        if let Some(s) = self.start() {
            self.video.set_current_time(s);
        }
        video_element::play(&self.video);
    }
}
