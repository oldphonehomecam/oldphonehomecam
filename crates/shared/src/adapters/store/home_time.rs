//! A home's time zone, and how its times are written.

use jiff::tz::TimeZone;
use storage::Store;

/// A timezone by IANA name, else this machine's.
pub fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap_or_else(|_| TimeZone::system())
}

/// Set to 1 when the owner's account wants times as "2:05 PM" (the home computer hears it from the server).
pub const HOUR12: &str = "home_hour12";

/// How this home's times are written.
pub fn hour12(st: &Store) -> bool {
    st.get(HOUR12).ok().flatten().is_some_and(|v| v == "1")
}
