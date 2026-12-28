//! Playing fragmented MP4 in a `<video>` through Media Source Extensions (`ManagedMediaSource`
//! where that is what the browser has, as on iPhones).

use std::cell::Cell;

use js_sys::Reflect;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlVideoElement, SourceBuffer};

use crate::util::{self, msg, sleep};

pub enum OpenError {
    MissingMediaSource,
    MissingSourceBuffer,
    UnsupportedCodec,
    Other(String),
}

impl From<String> for OpenError {
    fn from(detail: String) -> Self {
        Self::Other(detail)
    }
}

pub enum AppendError {
    Full,
    Browser(String),
}

/// when there's no room for more, this much stays behind the playhead, s
const KEEP_BEHIND: f64 = 10.0;

pub struct Player {
    video: HtmlVideoElement,
    ms: JsValue,
    sb: SourceBuffer,
    url: Option<String>,
    /// live: the buffered end last seen, and how much one append adds (a frame from a browser
    /// camera, a 2-second GOP from a recorder)
    last_end: Cell<f64>,
    step: Cell<f64>,
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(u) = &self.url {
            let _ = web_sys::Url::revoke_object_url(u);
        }
    }
}

/// What a video or its buffer has: from, to, s.
pub fn ranges(r: &web_sys::TimeRanges) -> Vec<(f64, f64)> {
    (0..r.length()).filter_map(|i| Some((r.start(i).ok()?, r.end(i).ok()?))).collect()
}

/// The MIME type for a video whose init segment is `init`.
pub fn mime_of(init: &[u8]) -> Option<String> {
    let track = media::split(init).ok()?.track?;
    Some(format!("video/mp4; codecs=\"{}\"", track.codec_string()))
}

impl Player {
    pub async fn open(video: &HtmlVideoElement, mime: &str) -> Result<Self, OpenError> {
        let window = util::window();
        let (ctor, managed) = match util::get(&window, "ManagedMediaSource") {
            c if !c.is_undefined() => (c, true),
            _ => (util::get(&window, "MediaSource"), false),
        };
        let ctor: js_sys::Function = ctor.dyn_into().map_err(|_| OpenError::MissingMediaSource)?;
        let ms = Reflect::construct(&ctor, &js_sys::Array::new()).map_err(msg)?;
        let url = web_sys::Url::create_object_url_with_source(ms.unchecked_ref()).map_err(msg)?;
        if managed {
            // required for ManagedMediaSource
            util::set(video, "disableRemotePlayback", true);
        }
        video.set_src(&url);
        for _ in 0..100 {
            if util::get(&ms, "readyState").as_string().as_deref() == Some("open") {
                break;
            }
            sleep(20).await;
        }
        let add: js_sys::Function = util::get(&ms, "addSourceBuffer").dyn_into().map_err(|_| OpenError::MissingSourceBuffer)?;
        let sb: SourceBuffer = add.call1(&ms, &mime.into()).map_err(|_| OpenError::UnsupportedCodec)?.unchecked_into();
        Ok(Self { video: video.clone(), ms, sb, url: Some(url), last_end: Cell::new(0.0), step: Cell::new(0.0) })
    }

    async fn idle(&self) {
        while self.sb.updating() {
            sleep(10).await;
        }
    }

    pub async fn append(&self, bytes: &[u8]) -> Result<(), AppendError> {
        self.idle().await;
        let mut b = bytes.to_vec();
        if let Err(e) = self.sb.append_buffer_with_u8_array(&mut b) {
            let full = e.dyn_ref::<web_sys::DomException>().is_some_and(|e| e.name() == "QuotaExceededError");
            return Err(if full { AppendError::Full } else { AppendError::Browser(msg(e)) });
        }
        self.idle().await;
        Ok(())
    }

    /// A long video doesn't fit whole: only what is around the playhead stays, up to `end`.
    pub async fn make_room(&self, end: f64) {
        self.remove(0.0, self.now() - KEEP_BEHIND).await;
        self.remove(end, f64::INFINITY).await;
    }

    async fn remove(&self, from: f64, to: f64) {
        if to > from {
            let _ = self.sb.remove(from, to);
            self.idle().await;
        }
    }

    /// Say how long the video is before all of it is here, so any part can be asked for.
    pub async fn set_length(&self, secs: f64) {
        self.idle().await;
        util::set(&self.ms, "duration", secs);
    }

    /// Where the video is.
    pub fn now(&self) -> f64 {
        self.video.current_time()
    }

    pub fn go(&self, t: f64) {
        self.video.set_current_time(t);
    }

    /// `t` can play now.
    pub fn has(&self, t: f64) -> bool {
        self.ranges().iter().any(|r| r.0 <= t && t < r.1)
    }

    /// The first moment after `t` that can play, when `t` can't.
    pub fn next_after(&self, t: f64) -> Option<f64> {
        self.ranges().iter().map(|r| r.0).find(|&s| s > t)
    }

    fn ranges(&self) -> Vec<(f64, f64)> {
        self.sb.buffered().map_or_default(|r| ranges(&r))
    }

    /// Told that all of it is here ([`Self::finish`]); more may still come after a jump back.
    pub fn finished(&self) -> bool {
        util::get(&self.ms, "readyState").as_string().as_deref() == Some("ended")
    }

    /// Start of what is buffered (videos keep the camera's media time).
    pub fn start(&self) -> Option<f64> {
        self.ranges().first().map(|r| r.0)
    }

    pub fn end(&self) -> Option<f64> {
        self.ranges().last().map(|r| r.1)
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
            util::play(&self.video);
        }
    }

    pub fn finish(&self) {
        if let Ok(f) = util::get(&self.ms, "endOfStream").dyn_into::<js_sys::Function>() {
            let _ = f.call0(&self.ms);
        }
    }

    /// Play a video from 0:00, as its saved file does: the fragments appended from now on move
    /// back by where the video's first fragment (`first`, after `init`) starts.
    pub fn start_at_zero(&self, init: &[u8], first: &[u8]) {
        let start = media::split(&[init, first].concat()).ok().and_then(|s| s.fragments.first().map(|f| f.start)).unwrap_or(0);
        util::set(&self.sb, "timestampOffset", -(start as f64) / 1e6);
    }

    pub fn seek_start(&self) {
        if let Some(s) = self.start() {
            self.video.set_current_time(s);
        }
        util::play(&self.video);
    }
}
