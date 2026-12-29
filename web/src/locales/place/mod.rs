//! Which home a camera is in.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Place {
    pub another_place: &'static str,
    pub another_place_option: &'static str,
    pub beach_house: &'static str,
    pub is_in_now: &'static str,
    pub is_it_in_another_place: &'static str,
    pub name_label: &'static str,
    pub name_needed: &'static str,
    pub no_same_place: &'static str,
    pub other_wifi: &'static str,
    pub place_line: &'static str,
    pub same_wifi_as: &'static str,
    pub saving: &'static str,
    pub stays_here: &'static str,
    pub this_camera_is_in: &'static str,
    pub where_is: &'static str,
    pub yes_another_place: &'static str,
    pub yes_in: &'static str,
}
