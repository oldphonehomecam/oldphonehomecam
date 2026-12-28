//! The settings every computer of a home has alike.

/// The settings every computer of a home has alike: whole keys, and prefixes.
pub(crate) const SHARED: [&str; 6] = ["owner", "home_name", "home_tz", "home_hour12", "retention", "main"];

pub(crate) const SHARED_PREFIXES: [&str; 6] = [
    "camera_ok:",
    "removed:",
    "deleted:",
    "lan_login:",
    "recap:",
    "computer:",
];

pub fn shared(key: &str) -> bool {
    SHARED.contains(&key) || SHARED_PREFIXES.iter().any(|p| key.starts_with(p))
}
