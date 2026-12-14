//! Playing fragmented MP4 in a `<video>` through Media Source Extensions (`ManagedMediaSource`
//! where that is what the browser has, as on iPhones).

use std::cell::Cell;

use js_sys::Reflect;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlVideoElement, SourceBuffer};

use crate::util::{self, Res, msg, sleep};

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

/// The MIME type for a clip whose init segment is `init`.
pub fn mime_of(init: &[u8]) -> Option<String> {
    let track = media::split(init).ok()?.track?;
    Some(format!("video/mp4; codecs=\"{}\"", track.codec_string()))
}

impl Player {
    pub async fn open(video: &HtmlVideoElement, mime: &str) -> Res<Self> {
        let w = util::window();
        let (ctor, managed) = match util::get(&w, "ManagedMediaSource") {
            c if !c.is_undefined() => (c, true),
            _ => (util::get(&w, "MediaSource"), false),
        };
        let ctor: js_sys::Function = ctor.dyn_into().map_err(|_| "this browser cannot play video pieces (no Media Source)")?;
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
        let add: js_sys::Function = util::get(&ms, "addSourceBuffer").dyn_into().map_err(|_| "no addSourceBuffer")?;
        let sb: SourceBuffer = add.call1(&ms, &mime.into()).map_err(|e| format!("cannot play {mime}: {}", msg(e)))?.unchecked_into();
        Ok(Self { video: video.clone(), ms, sb, url: Some(url), last_end: Cell::new(0.0), step: Cell::new(0.0) })
    }

    async fn idle(&self) {
        while self.sb.updating() {
            sleep(10).await;
        }
    }

    pub async fn append(&self, bytes: &[u8]) -> Res<()> {
        self.idle().await;
        let mut b = bytes.to_vec();
        self.sb.append_buffer_with_u8_array(&mut b).map_err(msg)?;
        self.idle().await;
        Ok(())
    }

    /// Start of what is buffered (clips keep the camera's media time).
    pub fn start(&self) -> Option<f64> {
        let r = self.sb.buffered().ok()?;
        (r.length() > 0).then(|| r.start(0).ok()).flatten()
    }

    pub fn end(&self) -> Option<f64> {
        let r = self.sb.buffered().ok()?;
        (r.length() > 0).then(|| r.end(r.length() - 1).ok()).flatten()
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
            let _ = self.video.play();
        }
    }

    pub fn finish(&self) {
        if let Ok(f) = util::get(&self.ms, "endOfStream").dyn_into::<js_sys::Function>() {
            let _ = f.call0(&self.ms);
        }
    }

    /// Play a clip from 0:00, as its saved file does: the fragments appended from now on move
    /// back by where the clip's first fragment (`first`, after `init`) starts.
    pub fn start_at_zero(&self, init: &[u8], first: &[u8]) {
        let start = media::split(&[init, first].concat()).ok().and_then(|s| s.fragments.first().map(|f| f.start)).unwrap_or(0);
        util::set(&self.sb, "timestampOffset", -(start as f64) / 1e6);
    }

    pub fn seek_start(&self) {
        if let Some(s) = self.start() {
            self.video.set_current_time(s);
        }
        let _ = self.video.play();
    }
}
