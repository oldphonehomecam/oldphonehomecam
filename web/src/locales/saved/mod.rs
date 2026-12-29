//! What a saved file says about itself.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Saved {
    pub camera_count: &'static str,
    pub camera_recap_text: &'static str,
    pub recap_of: &'static str,
    pub recap_text: &'static str,
    pub recording_text: &'static str,
    pub recording_title: &'static str,
}
