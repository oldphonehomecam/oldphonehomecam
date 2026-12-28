//! Behind a proxy, nobody counts as at home.

use std::net::SocketAddr;

use axum::http::HeaderMap;

use crate::adapters::http::browser::browser;

#[test]
fn proxied_browsers_are_not_home() {
    let local: SocketAddr = "127.0.0.1:5000".parse().unwrap();
    let mut h = HeaderMap::new();
    // no public address: this computer is this computer
    assert_eq!(browser(false, local, &h), local);
    // behind the proxy: the address it names, or none at all
    assert!(!browser(true, local, &h).ip().is_loopback());
    h.insert("x-forwarded-for", "203.0.113.9, 127.0.0.1".parse().unwrap());
    assert_eq!(browser(true, local, &h).ip().to_string(), "203.0.113.9");
    // straight from the home network, the header changes nothing
    let lan: SocketAddr = "192.168.1.20:5000".parse().unwrap();
    assert_eq!(browser(true, lan, &h), lan);
}
