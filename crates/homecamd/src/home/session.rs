//! One browser session (camera or viewer) on the agent's own `/ws/view` socket: its messages
//! come in on [`Session::rx`] and go out on [`Session::tx`]. The first message is always
//! [`In::Open`] with the browser's address: the agent uses it to decide whether the session is
//! on its own network.

use std::net::{IpAddr, SocketAddr};

use bytes::Bytes;
use tokio::sync::mpsc;

pub enum In {
    Open { peer: SocketAddr },
    Text(String),
    Binary(Bytes),
}

pub enum Out {
    Text(String),
    Binary(Bytes),
}

pub struct Session {
    pub rx: mpsc::Receiver<In>,
    pub tx: mpsc::Sender<Out>,
}

/// The local address used to reach the LAN (the one other devices see).
pub fn lan_ip() -> Option<IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?; // TEST-NET; nothing is sent
    s.local_addr().ok().map(|a| a.ip())
}

/// Is `peer` on the same network as `local`? Uses the interface's real netmask.
pub fn same_network(local: IpAddr, peer: IpAddr) -> bool {
    if local == peer {
        return true;
    }
    let Some(mask) = os::netmask(local) else { return false };
    match (local, peer, mask) {
        (IpAddr::V4(l), IpAddr::V4(p), IpAddr::V4(m)) => u32::from(l) & u32::from(m) == u32::from(p) & u32::from(m),
        (IpAddr::V6(l), IpAddr::V6(p), IpAddr::V6(m)) => u128::from(l) & u128::from(m) == u128::from(p) & u128::from(m),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_network() {
        let Some(ip) = lan_ip() else { return };
        assert!(same_network(ip, ip));
        assert!(!same_network(ip, "8.8.8.8".parse().unwrap()));
        if let IpAddr::V4(v4) = ip {
            let o = v4.octets();
            let neighbour = IpAddr::from([o[0], o[1], o[2], if o[3] == 1 { 2 } else { 1 }]);
            assert!(same_network(ip, neighbour), "a /24 neighbour of {ip}");
        }
    }
}
