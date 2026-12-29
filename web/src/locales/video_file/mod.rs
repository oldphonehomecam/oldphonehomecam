//! Saving, sharing and deleting a video.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct VideoFile {
    pub delete_failed: &'static str,
    pub delete_question: &'static str,
    pub delete_video: &'static str,
    pub deleted_the_video: &'static str,
    pub deleting: &'static str,
    pub film_saved: &'static str,
    pub getting_the_video_ready: &'static str,
    pub getting_the_video_ready_start: &'static str,
    pub look_in_your_downloads: &'static str,
    pub picture_saved: &'static str,
    pub preparing: &'static str,
    pub ready_tap_share_now: &'static str,
    pub ready_to_share: &'static str,
    pub recap_share_title: &'static str,
    pub save_after_recording: &'static str,
    pub save_failed: &'static str,
    pub save_video: &'static str,
    pub saving: &'static str,
    pub share: &'static str,
    pub share_failed: &'static str,
    pub share_now: &'static str,
    pub share_title: &'static str,
    pub share_video: &'static str,
}
