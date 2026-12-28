//! The camera's engine.

use super::Camera;

pub const WORDS: Camera = Camera {
    no_2d_context: "contexto 2D indisponível",
    resolution_error: "sem vídeo em {w}×{h}",
    the_browser_dropped_the_camera: "o navegador perdeu o acesso à câmera",
    stopped_no_video: "a câmera não enviou nenhum vídeo",
    stopped_in_another_tab: "este navegador já está usando uma câmera em outra aba",
    this_device_couldnt_prove_it: "este aparelho não conseguiu confirmar que é esta câmera ({e})",
};
