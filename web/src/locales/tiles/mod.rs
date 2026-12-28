//! The cameras on the first page, and one that asks to join.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Tiles {
    pub home_offline: &'static str,
    pub home_offline_heading: &'static str,
    pub joining: &'static str,
    pub joining_heading: &'static str,
    pub never_connected: &'static str,
    pub never_connected_heading: &'static str,
    pub offline_since: &'static str,
    pub offline_since_heading: &'static str,
    pub put_away: &'static str,
    pub put_away_heading: &'static str,
    pub camera_wants_to_join: &'static str,
    pub wants_to_join_heading: &'static str,
    pub add_it: &'static str,
    pub added: &'static str,
    pub adding: &'static str,
    pub join_prompt: &'static str,
    pub joining_2: &'static str,
    pub keep_it_waiting: &'static str,
    pub live_joining: &'static str,
    pub live_never: &'static str,
    pub live_offline: &'static str,
    pub live_plain: &'static str,
    pub live_recording: &'static str,
    pub more_after_it: &'static str,
    pub no_picture_today: &'static str,
    pub no_picture_until: &'static str,
    pub not_mine: &'static str,
    pub offline: &'static str,
    pub recording: &'static str,
    pub that_didnt_work_try_again: &'static str,
    pub the_picture_didnt_load: &'static str,
    pub this_account_cant_add_cameras: &'static str,
    pub turn_away: &'static str,
    pub turn_away_to_ask_again: &'static str,
    pub turned_away: &'static str,
    pub turning_away: &'static str,
    pub tile_wants_to_join: &'static str,
    pub you_can_add_it_at: &'static str,
    pub you_can_add_it_when: &'static str,
    pub you_can_add_it_when_2: &'static str,
}
