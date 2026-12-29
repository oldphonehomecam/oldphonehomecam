//! Logging in.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Login {
    pub at_home_hint: &'static str,
    pub cant_connect: &'static str,
    pub caps_lock_is_on: &'static str,
    pub check_it_and_try_again: &'static str,
    pub code: &'static str,
    pub code_prompt: &'static str,
    pub couldnt_reach_the_home_computer: &'static str,
    pub forgot_the_password: &'static str,
    pub hide: &'static str,
    pub home_computer_failed: &'static str,
    pub logging_in: &'static str,
    pub no_owner_password_hint: &'static str,
    pub no_owner_password_yet: &'static str,
    pub no_tries_left: &'static str,
    pub one_try_left: &'static str,
    pub owner_hint: &'static str,
    pub owner_password: &'static str,
    pub set_it_now: &'static str,
    pub set_owner_here: &'static str,
    pub show: &'static str,
    pub something_went_wrong_try_again: &'static str,
    pub stays_logged_in: &'static str,
    pub that_password_didnt_work: &'static str,
    pub to_open_this_cameras_settings: &'static str,
    pub to_open_your_settings: &'static str,
    pub to_see: &'static str,
    pub to_see_this_camera: &'static str,
    pub to_see_this_camera_day: &'static str,
    pub to_see_this_video: &'static str,
    pub to_see_your_cameras: &'static str,
    pub too_many_tries: &'static str,
    pub two_tries_left: &'static str,
    pub type_the_6_digit_code: &'static str,
    pub type_the_password: &'static str,
    pub use_another_password: &'static str,
    pub wait_minutes: &'static str,
    pub wait_seconds: &'static str,
    pub wrong_code: &'static str,
    pub you_can_try_again_now: &'static str,
}
