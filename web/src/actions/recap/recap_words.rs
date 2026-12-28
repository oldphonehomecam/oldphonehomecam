//! A day summed up, in words: the film's length, and who was off when.

use crate::actions::wording::lists::and;
use crate::actions::wording::times::hm;
use crate::locales::{fill, w};
use domain::{CameraRecap, DayRecap, Ms};

pub(crate) fn film_seconds(n: u32, one: &str, other: &str) -> String {
    fill(
        if crate::locales::lang().one(i64::from(n)) {
            one
        } else {
            other
        },
        &[("n", &n)],
    )
}

/// "02:10–05:40", "since 22:00", "all day".
pub(crate) fn span_words(g: [Ms; 2], r: &DayRecap, tz: &str) -> String {
    match (g[0] <= r.start + 60_000, g[1] >= r.end - 60_000) {
        (true, true) => w().recap.all_day.into(),
        (false, true) => fill(w().recap.from_, &[("time", &hm(g[0], tz))]),
        (true, false) => fill(w().recap.until, &[("time", &hm(g[1], tz))]),
        (false, false) => fill(w().recap.time_span, &[("start", &hm(g[0], tz)), ("end", &hm(g[1], tz))]),
    }
}

/// No footage from the camera all day.
pub(crate) fn off_all_day(c: &CameraRecap, r: &DayRecap) -> bool {
    c.videos == 0
        && c.gaps
            .iter()
            .any(|g| g[0] <= r.start + 60_000 && g[1] >= r.end - 60_000)
}

/// How long a camera was off that day, ms.
pub(crate) fn off_ms(c: &CameraRecap) -> Ms {
    c.gaps.iter().map(|g| g[1] - g[0]).sum()
}

/// "Bedroom was off 02:10–05:40.", "Kitchen was off all day."
pub(crate) fn was_off(c: &CameraRecap, r: &DayRecap, tz: &str) -> String {
    if off_all_day(c, r) {
        return fill(w().recap.was_off_all_day, &[("name", &c.name)]);
    }
    let spans: Vec<String> = c.gaps.iter().map(|g| span_words(*g, r, tz)).collect();
    fill(w().recap.was_off, &[("name", &c.name), ("value2", &and(&spans))])
}
