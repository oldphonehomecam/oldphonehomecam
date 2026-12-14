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
            format!("{}, {:02}:{:02}", day_words(c), c[3], c[4])
        }
    }
}

/// The clock time: "14:02".
pub(super) fn hm(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, _] = clock(ms, tz);
    format!("{h:02}:{mi:02}")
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

/// "Sun 13 Dec 2026"
pub(super) fn day_of(ms: Ms, tz: &str) -> String {
    let c = clock(ms, tz);
    format!("{} {}", day_words(c), c[0])
}
