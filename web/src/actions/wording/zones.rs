//! Time zones in words.

use crate::adapters::clock;
use crate::locales::{fill, w};

/// A time zone as people write it: "America/Sao Paulo".
pub(crate) fn zone_words(tz: &str) -> String {
    tz.replace('_', " ")
}

/// "Tokyo time, now 13:24"
pub(crate) fn zone_line(tz: &str) -> String {
    let city = zone_words(tz.rsplit('/').next().unwrap_or(tz));
    fill(
        w().settings_page.timezone_now,
        &[
            ("city", &city),
            ("time", &crate::actions::wording::times::hm(clock::now_ms(), tz)),
        ],
    )
}
