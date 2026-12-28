//! Takes the camera's frames on a timer, and notices when none come.

use crate::actions::filming::frames::on_frame;
use crate::actions::filming::state::Shared;
use crate::adapters::clock::mono;
use crate::adapters::interval::Interval;
use crate::adapters::js::failure;
use crate::adapters::{js, page};
use crate::models::failure::Failure;
use crate::models::filming::Why;
use crate::models::res::Res;
use wasm_bindgen::JsCast;
use web_sys::{HtmlVideoElement, OffscreenCanvas, OffscreenCanvasRenderingContext2d, VideoFrame};

/// Where the detector's small frames are drawn.
pub(crate) fn detector_canvas() -> Res<OffscreenCanvasRenderingContext2d> {
    let canvas = OffscreenCanvas::new(detect::W as u32, detect::H as u32).map_err(failure)?;
    let opts = js_sys::Object::new();
    js::set(&opts, "willReadFrequently", true);
    Ok(canvas
        .get_context_with_context_options("2d", &opts)
        .map_err(failure)?
        .ok_or_else(|| Failure::Browser("no 2D context".into()))?
        .unchecked_into())
}

/// Feed the camera's frames to [`on_frame`] on a timer, from the page's video.
pub(crate) fn time_frames(
    me: &Shared,
    video: &HtmlVideoElement,
    ctx: OffscreenCanvasRenderingContext2d,
    fps: u32,
) -> Interval {
    let (m, v) = (me.clone(), video.clone());
    Interval::new((1000 / fps.clamp(1, 30)) as i32, move || {
        if v.ready_state() >= 2
            && let Ok(f) = VideoFrame::new_with_html_video_element(&v)
        {
            on_frame(&m, f, &ctx);
        }
    })
}

/// Stop a camera that gives no frames.
pub(crate) fn expect_frames(me: &Shared, processor: bool) -> Interval {
    let m = me.clone();
    Interval::new(5_000, move || {
        // timers in a hidden tab are slowed down: only a track processor keeps time there
        let hidden = page::window().document().is_some_and(|d| d.hidden());
        let mut st = m.borrow_mut();
        if (processor || !hidden) && mono() - st.last_frame > 15.0 {
            st.fail(Why::NoVideo);
        }
    })
}
