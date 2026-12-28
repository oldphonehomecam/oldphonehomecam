//! Who counts as on the same network.

use std::net::IpAddr;

use crate::adapters::network::{lan_ip, same_network};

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
