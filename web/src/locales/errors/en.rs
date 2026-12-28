//! What went wrong on the way to the home, or in the browser, as the end of "Couldn't save: …".

use super::Errors;

pub const WORDS: Errors = Errors {
    unreachable: "the connection was lost",
    cancelled: "it was canceled",
    missing_piece: "part of it didn't arrive",
    no_file: "the file couldn't be made",
    no_room: "this device is full",
    no_video: "the camera gave no video",
    no_encoder: "no video at {w}×{h}",
    other_tab: "this browser already runs a camera in another tab",
    no_key_database: "this browser can't keep the camera's key",
    cannot_share: "this browser cannot share files",
    http: "HTTP {status}",
    player_no_addsourcebuffer: "no addSourceBuffer",
    player_no_room_for_more_video: "no room for more video",
    player_this_browser_cannot_play_video: "this browser cannot play video pieces (no Media Source)",
};
