//! What a camera sends over the home network is encrypted, and goes to its own home only
//! (docs/ARCHITECTURE.md, Moving the bytes): the real camera core against the real home program,
//! at this machine's address on its network.

mod home;

use std::time::{Duration, Instant};

use home::{port, Home};
use homecamd::adapters::network::lan_ip;
use recorder::Camera;
use storage::Store;

fn status(c: &Camera) -> (String, bool) {
    let v: serde_json::Value = serde_json::from_str(&c.status()).unwrap();
    (v["link"].as_str().unwrap().to_string(), v["encrypted"] == true)
}

/// The camera's words once `ok`, within half a minute (it waits 10 s between tries).
fn until(c: &Camera, what: &str, ok: impl Fn(&str) -> bool) -> (String, bool) {
    let t = Instant::now();
    loop {
        let s = status(c);
        if ok(&s.0) {
            return s;
        }
        assert!(
            t.elapsed() < Duration::from_secs(30),
            "not in time: {what}; it says {s:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_camera_sends_encrypted_and_to_its_own_home_only() {
    let Some(ip) = lan_ip() else { return };
    let (http, https) = (port(), port());
    let mut home = Home::new("home");
    let camera_dir = home.dir.join("camera");
    std::fs::create_dir_all(&camera_dir).unwrap();
    let id = recorder::camera_id(&camera_dir).unwrap();
    home.approve(&id);
    home.start(http, Some(https));
    std::thread::sleep(Duration::from_millis(500));

    let camera = Camera::start(&camera_dir, &format!("http://{ip}:{http}"), "home", "Porch", false).unwrap();
    let on = |s: &str| s.starts_with("connected to");
    assert!(
        until(&camera, "it connects", on).1,
        "over TLS, though it was given a plain address"
    );
    home.stop();

    // something else at that address, which would let any camera in: it gets nothing
    let mut other = Home::new("other");
    other.approve(&id);
    other.start(http, Some(https));
    until(&camera, "it notices", |s| s.contains("another computer answers"));
    other.stop();
    // nor without encryption
    other.start(http, None);
    until(&camera, "it doesn't go without encryption", |s| {
        s.contains(&https.to_string()) && !s.contains("another computer")
    });
    std::thread::sleep(Duration::from_secs(11));
    assert!(!on(&status(&camera).0));
    let seen = Store::open(&other.dir).unwrap().cameras("home").unwrap();
    assert!(seen.is_empty(), "it never said who it is there: {seen:?}");
    other.stop();

    // its own home, on another secure port now
    let moved = port();
    home.start(http, Some(moved));
    assert!(until(&camera, "it is back", on).1);
    camera.stop();
}

#[test]
fn a_home_without_a_secure_page_still_works() {
    let Some(ip) = lan_ip() else { return };
    let http = port();
    let mut home = Home::new("old");
    let camera_dir = home.dir.join("camera");
    std::fs::create_dir_all(&camera_dir).unwrap();
    let id = recorder::camera_id(&camera_dir).unwrap();
    home.approve(&id);
    home.start(http, None);
    std::thread::sleep(Duration::from_millis(500));
    let camera = Camera::start(&camera_dir, &format!("http://{ip}:{http}"), "home", "Porch", false).unwrap();
    assert!(
        !until(&camera, "it connects", |s| s.starts_with("connected to")).1,
        "and it says it isn't encrypted"
    );
    camera.stop();
}
