//! Takes the camera's frames as they come.

use crate::actions::filming::state::Shared;
use crate::adapters::camera::detector_canvas::DetectorCanvas;
use crate::adapters::camera::frame::{Frame, read_frames as read_track};
use crate::adapters::camera::playing::Track;
use crate::adapters::clock::mono;

/// One frame from the camera: encoded at the set rate, looked at twice a second.
#[allow(
    clippy::needless_pass_by_value,
    reason = "the frame is handed over: it is closed here"
)]
pub(crate) fn on_frame(me: &Shared, frame: Frame, ctx: &DetectorCanvas) {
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
        && e.encoder.takes(3)
        && e.encoder.encode(&frame, t_us, st.frames.is_multiple_of(key_every))
    {
        st.frames += 1;
    }
    if st.rec.wants_gray(t_us) {
        st.look(t_us, &frame, ctx, me);
    }
    frame.close();
}

/// Feed the camera's frames to [`on_frame`]: from a track processor (true), or nothing (false:
/// the caller uses a timer).
pub(crate) fn read_frames(me: &Shared, track: &Track, ctx: DetectorCanvas) -> bool {
    let (m, me) = (me.clone(), me.clone());
    read_track(
        track,
        move || m.borrow().stopped,
        move |frame| on_frame(&me, frame, &ctx),
    )
}
