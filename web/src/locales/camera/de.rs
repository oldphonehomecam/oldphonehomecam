//! The camera's engine.

use super::Camera;

pub const WORDS: Camera = Camera {
    no_2d_context: "kein 2D-Kontext verfügbar",
    resolution_error: "kein Video in {w}×{h}",
    the_browser_dropped_the_camera: "der Browser hat den Zugriff auf die Kamera verloren",
    stopped_no_video: "die Kamera hat kein Video geliefert",
    stopped_in_another_tab: "dieser Browser nutzt bereits in einem anderen Tab eine Kamera",
    this_device_couldnt_prove_it: "dieses Gerät konnte nicht bestätigen, dass es diese Kamera ist ({e})",
};
