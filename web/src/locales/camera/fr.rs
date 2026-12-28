//! The camera's engine.

use super::Camera;

pub const WORDS: Camera = Camera {
    no_2d_context: "contexte 2D indisponible",
    resolution_error: "pas de vidéo en {w}×{h}",
    the_browser_dropped_the_camera: "le navigateur a perdu l’accès à la caméra",
    stopped_no_video: "la caméra n’a envoyé aucune vidéo",
    stopped_in_another_tab: "ce navigateur utilise déjà une caméra dans un autre onglet",
    this_device_couldnt_prove_it: "cet appareil n’a pas pu confirmer l’identité de la caméra ({e})",
};
