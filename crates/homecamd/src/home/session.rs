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
    let Some(mask) = netmask(local) else { return false };
    match (local, peer, mask) {
        (IpAddr::V4(l), IpAddr::V4(p), IpAddr::V4(m)) => u32::from(l) & u32::from(m) == u32::from(p) & u32::from(m),
        (IpAddr::V6(l), IpAddr::V6(p), IpAddr::V6(m)) => u128::from(l) & u128::from(m) == u128::from(p) & u128::from(m),
        _ => false,
    }
}

fn netmask(ip: IpAddr) -> Option<IpAddr> {
    // SAFETY: getifaddrs' list is walked only until its null end and freed once, after the walk
    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&raw mut ifap) != 0 {
            return None;
        }
        let mut found = None;
        let mut cur = ifap;
        while !cur.is_null() {
            let ifa = &*cur;
            if let (Some(a), Some(m)) = (sockaddr_ip(ifa.ifa_addr), sockaddr_ip(ifa.ifa_netmask)) {
                if a == ip {
                    found = Some(m);
                    break;
                }
            }
            cur = ifa.ifa_next;
        }
        libc::freeifaddrs(ifap);
        found
    }
}

unsafe fn sockaddr_ip(sa: *const libc::sockaddr) -> Option<IpAddr> {
    if sa.is_null() {
        return None;
    }
    // SAFETY: the family says which sockaddr type the pointer refers to
    unsafe {
        match i32::from((*sa).sa_family) {
            libc::AF_INET => {
                let s = &*sa.cast::<libc::sockaddr_in>();
                Some(IpAddr::from(u32::from_be(s.sin_addr.s_addr).to_be_bytes()))
            }
            libc::AF_INET6 => {
                let s = &*sa.cast::<libc::sockaddr_in6>();
                Some(IpAddr::from(s.sin6_addr.s6_addr))
            }
            _ => None,
        }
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
