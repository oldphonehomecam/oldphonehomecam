//! Adding a ready-made Wi-Fi camera.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Wifi {
    pub add_camera: &'static str,
    pub add_cameras: &'static str,
    pub added: &'static str,
    pub added_already: &'static str,
    pub added_many_hint: &'static str,
    pub added_one_hint: &'static str,
    pub adding: &'static str,
    pub address_hint: &'static str,
    pub back: &'static str,
    pub camera: &'static str,
    pub camera_address: &'static str,
    pub camera_name: &'static str,
    pub change_its_login: &'static str,
    pub checking: &'static str,
    pub connect: &'static str,
    pub connecting: &'static str,
    pub couldnt_add: &'static str,
    pub couldnt_connect: &'static str,
    pub couldnt_look_for_them: &'static str,
    pub couldnt_save: &'static str,
    pub done: &'static str,
    pub error: &'static str,
    pub give_the_camera_a_name: &'static str,
    pub login_hint: &'static str,
    pub login_refused: &'static str,
    pub look_again: &'static str,
    pub looking_for_cameras: &'static str,
    pub name_hint: &'static str,
    pub next: &'static str,
    pub no_video: &'static str,
    pub none_answered: &'static str,
    pub nothing_answers: &'static str,
    pub record_it: &'static str,
    pub recorded_at: &'static str,
    pub saved: &'static str,
    pub show_password: &'static str,
    pub this_is_what_it_sees: &'static str,
    pub type_the_cameras_address: &'static str,
    pub account_name: &'static str,
    pub what_the_camera_sees_now: &'static str,
    pub which_ones_to_record: &'static str,
    pub wi_fi_camera: &'static str,
    pub wi_fi_cameras_at_home: &'static str,
}
