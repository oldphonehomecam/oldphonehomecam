//! What a camera sends over the home network is encrypted, and goes to its own home only
//! (docs/ARCHITECTURE.md, Moving the bytes): the real camera core against the real home program,
//! at this machine's address on its network.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use homecamd::common::marks::approved_key;
use homecamd::home::{connection, run, Config, Join, Times};
use recorder::Camera;
use storage::db::{default_floor, disk_space, Store};

struct Home {
    dir: PathBuf,
    rt: Option<tokio::runtime::Runtime>,
}

fn test_base_dir() -> PathBuf {
    let tmp = std::env::temp_dir();
    if disk_space(&tmp).is_ok_and(|(free, total)| free > default_floor(total)) {
        return tmp;
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")
}

impl Home {
    fn new(name: &str) -> Self {
        let dir = test_base_dir().join(format!("homecamd-encrypted-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self { dir, rt: None }
    }

    /// `https`: none, as a home that never had a secure page.
    fn start(&mut self, http: u16, https: Option<u16>) {
        let at = |p: u16| SocketAddr::from(([0, 0, 0, 0], p));
        let cfg = Config {
            store: self.dir.clone(),
            index: None,
            home_id: "home".into(),
            cloud: None,
            ca: None,
            http: Some(at(http)),
            https: https.map(at),
            web: None,
            names: None,
            public: None,
            acme: (String::new(), None),
            join: Join::Own,
            times: Times::default(),
        };
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        rt.spawn(async move { run(cfg).await.map_err(|e| eprintln!("stopped: {e}")) });
        self.rt = Some(rt);
    }

    fn approve(&self, camera: &str) {
        Store::open(&self.dir).unwrap().set(&approved_key(camera), "1").unwrap();
    }

    fn stop(&mut self) {
        self.rt.take().unwrap().shutdown_background();
        std::thread::sleep(Duration::from_millis(300));
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        if let Some(rt) = self.rt.take() {
            rt.shutdown_background();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn port() -> u16 {
    std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port()
}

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
        assert!(t.elapsed() < Duration::from_secs(30), "not in time: {what}; it says {s:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_camera_sends_encrypted_and_to_its_own_home_only() {
    let Some(ip) = connection::lan_ip() else { return };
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
    assert!(until(&camera, "it connects", on).1, "over TLS, though it was given a plain address");
    home.stop();

    // something else at that address, which would let any camera in: it gets nothing
    let mut other = Home::new("other");
    other.approve(&id);
    other.start(http, Some(https));
    until(&camera, "it notices", |s| s.contains("another computer answers"));
    other.stop();
    // nor without encryption
    other.start(http, None);
    until(&camera, "it doesn't go without encryption", |s| s.contains(&https.to_string()) && !s.contains("another computer"));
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
    let Some(ip) = connection::lan_ip() else { return };
    let http = port();
    let mut home = Home::new("old");
    let camera_dir = home.dir.join("camera");
    std::fs::create_dir_all(&camera_dir).unwrap();
    let id = recorder::camera_id(&camera_dir).unwrap();
    home.approve(&id);
    home.start(http, None);
    std::thread::sleep(Duration::from_millis(500));
    let camera = Camera::start(&camera_dir, &format!("http://{ip}:{http}"), "home", "Porch", false).unwrap();
    assert!(!until(&camera, "it connects", |s| s.starts_with("connected to")).1, "and it says it isn't encrypted");
    camera.stop();
}
