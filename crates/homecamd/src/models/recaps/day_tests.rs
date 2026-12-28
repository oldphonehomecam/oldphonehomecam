//! Days follow the timezone.

use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::models::recaps::day::Day;

#[test]
fn days_follow_the_timezone() {
    let tz = TimeZone::get("America/Sao_Paulo").unwrap();
    let d = Day::of(Date::constant(2026, 12, 10), &tz).unwrap();
    assert_eq!(d.end - d.start, 86_400_000);
    assert_eq!(
        (d.hhmm(d.start, false), d.hhmm(d.start, true)),
        ("00:00".into(), "12:00\u{a0}AM".into())
    );
}
