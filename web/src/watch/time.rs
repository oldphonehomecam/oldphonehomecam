//! Times and sizes in words, in the home's timezone.

use proto::{Ms, days_from_civil};
use wasm_bindgen::JsCast;

use crate::util;

pub(super) const DAY: Ms = 86_400_000;

/// The wall clock at `ms` in the home's timezone `tz` (the browser's own if empty or unknown):
/// year, month, day, hour, minute, second.
pub(super) fn clock(ms: Ms, tz: &str) -> [i64; 6] {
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
    let mut out = [1970, 1, 1, 0, 0, 0];
    let Ok(f) = f else { return out };
    let f: js_sys::Intl::DateTimeFormat = f.unchecked_into();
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
    let [y, mo, d, h, mi, s] = clock(ms, tz);
    let day = days_from_civil(y, mo, d) * DAY;
    let offset = day + (h * 3600 + mi * 60 + s) * 1000 - (ms - ms.rem_euclid(1000));
    day - offset
}

pub(super) fn time_of(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, s] = clock(ms, tz);
    format!("{h:02}:{mi:02}:{s:02}")
}

/// `2026-12-05` (`with_time`: `2026-12-05-09-24`), for file names.
pub(super) fn stamp(ms: Ms, tz: &str, with_time: bool) -> String {
    let [y, mo, d, h, mi, _] = clock(ms, tz);
    if with_time { format!("{y}-{mo:02}-{d:02}-{h:02}-{mi:02}") } else { format!("{y}-{mo:02}-{d:02}") }
}

/// How long ago, in words: "now", "5 min ago", "3 h ago", "2 days ago".
pub(super) fn ago(ms: Ms) -> String {
    let s = (util::now_ms() - ms).max(0) / 1000;
    match s {
        0..60 => "now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..172_800 => format!("{} h ago", s / 3600),
        _ => format!("{} days ago", s / 86_400),
    }
}

/// [`ago`], or "never" (no time, or zero).
pub(super) fn ago_or_never(ms: Option<Ms>) -> String {
    ms.filter(|&t| t > 0).map_or_else(|| "never".into(), ago)
}

/// A day's recap as a file: `kitchen-cam-2026-12-10-recap.jpg`.
pub(super) fn recap_file(camera: &str, day: Ms, tz: &str, ext: &str) -> String {
    util::file_name(camera, &format!("{}-recap", stamp(day, tz, false)), ext)
}

pub(super) fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64)
}

pub(super) fn day_of(ms: Ms, tz: &str) -> String {
    let [y, mo, d, ..] = clock(ms, tz);
    let wd = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][days_from_civil(y, mo, d).rem_euclid(7) as usize];
    let mon = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(mo - 1).clamp(0, 11) as usize];
    format!("{wd} {d} {mon} {y}")
}
