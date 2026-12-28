//! The id in a home's name.

/// A home name's id: what its page names end under (`<id>.<zone>`; `cloud/dns.rs`, `home/names.rs`).
pub fn valid_name_id(id: &str) -> bool {
    (6..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}
