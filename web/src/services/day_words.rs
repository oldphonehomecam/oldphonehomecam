//! A day as the address writes it, and a length as a player does.

use domain::days_from_civil;

/// "0:14", "12:40"
pub(crate) fn minutes(secs: i64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// A day from an address (`2026-12-12`), as days since 1970.
pub(crate) fn parse_day(s: &str) -> Option<i64> {
    let mut it = s.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))
}
