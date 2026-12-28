//! Takes the camera's frames as they come.

use crate::actions::filming::state::Shared;
use crate::adapters::clock::mono;
use crate::adapters::js::wait_any;
use crate::adapters::{js, page};
use wasm_bindgen::JsCast;
use web_sys::{MediaStreamTrack, OffscreenCanvasRenderingContext2d, VideoFrame};

/// One frame from the camera: encoded at the set rate, looked at twice a second.
#[allow(
    clippy::needless_pass_by_value,
    reason = "the frame is handed over: it is closed here"
)]
pub(crate) fn on_frame(me: &Shared, frame: VideoFrame, ctx: &OffscreenCanvasRenderingContext2d) {
    let mut st = me.borrow_mut();
    st.last_frame = mono();
    let t = mono() - st.t0;
    let t_us = (t * 1e6).round() as i64;
    let fps = st.encoding.1.clamp(1, 30);
    let step = 1.0 / f64::from(fps);
    if st.stopped || t < st.next_frame - 0.005 {
        frame.close();
        return;
    }
    st.next_frame = if st.next_frame + step < t {
        t + step
    } else {
        st.next_frame + step
    };
    let key_every = u64::from(fps * 2);
    if let Some(e) = &st.enc
        && e.encoder.state() == web_sys::CodecState::Configured
        && e.encoder.encode_queue_size() <= 3
    {
        let init = web_sys::VideoFrameInit::new();
        // web-sys declares this an i32 (35 minutes of microseconds); it is a 64-bit number
        js::set(&init, "timestamp", t_us as f64);
        if let Ok(copy) = VideoFrame::new_with_video_frame_and_video_frame_init(&frame, &init) {
            let o = web_sys::VideoEncoderEncodeOptions::new();
            o.set_key_frame(st.frames.is_multiple_of(key_every));
            if e.encoder.encode_with_options(&copy, &o).is_ok() {
                st.frames += 1;
            }
            copy.close();
        }
    }
    if st.rec.wants_gray(t_us) {
        st.look(t_us, &frame, ctx, me);
    }
    frame.close();
}

/// Feed the camera's frames to [`on_frame`]: from a track processor (true), or nothing (false:
/// the caller uses a timer).
pub(crate) fn read_frames(me: &Shared, track: &MediaStreamTrack, ctx: OffscreenCanvasRenderingContext2d) -> bool {
    if !js_sys::Reflect::has(&page::window(), &"MediaStreamTrackProcessor".into()).unwrap_or(false) {
        return false;
    }
    let Ok(p) = web_sys::MediaStreamTrackProcessor::new(&web_sys::MediaStreamTrackProcessorInit::new(track)) else {
        return false;
    };
    let reader: web_sys::ReadableStreamDefaultReader = p.readable().get_reader().unchecked_into();
    let me = me.clone();
    wasm_bindgen_futures::spawn_local(async move {
        while let Ok(r) = wait_any(reader.read()).await {
            if js::get(&r, "done").as_bool() == Some(true) {
                break;
            }
            let frame: VideoFrame = js::get(&r, "value").unchecked_into();
            if me.borrow().stopped {
                frame.close();
                let _ = reader.cancel();
                break;
            }
            on_frame(&me, frame, &ctx);
        }
    });
    true
}
