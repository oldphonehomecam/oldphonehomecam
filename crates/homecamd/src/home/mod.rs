//! The home computer: the home's store. Browser cameras and viewers on the home network use its own page
//! (`lan`); this machine's camera and phones send to it the same way. With a server, it keeps an
//! outgoing link to it (`link`): every piece goes there too, and outside viewers watch through it.
//!
//! - `computer`: its state, and what the owner's actions do
//! - `lan`: its page on the home network and the browser connections
//! - `files`: the home's video files as they are on disk, on the home network
//! - `link`: the link to the server
//! - `names`: the home's name, for a real certificate on its HTTPS page
//! - `mdns`: what it says and hears on the home network
//! - `computers`: the home's other computers, when it has several: one is in charge
//! - `sight`: starts the program that recognises what moves, when a camera wants it
//! - `wifi`: ready-made cameras on the network, which this computer records
//! - `onvif`: how it finds those, and asks them where their video is
//! - `connection`: one browser connection's messages, and the home-network check

mod computers;
pub mod connection;
mod files;
mod lan;
mod link;
mod mdns;
mod names;
mod onvif;
mod sight;
mod this_computer;
mod wifi;

use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use storage::db::{safe_id, Store};
use tokio::sync::Notify;

pub use self::computers::{leads, Join, Standing, Times};
pub use self::mdns::{find, Found};
use self::this_computer::ThisComputer;
use crate::common::voice::Voices;
use crate::common::{auth, now_ms};

type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Config {
    /// the home folder (may be a network share, with `index` elsewhere)
    pub store: PathBuf,
    /// the index, when not in the folder (a folder on a network share)
    pub index: Option<PathBuf>,
    pub home_id: String,
    /// the server, `https://host[:port]` (or `http://` for local tests), and the home computer's token;
    /// without one the home computer serves the LAN only
    pub cloud: Option<(String, String)>,
    /// extra CA certificate (PEM) to trust for the server, for tests
    pub ca: Option<PathBuf>,
    /// serve the web app's viewer on the LAN over plain HTTP here (no camera mode: browsers
    /// allow cameras only on HTTPS pages)
    pub http: Option<SocketAddr>,
    /// the same over HTTPS: lets browsers on the LAN be cameras (they allow cameras only on
    /// HTTPS pages); self-signed, plus the home name's real certificate with `names`
    pub https: Option<SocketAddr>,
    pub web: Option<PathBuf>,
    /// the names server (ours, `https://host`) that gives the home a name for a real certificate
    pub names: Option<String>,
    /// an address of this home outside its network, `https://host[:port]` with a real certificate
    /// (a reverse proxy in front of it): cameras that joined through the server try it first. Its
    /// connections then come from the proxy, and `X-Forwarded-For` says who connects
    pub public: Option<String>,
    /// the ACME directory for that certificate (Let's Encrypt), and an extra root for tests
    pub acme: (String, Option<PathBuf>),
    pub join: Join,
    pub times: Times,
}

pub async fn run(cfg: Config) -> Result<(), Error> {
    if !safe_id(&cfg.home_id) {
        return Err(format!("HOME_ID {:?}: use letters, digits and '-'", cfg.home_id).into());
    }
    // read again for every connection (DHCP renewals, Wi-Fi reconnects); this is the fallback
    let lan_ip = connection::lan_ip().unwrap_or_else(|| IpAddr::from([127, 0, 0, 1]));
    storage::db::claim_folder(&cfg.store, &cfg.home_id)?;
    let own = cfg.https.map(|_| crate::common::acme::self_signed(&cfg.store, lan_ip)).transpose()?;
    let store = Store::open_with(&cfg.store, cfg.index.as_deref())?;
    // the only computer of its home is in charge from the start
    let alone = computers::alone(&store, cfg.join != Join::Own);
    let computers = computers::Computers::new(&cfg.store, cfg.https.map(|a| a.port()), cfg.join, cfg.times, alone, cfg.cloud.is_some())?;
    // its own link; else what the home's other computers gave it
    let cloud = cfg.cloud.clone().or_else(|| computers::cloud_link(&cfg.store));
    let store_root = store.root().to_path_buf();
    let computer = Arc::new(ThisComputer {
        home_id: cfg.home_id.clone(),
        store: Mutex::new(store),
        store_root,
        lan_ip,
        cameras: Mutex::default(),
        voices: Voices::default(),
        power: Mutex::default(),
        lives: Mutex::default(),
        link: Mutex::default(),
        asks: Mutex::default(),
        next_ask: std::sync::atomic::AtomicU32::new(1),
        pulls: Mutex::default(),
        forward: Notify::new(),
        health_changed: Notify::new(),
        sight_changed: Notify::new(),
        limiter: auth::Limiter::default(),
        started: now_ms(),
        cloud: Mutex::new(cloud),
        computers,
        serves: (cfg.http, cfg.https),
        public: cfg.public.clone(),
        named: Mutex::default(),
        renamed: Notify::new(),
        wifi: wifi::Wifi::load(&cfg.store),
    });
    eprintln!("homecamd: home computer for home {} on {lan_ip}, store {}", cfg.home_id, cfg.store.display());
    // the disk floor: cameras' uploads fill it too, not only a recorder here
    crate::common::floor::floor_hourly(computer.clone(), |a| &a.store);
    // the storage setting: days limits, and video this home does not keep, every 10 minutes
    let a = computer.clone();
    crate::common::floor::every(Duration::from_secs(600), move || {
        let retention = a.retention();
        let mut st = a.store.lock().expect("store lock");
        let cameras = st.cameras(&a.home_id).unwrap_or_default();
        crate::common::floor::apply_retention(&mut st, &a.home_id, &retention, &cameras, crate::common::floor::Here::Home);
    });
    let app = lan::app(computer.clone(), cfg.web.clone());
    if let Some(addr) = cfg.http {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        eprintln!("homecamd: web app for the LAN on http://{addr} (watching only)");
        let app = app.clone();
        tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await });
    }
    let mut naming = None;
    if let (Some(addr), Some(own)) = (cfg.https, own) {
        let by_name = Arc::new(names::ByName { own, named: Arc::default(), suffix: std::sync::RwLock::default() });
        let listener = tokio::net::TcpListener::bind(addr).await?;
        match &cfg.names {
            Some(server) => {
                eprintln!("homecamd: web app for the LAN on https://{addr} (by the home's name: a real certificate)");
                let ca = names::Ca { directory: cfg.acme.0.clone(), root: cfg.acme.1.clone() };
                naming = Some((server.clone(), ca, by_name.clone()));
            }
            None => eprintln!("homecamd: web app for the LAN on https://{addr} (self-signed: browsers warn once; NAMES_SERVER gives a real certificate)"),
        }
        tokio::spawn(crate::common::acme::serve_tls(listener, crate::common::acme::server_config(by_name), app));
    }
    if !computer.has_cloud() {
        eprintln!("homecamd: no CLOUD_URL: serving the LAN only");
    }
    wifi::start_all(&computer);
    let https = cfg.https.map(|a| a.port());
    // phones on the home Wi-Fi find it without typing an address
    let announced = while_in_charge(&computer, || async {
        let Some(http) = cfg.http else { return };
        loop {
            let several = computer.several();
            let _said = mdns::announce_home(&computer.home_id, &computer.home_name(), several.as_deref(), computer.lan_ip(), http, https);
            computer.renamed.notified().await;
        }
    });
    let named = while_in_charge(&computer, || async {
        let Some((server, ca, by_name)) = &naming else { return };
        names::keep(computer.clone(), server.clone(), cfg.ca.clone(), ca.clone(), cfg.store.clone(), by_name.clone()).await;
    });
    let linked = while_in_charge(&computer, || async {
        let Some((server, token)) = computer.cloud.lock().expect("cloud lock").clone() else { return };
        if let Err(e) = link::keep_linked(computer.clone(), server, token, cfg.ca.clone()).await {
            eprintln!("homecamd: cloud link: {e}");
        }
    });
    let looked = while_in_charge(&computer, || sight::keep_looking(&computer, cfg.index.as_deref()));
    tokio::join!(computers::run(computer.clone()), announced, named, linked, looked);
    Ok(())
}

/// Run `job` whenever this computer is in charge of the home, and stop it when it isn't.
async fn while_in_charge<F: Future<Output = ()>>(computer: &ThisComputer, mut job: impl FnMut() -> F) {
    let mut charge = computer.computers.charge.subscribe();
    while charge.wait_for(|c| *c).await.is_ok() {
        tokio::select! {
            // a job that ended is done until the next time
            () = async { job().await; std::future::pending().await } => {}
            _ = charge.wait_for(|c| !*c) => {}
        }
    }
}

const COMPUTER_USAGE: &str = "usage:
  homecamd-computer password
      set the owner password on a computer without a server (reads it from stdin; STORE_DIR)
  homecamd-computer name <name>
      name the home, as its pages show it, on a computer without a server (STORE_DIR)
  homecamd-computer find
      the homes announced on this network: one line each, id, address and name, tab-separated
  homecamd-computer rejoin
      ask the home's owner again, on a computer that was turned away or taken out (STORE_DIR)
  homecamd-computer
      the home_id's store on the LAN. Environment: STORE_DIR (the home folder), INDEX_FILE
      (optional: the index elsewhere, needed when STORE_DIR is a network share), HOME_ID,
      CLOUD_URL (https://host) and
      COMPUTER_TOKEN (from `homecamd-server add-home`; without them, LAN only), SERVER_CA (optional
      extra CA, PEM), HTTP_ADDR (e.g. 0.0.0.0:8766: the viewer on the LAN over HTTP),
      HTTPS_ADDR (e.g. 0.0.0.0:8767: the whole app, cameras too, self-signed) with WEB_DIR;
      NAMES_SERVER (e.g. https://api.oldphonehomecam.com: a home name with a real certificate for that
      page, so browsers don't warn; ACME_DIRECTORY and ACME_ROOT for a test CA); PUBLIC_URL
      (optional, https://host behind a reverse proxy with a real certificate: cameras that
      joined through the server try it first, e.g. a home on a server rather than at home; the
      proxy must set X-Forwarded-For, which then says who connects).
      JOIN=1 joins the home HOME_ID of this network as another of its computers, once its owner lets
      it in (or JOIN=<ip>:<port>, its HTTPS page); COMPUTER_NAME is this computer's name there
      (default: its host name).
      Day recaps are `homecamd-recaps`, next to it.";

/// Command-line entrypoint for the `computer` role (invoked by `homecamd-computer` and `homecamd computer`).
pub fn cli_main(args: &[String]) {
    use crate::common::cli::{die, end_with_parent, need_env, open_store, opt_env, read_password, runtime};
    match args.first().map(String::as_str) {
        Some("password") => {
            let pw = read_password();
            let mut st = open_store(&PathBuf::from(need_env("STORE_DIR", COMPUTER_USAGE)));
            st.set("owner", &auth::hash_password(&pw)).unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd-computer: owner password set on this home computer (restart it to apply to open connections)");
        }
        Some("name") => {
            let name = args[1..].join(" ");
            let name = name.trim();
            if name.is_empty() || name.chars().count() > 60 {
                die("give the home a name of 1 to 60 characters");
            }
            let mut st = open_store(&PathBuf::from(need_env("STORE_DIR", COMPUTER_USAGE)));
            st.set("home_name", name).unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd-computer: this home is now named {name:?}");
        }
        Some("rejoin") => {
            let mut st = open_store(&PathBuf::from(need_env("STORE_DIR", COMPUTER_USAGE)));
            st.delete_key("out").unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd-computer: asks to join again once restarted");
        }
        Some("find") => {
            for h in find(Duration::from_secs(4)).unwrap_or_else(|e| die(&e)) {
                println!("{}\t{}\t{}", h.home_id, h.at, h.name);
            }
        }
        None => {
            end_with_parent(|| std::process::exit(0));
            let addr = |k: &str| opt_env(k).map(|v| v.parse().unwrap_or_else(|e| die(&format!("{k}: {e}"))));
            let cfg = Config {
                store: PathBuf::from(need_env("STORE_DIR", COMPUTER_USAGE)),
                index: opt_env("INDEX_FILE").map(PathBuf::from),
                home_id: need_env("HOME_ID", COMPUTER_USAGE),
                cloud: opt_env("CLOUD_URL").map(|u| (u, need_env("COMPUTER_TOKEN", COMPUTER_USAGE))),
                ca: opt_env("SERVER_CA").map(PathBuf::from),
                http: addr("HTTP_ADDR"),
                https: addr("HTTPS_ADDR"),
                web: opt_env("WEB_DIR").map(PathBuf::from),
                names: opt_env("NAMES_SERVER"),
                public: opt_env("PUBLIC_URL"),
                acme: (opt_env("ACME_DIRECTORY").unwrap_or_else(|| instant_acme::LetsEncrypt::Production.url().to_string()), opt_env("ACME_ROOT").map(PathBuf::from)),
                join: match opt_env("JOIN").as_deref() {
                    None => Join::Own,
                    Some("1") => Join::Found,
                    Some(at) => Join::At(at.parse().unwrap_or_else(|e| die(&format!("JOIN: {e}")))),
                },
                times: Times::default(),
            };
            if let Err(e) = runtime().block_on(run(cfg)) {
                die(&e.to_string());
            }
        }
        _ => die(COMPUTER_USAGE),
    }
}
