//! Camera mode: this device records recordings with movement at full quality, with pre- and
//! post-roll, plus a still a minute, into its outbox, and uploads them to the home computer.
//!
//! The recording itself is `recorder` (the same core as the Android app and the Linux camera):
//! this page gives it frames (gray, twice a second, for the detector), the `WebCodecs` encoder's
//! output, the JPEGs it asks for, and battery and heat; and keeps what it makes in the OPFS
//! outbox until the home computer has it.
//!
//! Frames come from a track processor where the browser has one (it keeps running in a hidden
//! tab, where timers slow down), else from the video element on a timer.

pub(crate) mod encoded;
pub(crate) mod follow_camera;
pub(crate) mod frame_timers;
pub(crate) mod frames;
pub(crate) mod left_camera;
pub(crate) mod linked;
pub(crate) mod look;
pub(crate) mod one_link;
pub(crate) mod open_camera;
pub(crate) mod pair_link;
pub(crate) mod preview;
pub(crate) mod record_for;
pub(crate) mod running;
pub(crate) mod second_line;
pub(crate) mod send_pieces;
pub(crate) mod sensors;
pub(crate) mod start_camera;
pub(crate) mod start_encoder;
pub(crate) mod start_filming;
pub(crate) mod state;
pub(crate) mod status;
pub(crate) mod stop_camera;
pub(crate) mod take_step;
pub(crate) mod this_camera;
pub(crate) mod uploader;
pub(crate) mod viewfinder;
pub(crate) mod web_out;
