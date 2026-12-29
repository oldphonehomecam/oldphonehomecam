//! A computer of the home, started and stopped.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use homecamd::actions::home::run::run;
use homecamd::config::computer::settings::{Config, Join, Times};
use storage::{default_floor, disk_space, Store};

pub const TIMES: Times = Times {
    beat: Duration::from_millis(200),
    dead: Duration::from_millis(1500),
    patience: Duration::from_millis(800),
};

/// A computer running the home program: its own threads, so that stopping it stops everything.
pub struct Computer {
    pub dir: PathBuf,
    pub http: u16,
    pub https: u16,
    rt: Option<tokio::runtime::Runtime>,
}

fn port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn test_base_dir() -> PathBuf {
    let tmp = std::env::temp_dir();
    if disk_space(&tmp).is_ok_and(|(free, total)| free > default_floor(total)) {
        return tmp;
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")
}

impl Computer {
    pub fn new(name: &str) -> Self {
        let dir = test_base_dir().join(format!("homecamd-computers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self {
            dir,
            http: port(),
            https: port(),
            rt: None,
        }
    }

    pub fn start(&mut self, join: Option<u16>) {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let at = |p: u16| SocketAddr::from(([127, 0, 0, 1], p));
        let cfg = Config {
            store: self.dir.clone(),
            index: None,
            home_id: "home".into(),
            cloud: None,
            cloud_signing_key: None,
            ca: None,
            http: Some(at(self.http)),
            https: Some(at(self.https)),
            web: None,
            names: None,
            public: None,
            acme: (String::new(), None),
            join: join.map_or(Join::Own, |p| Join::At(at(p))),
            times: TIMES,
        };
        rt.spawn(async move { run(cfg).await.map_err(|e| eprintln!("stopped: {e}")) });
        self.rt = Some(rt);
    }

    pub fn stop(&mut self) {
        self.rt.take().unwrap().shutdown_background();
        std::thread::sleep(Duration::from_millis(100));
    }

    pub fn store(&self) -> Store {
        Store::open(&self.dir).unwrap()
    }
}

impl Drop for Computer {
    fn drop(&mut self) {
        if let Some(rt) = self.rt.take() {
            rt.shutdown_background();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
