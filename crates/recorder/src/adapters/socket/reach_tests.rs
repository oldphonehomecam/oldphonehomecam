//! When a connection needs encryption.

use crate::adapters::socket::reach::in_the_open;
use crate::models::endpoint::endpoint;

#[test]
fn only_a_home_elsewhere_on_the_network_needs_encryption() {
    let open = |a: &str| in_the_open(&endpoint(a).unwrap());
    assert!(open("http://192.168.1.10:8766") && open("http://nas.local:8766"));
    assert!(
        !open("http://127.0.0.1:8766")
            && !open("http://localhost:8766")
            && !open("https://192-168-1-4.x.example.com:8767")
    );
    assert!(!open("https://api.oldphonehomecam.com/ws/camera?home_id=home"));
}
