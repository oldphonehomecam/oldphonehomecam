//! Is a camera on the home's network?

use std::net::IpAddr;
use std::time::Duration;

/// Only a camera at home: this computer isn't a way to reach the rest of the internet.
pub(crate) async fn at_home(host: &str) -> Result<(), String> {
    let found = tokio::time::timeout(Duration::from_secs(5), tokio::net::lookup_host((host, 554))).await;
    let Ok(Ok(found)) = found else {
        return Err("no camera has that name on this network".into());
    };
    let all: Vec<IpAddr> = found.map(|a| a.ip()).collect();
    let near = |ip: &IpAddr| match ip {
        IpAddr::V4(v) => v.is_private() || v.is_link_local() || v.is_loopback(),
        IpAddr::V6(v) => v.is_loopback() || v.is_unique_local() || v.is_unicast_link_local(),
    };
    if all.is_empty() || !all.iter().all(near) {
        return Err("that address isn't on your home network".into());
    }
    Ok(())
}
