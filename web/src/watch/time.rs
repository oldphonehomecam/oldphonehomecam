//! Times and sizes in words, in the home's timezone.

use crate::locales::{fill, w};

use std::cell::RefCell;

use domain::{Ms, clock_hour, days_from_civil, half, hour_words, time_words};
use js_sys::Intl::DateTimeFormat;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::util;

pub(super) const DAY: Ms = 86_400_000;

thread_local! {
    /// the last formatter made, by time zone (making one is slow, and a day's list asks often)
    static FORMAT: RefCell<Option<(String, DateTimeFormat)>> = const { RefCell::new(None) };
    /// times as "2:05 PM", not "14:05"
    static HOUR12: ArcRwSignal<bool> = ArcRwSignal::new(false);
}

/// Write times on this clock from now on: what shows one changes with it.
pub(super) fn use_clock(hour12: bool) {
    HOUR12.with(|s| {
        if s.get_untracked() != hour12 {
            s.set(hour12);
        }
    });
}

/// The clock times are written on. Followed where that's possible: many are written only once.
fn hour12() -> bool {
    HOUR12.with(|s| if leptos::reactive::graph::Observer::get().is_some() { s.get() } else { s.get_untracked() })
}

/// "14:05", "2:05 PM"
fn words(h: i64, mi: i64) -> String {
    time_words(h as u32, mi as u32, hour12())
}

/// An hour of the day: "14:00", "2 PM".
pub(super) fn hour_label(h: usize) -> String {
    hour_words(h as u32, hour12())
}

/// Under the hours of a day: "00", "12 AM".
pub(super) fn hour_short(h: usize) -> String {
    if hour12() { hour_label(h) } else { format!("{h:02}") }
}

/// A formatter for the wall clock in `tz` (the browser's own if empty or unknown).
fn format(tz: &str) -> Option<DateTimeFormat> {
    if let Some(f) = FORMAT.with_borrow(|f| f.as_ref().filter(|f| f.0 == tz).map(|f| f.1.clone())) {
        return Some(f);
    }
    let o = js_sys::Object::new();
    for k in ["year", "month", "day", "hour", "minute", "second"] {
        util::set(&o, k, "numeric");
    }
    util::set(&o, "hourCycle", "h23");
    let ctor = js_sys::Reflect::get(&js_sys::Reflect::get(&js_sys::global(), &"Intl".into()).unwrap_or_default(), &"DateTimeFormat".into()).unwrap_or_default();
    let ctor: js_sys::Function = ctor.unchecked_into();
    let make = |o: &js_sys::Object| js_sys::Reflect::construct(&ctor, &js_sys::Array::of2(&"en-US".into(), o));
    let f = if tz.is_empty() {
        make(&o)
    } else {
        let with = js_sys::Object::assign(&js_sys::Object::new(), &o);
        util::set(&with, "timeZone", tz);
        make(&with).or_else(|_| make(&o)) // an unknown zone: the browser's
    };
    let f: DateTimeFormat = f.ok()?.unchecked_into();
    FORMAT.set(Some((tz.to_string(), f.clone())));
    Some(f)
}

/// The wall clock at `ms` in the home's timezone `tz` (the browser's own if empty or unknown):
/// year, month, day, hour, minute, second.
pub(super) fn clock(ms: Ms, tz: &str) -> [i64; 6] {
    let mut out = [1970, 1, 1, 0, 0, 0];
    let Some(f) = format(tz) else { return out };
    for part in f.format_to_parts(&js_sys::Date::new(&(ms as f64).into())).iter() {
        let v: i64 = util::get(&part, "value").as_string().and_then(|v| v.parse().ok()).unwrap_or(0);
        let i = match util::get(&part, "type").as_string().as_deref() {
            Some("year") => 0,
            Some("month") => 1,
            Some("day") => 2,
            Some("hour") => 3,
            Some("minute") => 4,
            Some("second") => 5,
            _ => continue,
        };
        out[i] = v;
    }
    out
}

/// Midnight (in the home's timezone) of the day containing `ms`.
pub(super) fn midnight(ms: Ms, tz: &str) -> Ms {
    let c = clock(ms, tz);
    wall([c[0], c[1], c[2], 0, 0, 0]) - offset(c, ms)
}

/// `2026-12-05` (`with_time`: `2026-12-05-09-24`), for file names.
pub(super) fn stamp(ms: Ms, tz: &str, with_time: bool) -> String {
    let [y, mo, d, h, mi, _] = clock(ms, tz);
    if with_time { format!("{y}-{mo:02}-{d:02}-{h:02}-{mi:02}") } else { format!("{y}-{mo:02}-{d:02}") }
}

/// How long ago, in words: "just now", "5 min ago", "3 h ago"; older than a day, the day and
/// time ("Sat 12 Dec, 14:02"). A time in the future (clocks differ) is "just now".
pub(super) fn ago(ms: Ms, tz: &str) -> String {
    let s = (util::now_ms() - ms).max(0) / 1000;
    match s {
        0..60 => w().dates.time_just_now.into(),
        60..3600 => fill(w().dates.time_minutes_ago, &[("n", &(s / 60))]),
        3600..86_400 => fill(w().dates.time_hours_ago, &[("n", &(s / 3600))]),
        _ => {
            let c = clock(ms, tz);
            fill(w().dates.date_at_time, &[("date", &day_words(c, false, false)), ("time", &words(c[3], c[4]))])
        }
    }
}

/// The clock time: "14:02", "2:02 PM".
pub(super) fn hm(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, _] = clock(ms, tz);
    words(h, mi)
}

/// The clock time with its seconds: "14:02:31", "2:02:31 PM".
pub(super) fn hms(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, s] = clock(ms, tz);
    if hour12() { format!("{}:{mi:02}:{s:02}\u{a0}{}", clock_hour(h as u32), half(h as u32)) } else { format!("{h:02}:{mi:02}:{s:02}") }
}

/// "Sun 13 Dec 2026", for what is read later.
pub(super) fn full_day(ms: Ms, tz: &str) -> String {
    let c = clock(ms, tz);
    day_words(c, false, true)
}

/// The home's date and time with its distance from UTC: `2026-12-21T20:15:03-0300`.
pub(super) fn iso(ms: Ms, tz: &str) -> String {
    let c = clock(ms, tz);
    let [y, mo, d, h, mi, s] = c;
    let min = offset(c, ms) / 60_000;
    let (sign, min) = (if min < 0 { '-' } else { '+' }, min.abs());
    format!("{y}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}{sign}{:02}{:02}", min / 60, min % 60)
}

/// A [`clock`] reading as if it were UTC, ms.
const fn wall([y, mo, d, h, mi, s]: [i64; 6]) -> Ms {
    days_from_civil(y, mo, d) * DAY + (h * 3600 + mi * 60 + s) * 1000
}

/// How far ahead of UTC the clock that read `c` at `ms` is, ms.
const fn offset(c: [i64; 6], ms: Ms) -> Ms {
    wall(c) - (ms - ms.rem_euclid(1000))
}

/// A day's recap as a file: `kitchen-camera-2026-12-10-recap.jpg`.
pub(super) fn recap_file(camera: &str, day: Ms, tz: &str, ext: &str) -> String {
    util::file_name(camera, &fill(w().recap.filename_recap, &[("date", &stamp(day, tz, false))]), ext)
}

/// "1,234.5 GB"
pub(super) fn gb(bytes: u64) -> String {
    let tenths = (bytes as f64 / f64::from(1u32 << 30) * 10.0).round() as u64;
    let whole = crate::locales::whole(tenths / 10);
    fill(w().dates.size_gb, &[("whole", &whole), ("decimal", &(tenths % 10))])
}

/// "Sun 13 Dec"
pub(super) fn short_day(ms: Ms, tz: &str) -> String {
    day_words(clock(ms, tz), false, false)
}

/// The abbreviated weekday, without relying on the order or spelling of a date.
pub(super) fn short_weekday(ms: Ms, tz: &str) -> &'static str {
    let [y, m, d, ..] = clock(ms, tz);
    w().dates.weekdays_short[weekday(y, m, d)]
}

/// A calendar date without the weekday or year.
pub(super) fn month_day(ms: Ms, tz: &str) -> String {
    let [_, m, d, ..] = clock(ms, tz);
    fill(w().dates.date_month_day, &[("day", &d), ("month", &w().dates.months_short[month(m)])])
}

const fn weekday(y: i64, m: i64, d: i64) -> usize {
    days_from_civil(y, m, d).rem_euclid(7) as usize
}

fn month(m: i64) -> usize {
    (m - 1).clamp(0, 11) as usize
}

fn day_words([y, m, d, ..]: [i64; 6], long: bool, year: bool) -> String {
    let (template, weekdays, months) = match (long, year) {
        (true, true) => (w().dates.date_long_year, &w().dates.weekdays_long, &w().dates.months_long),
        (true, false) => (w().dates.date_long, &w().dates.weekdays_long, &w().dates.months_long),
        (false, true) => (w().dates.date_short_year, &w().dates.weekdays_short, &w().dates.months_short),
        (false, false) => (w().dates.date_short, &w().dates.weekdays_short, &w().dates.months_short),
    };
    fill(template, &[("weekday", &weekdays[weekday(y, m, d)]), ("day", &d), ("month", &months[month(m)]), ("year", &y)])
}

pub(super) enum RelativeDay {
    Today,
    Yesterday,
    Earlier,
}

pub(super) fn relative_day(day: Ms, tz: &str, now: Ms) -> RelativeDay {
    let today = midnight(now, tz);
    if day >= today {
        RelativeDay::Today
    } else if day >= midnight(today - DAY / 2, tz) {
        RelativeDay::Yesterday
    } else {
        RelativeDay::Earlier
    }
}

/// A title uses long weekday and month names. Login copy uses its own relative-day forms.
pub(super) fn day_title(day: Ms, tz: &str, now: Ms, in_sentence: bool) -> String {
    match relative_day(day, tz, now) {
        RelativeDay::Today => if in_sentence { w().dates.date_today_inline } else { w().dates.date_today }.into(),
        RelativeDay::Yesterday => if in_sentence { w().dates.date_yesterday_inline } else { w().dates.date_yesterday }.into(),
        RelativeDay::Earlier => {
            let c = clock(day, tz);
            day_words(c, true, c[0] != clock(now, tz)[0])
        }
    }
}

/// "Today", "Yesterday", "Sat 12 Dec", "Fri 12 Dec 2025" (the year when not this one).
pub(super) fn day_label(day: Ms, tz: &str, now: Ms, dated: bool) -> String {
    if !dated {
        match relative_day(day, tz, now) {
            RelativeDay::Today => return w().dates.date_today.into(),
            RelativeDay::Yesterday => return w().dates.date_yesterday.into(),
            RelativeDay::Earlier => {}
        }
    }
    let c = clock(day, tz);
    day_words(c, false, c[0] != clock(now, tz)[0])
}

/// A length: "7 s", "2 min 10 s", "1 h 12 min" (`long`: "7 seconds", "2 minutes 10 seconds").
pub(super) fn length(s: i64, long: bool) -> String {
    let unit = |n, short, zero, one, other| {
        let template = if !long {
            short
        } else if n == 0 {
            zero
        } else if crate::locales::lang().one(n) {
            one
        } else {
            other
        };
        fill(template, &[("n", &n)])
    };
    let seconds = |n| unit(n, w().dates.seconds_short, w().dates.seconds_zero, w().dates.seconds_one, w().dates.seconds_other);
    let minutes = |n| unit(n, w().dates.minutes_short, w().dates.minutes_zero, w().dates.minutes_one, w().dates.minutes_other);
    let pair = |a: String, b: String| fill(w().dates.duration_pair, &[("first", &a), ("last", &b)]);
    match s {
        ..60 => seconds(s),
        60..3600 if s % 60 == 0 => minutes(s / 60),
        60..3600 => pair(minutes(s / 60), seconds(s % 60)),
        _ => pair(unit(s / 3600, w().dates.hours_short, w().dates.hours_zero, w().dates.hours_one, w().dates.hours_other), minutes(s / 60 % 60)),
    }
}
