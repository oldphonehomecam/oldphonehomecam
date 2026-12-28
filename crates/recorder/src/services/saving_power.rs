//! The settings while the device saves power.

use domain::{CameraSettings, Power};

/// Quality while saving power: on battery, or hot.
const SAVER_HEIGHT: u32 = 720;

const SAVER_FPS: u32 = 10;

/// The settings in use: the owner's, lowered while saving power.
pub fn effective(s: CameraSettings, p: Power) -> CameraSettings {
    let mut s = s;
    if p.saver {
        s.max_height = s.max_height.min(SAVER_HEIGHT);
        s.fps = s.fps.min(SAVER_FPS);
    }
    s
}
