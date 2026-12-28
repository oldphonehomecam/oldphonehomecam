//! The camera's engine.

use super::Camera;

pub const WORDS: Camera = Camera {
    no_2d_context: "contexto 2D no disponible",
    resolution_error: "sin video en {w}×{h}",
    the_browser_dropped_the_camera: "el navegador perdió el acceso a la cámara",
    stopped_no_video: "la cámara no envió ningún video",
    stopped_in_another_tab: "este navegador ya tiene una cámara abierta en otra pestaña",
    this_device_couldnt_prove_it: "este dispositivo no pudo confirmar que es esta cámara ({e})",
};
