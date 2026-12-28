//! The account's settings.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Account {
    pub account_12_hour_clock: &'static str,
    pub account_12_hour_clock_off: &'static str,
    pub account_12_hour_clock_on: &'static str,
    pub change_password: &'static str,
    pub changing: &'static str,
    pub couldnt_log_out_try_again: &'static str,
    pub delete_my_account: &'static str,
    pub deleting: &'static str,
    pub download_my_data: &'static str,
    pub downloading: &'static str,
    pub erase: &'static str,
    pub erase_with_plan: &'static str,
    pub every_other_device_is_logged: &'static str,
    pub every_other_device_is_logged_2: &'static str,
    pub for_this_account_and_for: &'static str,
    pub log_out: &'static str,
    pub log_out_other_devices: &'static str,
    pub logging_out: &'static str,
    pub new_password: &'static str,
    pub no_other_device_was_logged: &'static str,
    pub of: &'static str,
    pub of_the_owners_things_on: &'static str,
    pub of_this_device: &'static str,
    pub owner: &'static str,
    pub password_changed: &'static str,
    pub password_changed_2: &'static str,
    pub password_now: &'static str,
    pub phones_and_browsers_where_this: &'static str,
    pub privacy_policy: &'static str,
    pub show_passwords: &'static str,
    pub space: &'static str,
    pub terms: &'static str,
    pub that_isnt_the_password_you: &'static str,
    pub times_show_as_14_05: &'static str,
    pub times_show_as_2_05: &'static str,
    pub type_the_password_you_use: &'static str,
    pub use_10_characters_or_more: &'static str,
    pub used: &'static str,
    pub watched_from_outside_this_month: &'static str,
    pub with_every_camera_and_video: &'static str,
    pub your_account_plan_usage_and: &'static str,
    pub your_homes_videos_and_account: &'static str,
    pub cancel_your_subscription_too: &'static str,
}
