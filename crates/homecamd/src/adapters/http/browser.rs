//! Where a browser is.

use std::net::SocketAddr;

use axum::http::HeaderMap;

/// The browser's address. A home with a public address (`PUBLIC_URL`) sits behind a reverse
/// proxy, which connects from this computer and names the browser in `X-Forwarded-For`: without
/// this, everyone coming through it would count as on the home network.
pub(crate) fn browser(proxied: bool, caller: SocketAddr, headers: &HeaderMap) -> SocketAddr {
    if !proxied || !caller.ip().is_loopback() {
        return caller;
    }
    let forwarded = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next()?.trim().parse().ok());
    // no header from the proxy: an address that is no one's home network
    SocketAddr::new(
        forwarded.unwrap_or_else(|| std::net::Ipv4Addr::UNSPECIFIED.into()),
        caller.port(),
    )
}
