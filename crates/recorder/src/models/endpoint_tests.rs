//! Addresses, as people and programs write them.

use crate::models::endpoint::endpoint;

#[test]
fn addresses() {
    assert_eq!(
        endpoint("http://10.0.2.2:3095/").unwrap().url("/ws/view"),
        "ws://10.0.2.2:3095/ws/view"
    );
    assert_eq!(endpoint("192.168.1.4").unwrap().hp, "192.168.1.4:80");
    let named = endpoint("https://192-168-1-4.k7f3ab9q.home.example.com:8767").unwrap();
    assert_eq!(
        named.url("/ws/view"),
        "wss://192-168-1-4.k7f3ab9q.home.example.com:8767/ws/view"
    );
    assert_eq!(named.tls.as_deref(), Some("192-168-1-4.k7f3ab9q.home.example.com"));
    assert_eq!(endpoint("https://x.example.com").unwrap().hp, "x.example.com:443");
    let cloud = endpoint("https://api.oldphonehomecam.com/ws/camera?home_id=home").unwrap();
    assert_eq!(cloud.hp, "api.oldphonehomecam.com:443");
    assert_eq!(
        cloud.url(&cloud.path),
        "wss://api.oldphonehomecam.com/ws/camera?home_id=home"
    );
    assert_eq!(cloud.tls.as_deref(), Some("api.oldphonehomecam.com"));
    assert!(endpoint("https://x/y").is_err());
    assert!(endpoint("").is_err());
}
