//! Dates in words.

use crate::adapters::home_clock::clock;
use crate::locales::{fill, w};
use domain::{Ms, days_from_civil};

/// "Sun 13 Dec 2026", for what is read later.
pub(crate) fn full_day(ms: Ms, tz: &str) -> String {
    let c = clock(ms, tz);
    day_words(c, false, true)
}

/// "Sun 13 Dec"
pub(crate) fn short_day(ms: Ms, tz: &str) -> String {
    day_words(clock(ms, tz), false, false)
}

/// The abbreviated weekday, without relying on the order or spelling of a date.
pub(crate) fn short_weekday(ms: Ms, tz: &str) -> &'static str {
    let [y, m, d, ..] = clock(ms, tz);
    w().dates.weekdays_short[weekday(y, m, d)]
}

/// A calendar date without the weekday or year.
pub(crate) fn month_day(ms: Ms, tz: &str) -> String {
    let [_, m, d, ..] = clock(ms, tz);
    fill(
        w().dates.date_month_day,
        &[("day", &d), ("month", &w().dates.months_short[month(m)])],
    )
}

pub(crate) const fn weekday(y: i64, m: i64, d: i64) -> usize {
    days_from_civil(y, m, d).rem_euclid(7) as usize
}

pub(crate) fn month(m: i64) -> usize {
    (m - 1).clamp(0, 11) as usize
}

pub(crate) fn day_words([y, m, d, ..]: [i64; 6], long: bool, year: bool) -> String {
    let (template, weekdays, months) = match (long, year) {
        (true, true) => (
            w().dates.date_long_year,
            &w().dates.weekdays_long,
            &w().dates.months_long,
        ),
        (true, false) => (w().dates.date_long, &w().dates.weekdays_long, &w().dates.months_long),
        (false, true) => (
            w().dates.date_short_year,
            &w().dates.weekdays_short,
            &w().dates.months_short,
        ),
        (false, false) => (w().dates.date_short, &w().dates.weekdays_short, &w().dates.months_short),
    };
    fill(
        template,
        &[
            ("weekday", &weekdays[weekday(y, m, d)]),
            ("day", &d),
            ("month", &months[month(m)]),
            ("year", &y),
        ],
    )
}
