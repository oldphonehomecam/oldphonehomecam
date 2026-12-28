//! What records now.

use crate::actions::camera::kept::Own;
use crate::actions::camera::made::Run;

/// What records now.
pub(crate) enum Running {
    /// ffmpeg makes the video
    Made(Run),
    /// a camera's own video is kept
    Kept(Own),
}

impl Running {
    pub(crate) fn ended(&mut self) -> bool {
        match self {
            Self::Made(r) => !matches!(r.child.try_wait(), Ok(None)),
            Self::Kept(o) => o.ended(),
        }
    }

    pub(crate) fn stop(self) {
        match self {
            Self::Made(r) => r.stop(),
            Self::Kept(o) => o.stop(),
        }
    }
}
