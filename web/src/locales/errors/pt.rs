//! What went wrong on the way to the home.

use super::Errors;

pub const WORDS: Errors = Errors {
    client_refused: "recusado",
    client_the_piece_did_not_arrive: "uma parte não chegou",
    client_the_store_did_not_answer: "o armazenamento não respondeu",
    connection_lost: "A conexão caiu",
    home_offline: "A casa está offline",
    owner_ended: "Sua sessão de dono terminou; entre de novo",
    sentence: "{error}.",
    key_indexeddb_request_failed: "não foi possível acessar os dados do navegador (IndexedDB)",
    key_this_browser_has_no_indexeddb: "este navegador não tem suporte a IndexedDB",
    net_the_server_refused_the_connection: "o servidor recusou a conexão (entre de novo)",
    player_context_error: "O navegador não conseguiu carregar o vídeo (sem addSourceBuffer).",
    player_no_addsourcebuffer: "não foi possível carregar o vídeo (addSourceBuffer)",
    player_no_room_for_more_video: "não há espaço para mais vídeo",
    player_this_browser_cannot_play_video: "este navegador não consegue reproduzir vídeos em partes (sem Media Source)",
    util_http: "HTTP {status}",
    util_this_browser_cannot_share_files: "este navegador não consegue compartilhar arquivos",
    util_unexpected_value: "valor inesperado {v}",
};
