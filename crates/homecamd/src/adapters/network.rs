//! This computer's place on the home network.

use std::net::IpAddr;

/// The local address used to reach the LAN (the one other devices see).
pub fn lan_ip() -> Option<IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?; // TEST-NET; nothing is sent
    s.local_addr().ok().map(|a| a.ip())
}

/// Is `caller` on the same network as `local`? Uses the interface's real netmask.
pub fn same_network(local: IpAddr, caller: IpAddr) -> bool {
    if local == caller {
        return true;
    }
    let Some(mask) = platform::netmask(local) else {
        return false;
    };
    match (local, caller, mask) {
        (IpAddr::V4(l), IpAddr::V4(p), IpAddr::V4(m)) => u32::from(l) & u32::from(m) == u32::from(p) & u32::from(m),
        (IpAddr::V6(l), IpAddr::V6(p), IpAddr::V6(m)) => u128::from(l) & u128::from(m) == u128::from(p) & u128::from(m),
        _ => false,
    }
}
