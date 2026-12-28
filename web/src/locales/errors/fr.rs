//! What went wrong on the way to the home, or in the browser, as the end of "Couldn't save: …".

use super::Errors;

pub const WORDS: Errors = Errors {
    unreachable: "la connexion a été perdue",
    cancelled: "l’opération a été annulée",
    missing_piece: "une partie n’a pas été reçue",
    no_file: "impossible de créer le fichier",
    no_room: "cet appareil est plein",
    no_video: "la caméra n’a envoyé aucune vidéo",
    no_encoder: "pas de vidéo en {w}×{h}",
    other_tab: "ce navigateur utilise déjà une caméra dans un autre onglet",
    no_key_database: "ce navigateur ne peut pas garder la clé de la caméra",
    cannot_share: "ce navigateur ne peut pas partager de fichiers",
    http: "HTTP {status}",
    player_no_addsourcebuffer: "chargement de la vidéo impossible (addSourceBuffer)",
    player_no_room_for_more_video: "plus de place pour la vidéo",
    player_this_browser_cannot_play_video: "ce navigateur ne peut pas lire les vidéos en plusieurs parties (Media Source)",
};
