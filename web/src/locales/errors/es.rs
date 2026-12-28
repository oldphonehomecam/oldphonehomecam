//! What went wrong on the way to the home, or in the browser, as the end of "Couldn't save: …".

use super::Errors;

pub const WORDS: Errors = Errors {
    unreachable: "se perdió la conexión",
    cancelled: "se canceló",
    missing_piece: "una parte no llegó",
    no_file: "no se pudo crear el archivo",
    no_room: "este dispositivo está lleno",
    no_video: "la cámara no envió ningún video",
    no_encoder: "sin video en {w}×{h}",
    other_tab: "este navegador ya tiene una cámara abierta en otra pestaña",
    no_key_database: "este navegador no puede guardar la clave de la cámara",
    cannot_share: "este navegador no puede compartir archivos",
    http: "HTTP {status}",
    player_no_addsourcebuffer: "no se puede cargar el video (addSourceBuffer)",
    player_no_room_for_more_video: "no hay espacio para más video",
    player_this_browser_cannot_play_video: "este navegador no puede reproducir videos en partes (sin Media Source)",
};
