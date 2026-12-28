//! What went wrong on the way to the home, or in the browser, as the end of "Couldn't save: …".

use super::Errors;

pub const WORDS: Errors = Errors {
    unreachable: "die Verbindung wurde unterbrochen",
    cancelled: "es wurde abgebrochen",
    missing_piece: "ein Teil ist nicht angekommen",
    no_file: "die Datei konnte nicht erstellt werden",
    no_room: "dieses Gerät ist voll",
    no_video: "die Kamera hat kein Video geliefert",
    no_encoder: "kein Video in {w}×{h}",
    other_tab: "dieser Browser nutzt bereits in einem anderen Tab eine Kamera",
    no_key_database: "dieser Browser kann den Schlüssel der Kamera nicht speichern",
    cannot_share: "dieser Browser kann keine Dateien teilen",
    http: "HTTP {status}",
    player_no_addsourcebuffer: "Video kann nicht geladen werden (addSourceBuffer)",
    player_no_room_for_more_video: "kein Platz mehr für weiteres Video",
    player_this_browser_cannot_play_video: "dieser Browser kann keine Videoteile abspielen (kein Media Source)",
};
