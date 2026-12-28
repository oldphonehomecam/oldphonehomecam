//! What a saved file says about itself.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Saved {
    pub camera_count: &'static str,
    pub filmed_by_at_movement_from: &'static str,
    pub recap_of: &'static str,
    pub recording_title: &'static str,
    pub the_day_at_cameras: &'static str,
    pub the_day_at_filmed_by: &'static str,
}
