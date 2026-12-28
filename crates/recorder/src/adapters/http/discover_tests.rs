//! Discovers a real home.

use crate::adapters::http::discover::discover;

/// Against a real home's secure name: `HOME_SECURE=https://… cargo test -p recorder -- --ignored`
#[test]
#[ignore = "needs a home with a secure name"]
fn discovers_over_tls() {
    let url = std::env::var("HOME_SECURE").expect("HOME_SECURE");
    let found = discover(&url).unwrap();
    assert!(!found.home_id.is_empty() && !found.name.is_empty());
    assert_eq!(found.secure.as_deref(), Some(url.as_str()));
}
