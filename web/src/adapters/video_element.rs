//! A `<video>` of the page: starting it, and its size.

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// Starts a video. When a newer request pauses or replaces it first, the browser rejects `play()`
/// with "AbortError": expected (the newest request wins), so it is dropped; any other failure
/// still reaches the console.
pub fn play(video: &web_sys::HtmlVideoElement) {
    thread_local! {
        static QUIET: Closure<dyn FnMut(JsValue)> = Closure::new(|e: JsValue| {
            if e.dyn_ref::<web_sys::DomException>().is_none_or(|e| e.name() != "AbortError") {
                web_sys::console::error_1(&e);
            }
        });
    }
    if let Ok(p) = video.play() {
        QUIET.with(|q| {
            let _ = p.catch(q);
        });
    }
}

/// A `<video>` of the page.
pub(crate) type VideoElement = web_sys::HtmlVideoElement;

/// The size of what it shows: (width, height); 0 before it has a picture.
pub(crate) fn video_size(video: &VideoElement) -> (u32, u32) {
    (video.video_width(), video.video_height())
}
