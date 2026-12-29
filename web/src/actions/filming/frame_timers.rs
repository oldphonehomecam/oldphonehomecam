//! Takes the camera's frames on a timer, and notices when none come.

use crate::actions::filming::frames::on_frame;
use crate::actions::filming::state::Shared;
use crate::adapters::camera::detector_canvas::DetectorCanvas;
use crate::adapters::camera::frame::time_frames as time_video;
use crate::adapters::clock::mono;
use crate::adapters::interval::Interval;
use crate::adapters::page;
use crate::adapters::video_element::VideoElement;
use crate::models::filming::Why;

/// Feed the camera's frames to [`on_frame`] on a timer, from the page's video.
pub(crate) fn time_frames(me: &Shared, video: &VideoElement, ctx: DetectorCanvas, fps: u32) -> Interval {
    let m = me.clone();
    time_video(video, (1000 / fps.clamp(1, 30)) as i32, move |f| on_frame(&m, f, &ctx))
}

/// Stop a camera that gives no frames.
pub(crate) fn expect_frames(me: &Shared, processor: bool) -> Interval {
    let m = me.clone();
    Interval::new(5_000, move || {
        // timers in a hidden tab are slowed down: only a track processor keeps time there
        let hidden = page::hidden();
        let mut st = m.borrow_mut();
        if (processor || !hidden) && mono() - st.last_frame > 15.0 {
            st.fail(Why::NoVideo);
        }
    })
}
