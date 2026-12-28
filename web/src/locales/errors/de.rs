//! What went wrong on the way to the home.

use super::Errors;

pub const WORDS: Errors = Errors {
    client_refused: "abgelehnt",
    client_the_piece_did_not_arrive: "ein Teil ist nicht angekommen",
    client_the_store_did_not_answer: "der Speicher hat nicht geantwortet",
    connection_lost: "Die Verbindung wurde unterbrochen",
    home_offline: "Das Zuhause ist offline",
    owner_ended: "Deine Besitzeranmeldung ist abgelaufen; melde dich erneut an",
    sentence: "{error}.",
    key_indexeddb_request_failed: "Zugriff auf Browserdaten fehlgeschlagen (IndexedDB)",
    key_this_browser_has_no_indexeddb: "dieser Browser unterstützt kein IndexedDB",
    net_the_server_refused_the_connection: "der Server hat die Verbindung abgelehnt (melde dich erneut an)",
    player_context_error: "Der Browser kann das Video nicht laden (kein addSourceBuffer).",
    player_no_addsourcebuffer: "Video kann nicht geladen werden (addSourceBuffer)",
    player_no_room_for_more_video: "kein Platz mehr für weiteres Video",
    player_this_browser_cannot_play_video: "dieser Browser kann keine Videoteile abspielen (kein Media Source)",
    util_http: "HTTP {status}",
    util_this_browser_cannot_share_files: "dieser Browser kann keine Dateien teilen",
    util_unexpected_value: "unerwarteter Wert {v}",
};
