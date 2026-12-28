//! The page's frame: titles, the way back, unsaved changes.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Page {
    pub home_wi_fi: &'static str,
    pub leave_without_saving: &'static str,
    pub stay: &'static str,
    pub unsaved_changes: &'static str,
    pub your_changes_in_video_kept: &'static str,
    pub owner_log_in: &'static str,
    pub route_not_found: &'static str,
    pub title_camera_settings: &'static str,
    pub title_camera: &'static str,
    pub title_camera_on: &'static str,
    pub title_home: &'static str,
    pub title_login: &'static str,
    pub title_recap: &'static str,
    pub title_settings: &'static str,
}
