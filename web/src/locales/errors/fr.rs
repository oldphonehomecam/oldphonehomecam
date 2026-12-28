//! What went wrong on the way to the home.

use super::Errors;

pub const WORDS: Errors = Errors {
    client_refused: "refusé",
    client_the_piece_did_not_arrive: "une partie n’a pas été reçue",
    client_the_store_did_not_answer: "le lieu de stockage ne répond pas",
    connection_lost: "Connexion perdue",
    home_offline: "La maison est hors ligne",
    owner_ended: "Votre session propriétaire a expiré\u{a0}; reconnectez-vous",
    sentence: "{error}.",
    key_indexeddb_request_failed: "Les données du navigateur sont inaccessibles (IndexedDB)",
    key_this_browser_has_no_indexeddb: "ce navigateur ne prend pas en charge IndexedDB",
    net_the_server_refused_the_connection: "le serveur a refusé la connexion (reconnectez-vous)",
    player_context_error: "Le navigateur ne peut pas charger la vidéo (addSourceBuffer).",
    player_no_addsourcebuffer: "chargement de la vidéo impossible (addSourceBuffer)",
    player_no_room_for_more_video: "plus de place pour la vidéo",
    player_this_browser_cannot_play_video: "ce navigateur ne peut pas lire les vidéos en plusieurs parties (Media Source)",
    util_http: "HTTP {status}",
    util_this_browser_cannot_share_files: "ce navigateur ne peut pas partager de fichiers",
    util_unexpected_value: "valeur inattendue {v}",
};
