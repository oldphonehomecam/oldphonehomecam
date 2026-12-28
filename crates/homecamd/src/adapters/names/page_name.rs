//! The name of a page of this home.

use std::net::IpAddr;

/// This home's page name at `ip` (IPv4 only), under `domain`.
pub fn host(ip: IpAddr, domain: &str) -> Option<String> {
    match ip {
        IpAddr::V4(v4) if !v4.is_loopback() => Some(format!("{}.{domain}", v4.to_string().replace('.', "-"))),
        _ => None,
    }
}
