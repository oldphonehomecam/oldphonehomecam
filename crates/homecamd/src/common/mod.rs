//! Code more than one role uses: certificates and TLS, the owner's login, piece exchange,
//! live fan-out, the disk floor, and what the home's programs leave each other in the store.

pub mod acme;
pub mod auth;
pub mod cli;
pub mod floor;
pub mod live;
pub mod marks;
pub mod sync;

/// Wall-clock time, seconds since 1970.
pub fn unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Wall-clock time, milliseconds since 1970 (UTC, as pieces and cameras store it).
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// A home name's id: what its page names end under (`<id>.<zone>`; `cloud/dns.rs`, `home/names.rs`).
pub fn valid_name_id(id: &str) -> bool {
    (6..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}
