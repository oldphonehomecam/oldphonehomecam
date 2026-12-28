//! What went wrong on the way to the home.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Errors {
    pub client_refused: &'static str,
    pub client_the_piece_did_not_arrive: &'static str,
    pub client_the_store_did_not_answer: &'static str,
    pub connection_lost: &'static str,
    pub home_offline: &'static str,
    pub owner_ended: &'static str,
    pub sentence: &'static str,
    pub key_indexeddb_request_failed: &'static str,
    pub key_this_browser_has_no_indexeddb: &'static str,
    pub net_the_server_refused_the_connection: &'static str,
    pub player_context_error: &'static str,
    pub player_no_addsourcebuffer: &'static str,
    pub player_no_room_for_more_video: &'static str,
    pub player_this_browser_cannot_play_video: &'static str,
    pub util_http: &'static str,
    pub util_this_browser_cannot_share_files: &'static str,
    pub util_unexpected_value: &'static str,
}
