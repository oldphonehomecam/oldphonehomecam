//! A home to send to, started and stopped.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use homecamd::actions::home::run::run;
use homecamd::config::computer::settings::{Config, Join, Times};
use shared::approvals::approved_key;
use storage::{default_floor, disk_space, Store};

pub struct Home {
    pub dir: PathBuf,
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
    pub fn new(name: &str) -> Self {
        let dir = test_base_dir().join(format!("homecamd-encrypted-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self { dir, rt: None }
    }

    /// `https`: none, as a home that never had a secure page.
    pub fn start(&mut self, http: u16, https: Option<u16>) {
        let at = |p: u16| SocketAddr::from(([0, 0, 0, 0], p));
        let cfg = Config {
            store: self.dir.clone(),
            index: None,
            home_id: "home".into(),
            cloud: None,
            cloud_signing_key: None,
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
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        rt.spawn(async move { run(cfg).await.map_err(|e| eprintln!("stopped: {e}")) });
        self.rt = Some(rt);
    }

    pub fn approve(&self, camera: &str) {
        Store::open(&self.dir)
            .unwrap()
            .settings()
            .set(&approved_key(camera), "1")
            .unwrap();
    }

    pub fn stop(&mut self) {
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

pub fn port() -> u16 {
    std::net::TcpListener::bind("0.0.0.0:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}
