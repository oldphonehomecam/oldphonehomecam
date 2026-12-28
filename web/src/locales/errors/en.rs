//! What went wrong on the way to the home.

use super::Errors;

pub const WORDS: Errors = Errors {
    client_refused: "refused",
    client_the_piece_did_not_arrive: "the piece did not arrive",
    client_the_store_did_not_answer: "the store did not answer",
    connection_lost: "The connection was lost",
    home_offline: "The home is offline",
    owner_ended: "Your owner login has ended; log in again",
    sentence: "{error}.",
    key_indexeddb_request_failed: "IndexedDB request failed",
    key_this_browser_has_no_indexeddb: "this browser has no IndexedDB",
    net_the_server_refused_the_connection: "the server refused the connection (log in again?)",
    player_context_error: "No addSourceBuffer.",
    player_no_addsourcebuffer: "no addSourceBuffer",
    player_no_room_for_more_video: "no room for more video",
    player_this_browser_cannot_play_video: "this browser cannot play video pieces (no Media Source)",
    util_http: "HTTP {status}",
    util_this_browser_cannot_share_files: "this browser cannot share files",
    util_unexpected_value: "unexpected value {v}",
};
