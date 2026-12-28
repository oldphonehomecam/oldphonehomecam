//! Where this device becomes a camera of a home.

use crate::adapters::page::secure_page;
use crate::models::found::Found;

/// Where "Use this device as a camera" goes: this address's camera page when it can use the
/// camera, else the home computer's secure address, else nowhere.
pub fn camera_href(f: &Found) -> Option<String> {
    if secure_page() {
        Some(format!("/camera?home_id={}", f.id))
    } else {
        f.secure.as_ref().map(|s| format!("{s}/camera?home_id={}", f.id))
    }
}

/// The camera link is the home computer's bare address (self-signed: the browser warns once), not
/// its name (a real certificate).
pub(crate) fn by_address(f: &Found) -> bool {
    let host = f
        .secure
        .as_deref()
        .and_then(|u| u.strip_prefix("https://"))
        .and_then(|r| r.split(':').next())
        .unwrap_or("");
    host.parse::<std::net::Ipv4Addr>().is_ok()
}
