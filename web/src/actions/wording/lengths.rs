//! Lengths and sizes in words.

use crate::adapters::home_clock::stamp;
use crate::locales::{fill, w};
use crate::services::file_name::file_name;
use domain::Ms;

/// A day's recap as a file: `kitchen-camera-2026-12-10-recap.jpg`.
pub(crate) fn recap_file(camera: &str, day: Ms, tz: &str, ext: &str) -> String {
    file_name(
        camera,
        &fill(w().recap.filename_recap, &[("date", &stamp(day, tz, false))]),
        ext,
    )
}

/// "1,234.5 GB"
pub(crate) fn gb(bytes: u64) -> String {
    let tenths = (bytes as f64 / f64::from(1u32 << 30) * 10.0).round() as u64;
    let whole = crate::locales::whole(tenths / 10);
    fill(w().dates.size_gb, &[("whole", &whole), ("decimal", &(tenths % 10))])
}

/// A length: "7 s", "2 min 10 s", "1 h 12 min" (`long`: "7 seconds", "2 minutes 10 seconds").
pub(crate) fn length(s: i64, long: bool) -> String {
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
    let seconds = |n| {
        unit(
            n,
            w().dates.seconds_short,
            w().dates.seconds_zero,
            w().dates.seconds_one,
            w().dates.seconds_other,
        )
    };
    let minutes = |n| {
        unit(
            n,
            w().dates.minutes_short,
            w().dates.minutes_zero,
            w().dates.minutes_one,
            w().dates.minutes_other,
        )
    };
    let pair = |a: String, b: String| fill(w().dates.duration_pair, &[("first", &a), ("last", &b)]);
    match s {
        ..60 => seconds(s),
        60..3600 if s % 60 == 0 => minutes(s / 60),
        60..3600 => pair(minutes(s / 60), seconds(s % 60)),
        _ => pair(
            unit(
                s / 3600,
                w().dates.hours_short,
                w().dates.hours_zero,
                w().dates.hours_one,
                w().dates.hours_other,
            ),
            minutes(s / 60 % 60),
        ),
    }
}
