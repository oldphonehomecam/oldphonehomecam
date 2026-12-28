//! The camera's engine.

use super::Camera;

pub const WORDS: Camera = Camera {
    no_2d_context: "no 2D context",
    resolution_error: "no video at {w}×{h}",
    the_browser_dropped_the_camera: "the browser dropped the camera lock",
    stopped_no_video: "the camera gave no video",
    stopped_in_another_tab: "this browser already runs a camera in another tab",
    this_device_couldnt_prove_it: "this device couldn't prove it is this camera ({e})",
};
