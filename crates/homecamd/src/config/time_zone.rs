//! This computer's time zone.

/// This machine's timezone (IANA name), for a home without a server to say it.
pub(crate) fn local_tz() -> Option<String> {
    if let Some(tz) = std::env::var("TZ")
        .ok()
        .map(|t| t.trim_start_matches(':').to_string())
        .filter(|t| t.contains('/'))
    {
        return Some(tz);
    }
    jiff::tz::TimeZone::try_system().ok()?.iana_name().map(String::from)
}
