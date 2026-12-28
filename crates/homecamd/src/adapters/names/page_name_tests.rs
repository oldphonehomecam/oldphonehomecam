//! A page's name carries its address.

use crate::adapters::names::page_name::host;

#[test]
fn a_page_name_carries_the_address() {
    assert_eq!(
        host("192.168.1.194".parse().unwrap(), "k7f3ab9q.home.example.com").as_deref(),
        Some("192-168-1-194.k7f3ab9q.home.example.com")
    );
    assert_eq!(host("127.0.0.1".parse().unwrap(), "x.example.com"), None);
    assert_eq!(host("fd00::1".parse().unwrap(), "x.example.com"), None);
}
