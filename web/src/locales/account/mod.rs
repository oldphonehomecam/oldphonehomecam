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
    pub account_deleted: &'static str,
    pub change_password: &'static str,
    pub change_password_hint: &'static str,
    pub change_password_line: &'static str,
    pub changing: &'static str,
    pub clock_12_hour_hint: &'static str,
    pub clock_24_hour_hint: &'static str,
    pub couldnt_log_out_try_again: &'static str,
    pub current_password_needed: &'static str,
    pub delete_account_line: &'static str,
    pub delete_my_account: &'static str,
    pub deleting: &'static str,
    pub download_data_hint: &'static str,
    pub download_my_data: &'static str,
    pub downloading: &'static str,
    pub erase: &'static str,
    pub erase_with_plan: &'static str,
    pub log_out: &'static str,
    pub log_out_hint: &'static str,
    pub log_out_hint_home: &'static str,
    pub log_out_other_devices: &'static str,
    pub log_out_others_hint: &'static str,
    pub logging_out: &'static str,
    pub new_password: &'static str,
    pub no_others_logged_in: &'static str,
    pub others_logged_out: &'static str,
    pub owner: &'static str,
    pub password_changed: &'static str,
    pub password_changed_short: &'static str,
    pub password_now: &'static str,
    pub privacy_policy: &'static str,
    pub show_passwords: &'static str,
    pub space: &'static str,
    pub terms: &'static str,
    pub use_10_characters_or_more: &'static str,
    pub used: &'static str,
    pub used_of_limit: &'static str,
    pub watched_from_outside_this_month: &'static str,
    pub wrong_current_password: &'static str,
    pub cancel_your_subscription_too: &'static str,
}
