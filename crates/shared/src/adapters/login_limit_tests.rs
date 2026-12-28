//! Waits start after 5 wrong tries, and a right one ends them.

use crate::adapters::login_limit::Limiter;

#[test]
fn tries_left_then_wait() {
    let l = Limiter::default();
    let ip = std::net::IpAddr::from([10, 0, 0, 1]);
    assert_eq!((l.left(ip), l.wait_s(ip)), (5, 0));
    for left in (0..5).rev() {
        l.record(ip, false);
        assert_eq!(l.left(ip), left);
    }
    assert_eq!(l.wait_s(ip), 1, "the first wait after 5 wrong tries");
    l.record(ip, true);
    assert_eq!((l.left(ip), l.wait_s(ip)), (5, 0), "a right login clears the count");
}

#[test]
fn limiter_backs_off() {
    let l = Limiter::default();
    let ip = "10.0.0.1".parse().unwrap();
    for _ in 0..5 {
        assert_eq!(l.wait_s(ip), 0);
        l.record(ip, false);
    }
    assert!(l.wait_s(ip) > 0);
    l.record(ip, true);
    assert_eq!(l.wait_s(ip), 0);
}
