//! Times and sizes in words, in the home's timezone.

use std::cell::RefCell;

use js_sys::Intl::DateTimeFormat;
use leptos::prelude::*;
use proto::{Ms, clock_hour, days_from_civil, half, hour_words, time_words};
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

/// A whole hour on a chart, where there's little room: "18:00", "6 PM".
pub(super) fn tick(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, _] = clock(ms, tz);
    if mi == 0 { hour_label(h as usize) } else { words(h, mi) }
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
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..86_400 => format!("{} h ago", s / 3600),
        _ => {
            let c = clock(ms, tz);
            format!("{}, {}", day_words(c), words(c[3], c[4]))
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
    format!("{} {}", day_words(c), c[0])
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

/// A day's recap as a file: `kitchen-cam-2026-12-10-recap.jpg`.
pub(super) fn recap_file(camera: &str, day: Ms, tz: &str, ext: &str) -> String {
    util::file_name(camera, &format!("{}-recap", stamp(day, tz, false)), ext)
}

/// "1,234.5 GB"
pub(super) fn gb(bytes: u64) -> String {
    let tenths = (bytes as f64 / f64::from(1u32 << 30) * 10.0).round() as u64;
    let mut whole = (tenths / 10).to_string();
    let mut i = whole.len();
    while i > 3 {
        i -= 3;
        whole.insert(i, ',');
    }
    format!("{whole}.{} GB", tenths % 10)
}

/// "Sun 13 Dec"
pub(super) fn short_day(ms: Ms, tz: &str) -> String {
    day_words(clock(ms, tz))
}

/// "Sun 13 Dec", from a [`clock`] reading.
fn day_words([y, mo, d, ..]: [i64; 6]) -> String {
    let wd = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][days_from_civil(y, mo, d).rem_euclid(7) as usize];
    let mon = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(mo - 1).clamp(0, 11) as usize];
    format!("{wd} {d} {mon}")
}

/// "Today", "Yesterday", "Sat 12 Dec", "Fri 12 Dec 2025" (the year when not this one); with
/// `dated`, always the date ("Sat 12 Dec"), for sentences.
pub(super) fn day_label(day: Ms, tz: &str, now: Ms, dated: bool) -> String {
    let today = midnight(now, tz);
    if !dated && day >= today {
        return "Today".into();
    }
    if !dated && day >= midnight(today - DAY / 2, tz) {
        return "Yesterday".into();
    }
    let c = clock(day, tz);
    if c[0] == clock(now, tz)[0] { day_words(c) } else { full_day(day, tz) }
}

/// A length: "7 s", "2 min 10 s", "1 h 12 min" (`long`: "7 seconds", "2 minutes 10 seconds").
pub(super) fn length(s: i64, long: bool) -> String {
    let unit = |n: i64, short: &str, word: &str| if long { format!("{n} {word}{}", if n == 1 { "" } else { "s" }) } else { format!("{n}\u{a0}{short}") };
    match s {
        ..60 => unit(s, "s", "second"),
        60..3600 => {
            let m = unit(s / 60, "min", "minute");
            if s % 60 == 0 { m } else { format!("{m} {}", unit(s % 60, "s", "second")) }
        }
        _ => format!("{} {}", unit(s / 3600, "h", "hour"), unit(s / 60 % 60, "min", "minute")),
    }
}
