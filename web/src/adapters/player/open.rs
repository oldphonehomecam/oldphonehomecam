//! Playing fragmented MP4 in a `<video>` through Media Source Extensions (`ManagedMediaSource` where that is
//! what the browser has, as on iPhones).

use crate::adapters::clock::sleep;
use crate::adapters::js::failure;
use crate::adapters::{js, page};
use crate::models::video_problem::VideoProblem;
use js_sys::Reflect;
use std::cell::Cell;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlVideoElement, SourceBuffer};

pub struct Player {
    pub(crate) video: HtmlVideoElement,
    pub(crate) ms: JsValue,
    pub(crate) sb: SourceBuffer,
    pub(crate) url: Option<String>,
    /// live: the buffered end last seen, and how much one append adds (a frame from a browser
    /// camera, a 2-second GOP from a recorder)
    pub(crate) last_end: Cell<f64>,
    pub(crate) step: Cell<f64>,
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(u) = &self.url {
            let _ = web_sys::Url::revoke_object_url(u);
        }
    }
}

/// The MIME type for a video whose init segment is `init`.
pub fn mime_of(init: &[u8]) -> Option<String> {
    let track = media::split(init).ok()?.track?;
    Some(format!("video/mp4; codecs=\"{}\"", track.codec_string()))
}

impl Player {
    pub async fn open(video: &HtmlVideoElement, mime: &str) -> Result<Self, VideoProblem> {
        let window = page::window();
        let (ctor, managed) = match js::get(&window, "ManagedMediaSource") {
            c if !c.is_undefined() => (c, true),
            _ => (js::get(&window, "MediaSource"), false),
        };
        let ctor: js_sys::Function = ctor.dyn_into().map_err(|_| VideoProblem::MissingMediaSource)?;
        let ms = Reflect::construct(&ctor, &js_sys::Array::new()).map_err(failure)?;
        let url = web_sys::Url::create_object_url_with_source(ms.unchecked_ref()).map_err(failure)?;
        if managed {
            // required for ManagedMediaSource
            js::set(video, "disableRemotePlayback", true);
        }
        video.set_src(&url);
        for _ in 0..100 {
            if js::get(&ms, "readyState").as_string().as_deref() == Some("open") {
                break;
            }
            sleep(20).await;
        }
        let add: js_sys::Function = js::get(&ms, "addSourceBuffer")
            .dyn_into()
            .map_err(|_| VideoProblem::MissingSourceBuffer)?;
        let sb: SourceBuffer = add
            .call1(&ms, &mime.into())
            .map_err(|_| VideoProblem::UnsupportedCodec)?
            .unchecked_into();
        Ok(Self {
            video: video.clone(),
            ms,
            sb,
            url: Some(url),
            last_end: Cell::new(0.0),
            step: Cell::new(0.0),
        })
    }
}
