//! What went wrong on the way to the home.

use super::Errors;

pub const WORDS: Errors = Errors {
    client_refused: "rechazado",
    client_the_piece_did_not_arrive: "no llegó una parte",
    client_the_store_did_not_answer: "el almacenamiento no respondió",
    connection_lost: "Se perdió la conexión",
    home_offline: "La casa está sin conexión",
    owner_ended: "Tu sesión de dueño terminó; inicia sesión de nuevo",
    sentence: "{error}.",
    key_indexeddb_request_failed: "Error al acceder a los datos del navegador (IndexedDB)",
    key_this_browser_has_no_indexeddb: "este navegador no tiene IndexedDB",
    net_the_server_refused_the_connection: "el servidor rechazó la conexión (inicia sesión de nuevo)",
    player_context_error: "El navegador no puede cargar el video (sin addSourceBuffer).",
    player_no_addsourcebuffer: "no se puede cargar el video (addSourceBuffer)",
    player_no_room_for_more_video: "no hay espacio para más video",
    player_this_browser_cannot_play_video: "este navegador no puede reproducir videos en partes (sin Media Source)",
    util_http: "HTTP {status}",
    util_this_browser_cannot_share_files: "este navegador no puede compartir archivos",
    util_unexpected_value: "valor inesperado {v}",
};
