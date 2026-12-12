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
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Wall-clock time, milliseconds since 1970 (UTC, as pieces and cameras store it).
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
