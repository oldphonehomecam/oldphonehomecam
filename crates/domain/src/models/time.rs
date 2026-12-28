//! Times: milliseconds since 1970 in UTC, and how people read them.

/// UTC milliseconds since the Unix epoch.
pub type Ms = i64;

/// A time of day: "14:05", or "2:05 PM" (which never breaks over two lines).
pub fn time_words(hour: u32, minute: u32, hour12: bool) -> String {
    if hour12 {
        format!("{}:{minute:02}\u{a0}{}", clock_hour(hour), half(hour))
    } else {
        format!("{hour:02}:{minute:02}")
    }
}

/// A whole hour, where there's little room: "14:00", or "2 PM".
pub fn hour_words(hour: u32, hour12: bool) -> String {
    if hour12 {
        format!("{}\u{a0}{}", clock_hour(hour), half(hour))
    } else {
        format!("{hour:02}:00")
    }
}

/// The hour on a 12-hour clock: midnight and noon are 12.
pub const fn clock_hour(hour: u32) -> u32 {
    (hour + 11) % 12 + 1
}

/// "AM" before noon.
pub const fn half(hour: u32) -> &'static str {
    if hour % 24 < 12 {
        "AM"
    } else {
        "PM"
    }
}

pub const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// (year, month, day, hour, minute, second, millisecond) of a UTC ms time.
pub const fn utc(t: Ms) -> (i64, i64, i64, i64, i64, i64, i64) {
    let (secs, ms) = (t.div_euclid(1000), t.rem_euclid(1000));
    let (days, sod) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d, sod / 3600, sod % 3600 / 60, sod % 60, ms)
}
