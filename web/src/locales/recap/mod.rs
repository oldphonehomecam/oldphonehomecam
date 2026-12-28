//! The day recap.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Recap {
    pub filename_recap: &'static str,
    pub all_cameras: &'static str,
    pub all_day: &'static str,
    pub camera_off_time: &'static str,
    pub close_the_film: &'static str,
    pub day_seconds_one: &'static str,
    pub day_seconds_other: &'static str,
    pub from_: &'static str,
    pub from_the_day: &'static str,
    pub getting_the_film: &'static str,
    pub it_couldnt_be_shared_save: &'static str,
    pub look_in_your_downloads: &'static str,
    pub moment_label: &'static str,
    pub off_for_a_while: &'static str,
    pub play: &'static str,
    pub ready_tap_share_now: &'static str,
    pub share: &'static str,
    pub share_now: &'static str,
    pub share_title: &'static str,
    pub the_days_film: &'static str,
    pub the_file_couldnt_be_made: &'static str,
    pub the_film_didnt_come_try: &'static str,
    pub time_span: &'static str,
    pub until: &'static str,
    pub was_off: &'static str,
    pub was_off_all_day: &'static str,
    pub when: &'static str,
    pub when_2: &'static str,
    pub yesterday: &'static str,
    pub yesterday_seconds_one: &'static str,
    pub yesterday_seconds_other: &'static str,
    pub your_cameras: &'static str,
}
