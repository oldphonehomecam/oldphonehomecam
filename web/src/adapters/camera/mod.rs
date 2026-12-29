//! This device's camera in the browser: its stream and frames, the encoder, and what the browser
//! tells of the device. What to do with them is `actions::filming`.

pub(crate) mod detector_canvas;
pub(crate) mod encoder;
pub(crate) mod frame;
pub(crate) mod lock;
pub(crate) mod permission;
pub(crate) mod picture;
pub(crate) mod playing;
pub(crate) mod sensors;
pub(crate) mod stream;
