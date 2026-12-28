//! The wall clock of a home's time zone, as the browser knows it.

use crate::adapters::js;
use domain::{Ms, days_from_civil};
use js_sys::Intl::DateTimeFormat;
use std::cell::RefCell;
use wasm_bindgen::JsCast;

pub(crate) const DAY: Ms = 86_400_000;

thread_local! {
    /// the last formatter made, by time zone (making one is slow, and a day's list asks often)
    static FORMAT: RefCell<Option<(String, DateTimeFormat)>> = const { RefCell::new(None) };
}

/// A formatter for the wall clock in `tz` (the browser's own if empty or unknown).
pub(crate) fn formatter(tz: &str) -> Option<DateTimeFormat> {
    if let Some(f) = FORMAT.with_borrow(|f| f.as_ref().filter(|f| f.0 == tz).map(|f| f.1.clone())) {
        return Some(f);
    }
    let o = js_sys::Object::new();
    for k in ["year", "month", "day", "hour", "minute", "second"] {
        js::set(&o, k, "numeric");
    }
    js::set(&o, "hourCycle", "h23");
    let ctor = js_sys::Reflect::get(
        &js_sys::Reflect::get(&js_sys::global(), &"Intl".into()).unwrap_or_default(),
        &"DateTimeFormat".into(),
    )
    .unwrap_or_default();
    let ctor: js_sys::Function = ctor.unchecked_into();
    let make = |o: &js_sys::Object| js_sys::Reflect::construct(&ctor, &js_sys::Array::of2(&"en-US".into(), o));
    let f = if tz.is_empty() {
        make(&o)
    } else {
        let with = js_sys::Object::assign(&js_sys::Object::new(), &o);
        js::set(&with, "timeZone", tz);
        make(&with).or_else(|_| make(&o)) // an unknown zone: the browser's
    };
    let f: DateTimeFormat = f.ok()?.unchecked_into();
    FORMAT.set(Some((tz.to_string(), f.clone())));
    Some(f)
}

/// The wall clock at `ms` in the home's timezone `tz` (the browser's own if empty or unknown):
/// year, month, day, hour, minute, second.
pub(crate) fn clock(ms: Ms, tz: &str) -> [i64; 6] {
    let mut out = [1970, 1, 1, 0, 0, 0];
    let Some(f) = formatter(tz) else { return out };
    for part in f.format_to_parts(&js_sys::Date::new(&(ms as f64).into())).iter() {
        let v: i64 = js::get(&part, "value")
            .as_string()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let i = match js::get(&part, "type").as_string().as_deref() {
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
pub(crate) fn midnight(ms: Ms, tz: &str) -> Ms {
    let c = clock(ms, tz);
    wall([c[0], c[1], c[2], 0, 0, 0]) - offset(c, ms)
}

/// `2026-12-05` (`with_time`: `2026-12-05-09-24`), for file names.
pub(crate) fn stamp(ms: Ms, tz: &str, with_time: bool) -> String {
    let [y, mo, d, h, mi, _] = clock(ms, tz);
    if with_time {
        format!("{y}-{mo:02}-{d:02}-{h:02}-{mi:02}")
    } else {
        format!("{y}-{mo:02}-{d:02}")
    }
}

/// The home's date and time with its distance from UTC: `2026-12-21T20:15:03-0300`.
pub(crate) fn iso(ms: Ms, tz: &str) -> String {
    let c = clock(ms, tz);
    let [y, mo, d, h, mi, s] = c;
    let min = offset(c, ms) / 60_000;
    let (sign, min) = (if min < 0 { '-' } else { '+' }, min.abs());
    format!(
        "{y}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}{sign}{:02}{:02}",
        min / 60,
        min % 60
    )
}

/// A [`clock`] reading as if it were UTC, ms.
pub(crate) const fn wall([y, mo, d, h, mi, s]: [i64; 6]) -> Ms {
    days_from_civil(y, mo, d) * DAY + (h * 3600 + mi * 60 + s) * 1000
}

/// How far ahead of UTC the clock that read `c` at `ms` is, ms.
pub(crate) const fn offset(c: [i64; 6], ms: Ms) -> Ms {
    wall(c) - (ms - ms.rem_euclid(1000))
}
