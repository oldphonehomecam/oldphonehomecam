//! The camera's frames, as they come: from a track processor, or from the page's video on a timer.

use crate::adapters::camera::playing::Track;
use crate::adapters::interval::Interval;
use crate::adapters::js::wait_any;
use crate::adapters::video_element::VideoElement;
use crate::adapters::{js, page};
use wasm_bindgen::JsCast;
use web_sys::VideoFrame;

/// One frame from the camera; closed when done with.
pub(crate) struct Frame(pub(crate) VideoFrame);

impl Frame {
    pub(crate) fn close(self) {
        self.0.close();
    }
}

/// Hand the camera's frames to `each` as they come from a track processor (true), until
/// `stopped` (the frame then is closed); or nothing (false: the caller uses a timer).
pub(crate) fn read_frames(
    track: &Track,
    stopped: impl Fn() -> bool + 'static,
    mut each: impl FnMut(Frame) + 'static,
) -> bool {
    if !js_sys::Reflect::has(&page::window(), &"MediaStreamTrackProcessor".into()).unwrap_or(false) {
        return false;
    }
    let Ok(p) = web_sys::MediaStreamTrackProcessor::new(&web_sys::MediaStreamTrackProcessorInit::new(&track.0)) else {
        return false;
    };
    let reader: web_sys::ReadableStreamDefaultReader = p.readable().get_reader().unchecked_into();
    wasm_bindgen_futures::spawn_local(async move {
        while let Ok(r) = wait_any(reader.read()).await {
            if js::get(&r, "done").as_bool() == Some(true) {
                break;
            }
            let frame: VideoFrame = js::get(&r, "value").unchecked_into();
            if stopped() {
                frame.close();
                let _ = reader.cancel();
                break;
            }
            each(Frame(frame));
        }
    });
    true
}

/// Hand the frames of the page's video to `each`, every `ms` milliseconds once it plays.
pub(crate) fn time_frames(video: &VideoElement, ms: i32, mut each: impl FnMut(Frame) + 'static) -> Interval {
    let v = video.clone();
    Interval::new(ms, move || {
        if v.ready_state() >= 2
            && let Ok(f) = VideoFrame::new_with_html_video_element(&v)
        {
            each(Frame(f));
        }
    })
}
