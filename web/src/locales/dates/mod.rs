//! Dates, times, numbers and units.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Dates {
    pub date_at_time: &'static str,
    pub date_long: &'static str,
    pub date_long_year: &'static str,
    pub date_month_day: &'static str,
    pub date_short: &'static str,
    pub date_short_year: &'static str,
    pub date_today: &'static str,
    pub date_today_inline: &'static str,
    pub date_yesterday: &'static str,
    pub date_yesterday_inline: &'static str,
    pub decimal_sep: &'static str,
    pub duration_pair: &'static str,
    pub hours_one: &'static str,
    pub hours_other: &'static str,
    pub hours_short: &'static str,
    pub hours_zero: &'static str,
    pub minutes_one: &'static str,
    pub minutes_other: &'static str,
    pub minutes_short: &'static str,
    pub minutes_zero: &'static str,
    pub months_long: [&'static str; 12],
    pub months_short: [&'static str; 12],
    pub seconds_one: &'static str,
    pub seconds_other: &'static str,
    pub seconds_short: &'static str,
    pub seconds_zero: &'static str,
    pub size_gb: &'static str,
    pub thousands_sep: &'static str,
    pub time_hours_ago: &'static str,
    pub time_just_now: &'static str,
    pub time_minutes_ago: &'static str,
    pub weekdays_long: [&'static str; 7],
    pub weekdays_short: [&'static str; 7],
}
