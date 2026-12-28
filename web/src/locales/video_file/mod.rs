//! Saving, sharing and deleting a video.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct VideoFile {
    pub delete_failed: &'static str,
    pub delete_this_video_everywhere_it: &'static str,
    pub delete_video: &'static str,
    pub deleted_the_video: &'static str,
    pub deleting: &'static str,
    pub getting_the_video_ready: &'static str,
    pub getting_the_video_ready_0: &'static str,
    pub look_in_your_downloads: &'static str,
    pub make_file_sentence: &'static str,
    pub preparing: &'static str,
    pub ready_tap_share_now: &'static str,
    pub recap_share_title: &'static str,
    pub save_failed: &'static str,
    pub save_video: &'static str,
    pub saving: &'static str,
    pub share: &'static str,
    pub share_failed: &'static str,
    pub share_now: &'static str,
    pub share_title: &'static str,
    pub share_video: &'static str,
    pub the_file_couldnt_be_made: &'static str,
    pub the_film_is_in_your: &'static str,
    pub the_picture_is_in_your: &'static str,
    pub the_video_is_ready_to: &'static str,
    pub you_can_save_it_when: &'static str,
}
