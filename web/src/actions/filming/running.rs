//! A running camera.

use crate::actions::filming::sensors::Sensors;
use crate::actions::filming::state::Shared;
use crate::adapters::camera::lock::Lock;
use crate::adapters::camera::playing::Ended;
use crate::adapters::camera::stream::Stream;
use crate::adapters::interval::Interval;
use crate::adapters::screen_on::ScreenOn;

/// Everything a running camera holds; dropping it stops the camera.
pub struct Running {
    pub(crate) _tick: Option<Interval>,
    pub(crate) _watchdog: Interval,
    pub(crate) _sensors: Sensors,
    pub(crate) stream: Stream,
    pub(crate) me: Shared,
    pub(crate) screen: ScreenOn,
    pub(crate) _on_ended: Ended,
    pub(crate) release: Lock,
}

impl Drop for Running {
    fn drop(&mut self) {
        let mut st = self.me.borrow_mut();
        st.stop();
        if let Some(e) = st.enc.take() {
            e.encoder.close();
        }
        drop(st);
        self.stream.close_quietly();
        self.screen.let_go();
        self.release.release();
    }
}
