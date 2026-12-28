//! What went wrong on the way to the home, or in the browser, as the end of "Couldn't save: …".

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Errors {
    pub unreachable: &'static str,
    pub cancelled: &'static str,
    pub missing_piece: &'static str,
    pub no_file: &'static str,
    pub no_room: &'static str,
    pub no_video: &'static str,
    pub no_encoder: &'static str,
    pub other_tab: &'static str,
    pub no_key_database: &'static str,
    pub cannot_share: &'static str,
    pub http: &'static str,
    pub player_no_addsourcebuffer: &'static str,
    pub player_no_room_for_more_video: &'static str,
    pub player_this_browser_cannot_play_video: &'static str,
}
