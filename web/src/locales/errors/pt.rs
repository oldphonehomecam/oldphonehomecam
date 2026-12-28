//! What went wrong on the way to the home, or in the browser, as the end of "Couldn't save: …".

use super::Errors;

pub const WORDS: Errors = Errors {
    unreachable: "a conexão caiu",
    cancelled: "foi cancelado",
    missing_piece: "uma parte não chegou",
    no_file: "não foi possível criar o arquivo",
    no_room: "este aparelho está cheio",
    no_video: "a câmera não enviou nenhum vídeo",
    no_encoder: "sem vídeo em {w}×{h}",
    other_tab: "este navegador já está usando uma câmera em outra aba",
    no_key_database: "este navegador não consegue guardar a chave da câmera",
    cannot_share: "este navegador não consegue compartilhar arquivos",
    http: "HTTP {status}",
    player_no_addsourcebuffer: "não foi possível carregar o vídeo (addSourceBuffer)",
    player_no_room_for_more_video: "não há espaço para mais vídeo",
    player_this_browser_cannot_play_video: "este navegador não consegue reproduzir vídeos em partes (sem Media Source)",
};
