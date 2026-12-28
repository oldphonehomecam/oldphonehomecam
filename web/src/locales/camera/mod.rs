//! The camera's engine.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Camera {
    pub no_2d_context: &'static str,
    pub resolution_error: &'static str,
    pub the_browser_dropped_the_camera: &'static str,
    pub stopped_no_video: &'static str,
    pub stopped_in_another_tab: &'static str,
    pub this_device_couldnt_prove_it: &'static str,
}
