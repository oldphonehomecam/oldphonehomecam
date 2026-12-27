//! The agent: the home's store. Browser cameras and viewers on the home network use its own page
//! (`lan`); this machine's camera and phones send to it the same way. With a server, it keeps an
//! outgoing link to it (`link`): every piece goes there too, and outside viewers watch through it.
//!
//! - `agent`: its state, and what the owner's actions do
//! - `lan`: its page on the home network and the browser sessions
//! - `files`: the home's video files as they are on disk, on the home network
//! - `link`: the link to the server
//! - `names`: the home's name, for a real certificate on its HTTPS page
//! - `mdns`: what it says and hears on the home network
//! - `peers`: the home's other computers, when it has several: one is in charge
//! - `sight`: starts the program that recognises what moves, when a camera wants it
//! - `wifi`: ready-made cameras on the network, which this computer records
//! - `onvif`: how it finds those, and asks them where their video is
//! - `session`: one browser session's messages, and the home-network check

mod agent;
mod files;
mod lan;
mod link;
mod mdns;
mod names;
mod onvif;
mod peers;
pub mod session;
mod sight;
mod wifi;

use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use store::db::{safe_id, Store};
use tokio::sync::Notify;

use self::agent::Agent;
pub use self::mdns::{find, Found};
pub use self::peers::{leads, Join, Standing, Times};
use crate::common::voice::Voices;
use crate::common::{auth, now_ms};

type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Config {
    /// the home folder (may be a network share, with `index` elsewhere)
    pub store: PathBuf,
    /// the index, when not in the folder (a folder on a network share)
    pub index: Option<PathBuf>,
    pub site: String,
    /// the server, `https://host[:port]` (or `http://` for local tests), and the agent's token;
    /// without one the agent serves the LAN only
    pub server: Option<(String, String)>,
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
    if !safe_id(&cfg.site) {
        return Err(format!("SITE {:?}: use letters, digits and '-'", cfg.site).into());
    }
    // read again for every session (DHCP renewals, Wi-Fi reconnects); this is the fallback
    let lan_ip = session::lan_ip().unwrap_or_else(|| IpAddr::from([127, 0, 0, 1]));
    store::db::claim_folder(&cfg.store, &cfg.site)?;
    let own = cfg.https.map(|_| crate::common::acme::self_signed(&cfg.store, lan_ip)).transpose()?;
    let store = Store::open_with(&cfg.store, cfg.index.as_deref())?;
    // the only computer of its home is in charge from the start
    let alone = peers::alone(&store, cfg.join != Join::Own);
    let peers = peers::Peers::new(&cfg.store, cfg.https.map(|a| a.port()), cfg.join, cfg.times, alone, cfg.server.is_some())?;
    // its own link; else what the home's other computers gave it
    let server = cfg.server.clone().or_else(|| peers::server_link(&cfg.store));
    let store_root = store.root().to_path_buf();
    let agent = Arc::new(Agent {
        site: cfg.site.clone(),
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
        server: Mutex::new(server),
        peers,
        serves: (cfg.http, cfg.https),
        public: cfg.public.clone(),
        named: Mutex::default(),
        renamed: Notify::new(),
        wifi: wifi::Wifi::load(&cfg.store),
    });
    eprintln!("homecamd: agent for site {} on {lan_ip}, store {}", cfg.site, cfg.store.display());
    // the disk floor: cameras' uploads fill it too, not only a recorder here
    crate::common::floor::floor_hourly(agent.clone(), |a| &a.store);
    // the storage setting: days limits, and video this home does not keep, every 10 minutes
    let a = agent.clone();
    crate::common::floor::every(Duration::from_secs(600), move || {
        let keep = a.keep();
        let mut st = a.store.lock().expect("store lock");
        let cameras = st.cameras(&a.site).unwrap_or_default();
        crate::common::floor::apply_keep(&mut st, &a.site, &keep, &cameras, crate::common::floor::Here::Home);
    });
    let app = lan::app(agent.clone(), cfg.web.clone());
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
    if !agent.has_server() {
        eprintln!("homecamd: no SERVER_URL: serving the LAN only");
    }
    wifi::start_all(&agent);
    let https = cfg.https.map(|a| a.port());
    // phones on the home Wi-Fi find it without typing an address
    let announced = while_in_charge(&agent, || async {
        let Some(http) = cfg.http else { return };
        loop {
            let several = agent.several();
            let _said = mdns::announce_home(&agent.site, &agent.site_name(), several.as_deref(), agent.lan_ip(), http, https);
            agent.renamed.notified().await;
        }
    });
    let named = while_in_charge(&agent, || async {
        let Some((server, ca, by_name)) = &naming else { return };
        names::keep(agent.clone(), server.clone(), cfg.ca.clone(), ca.clone(), cfg.store.clone(), by_name.clone()).await;
    });
    let linked = while_in_charge(&agent, || async {
        let Some((server, token)) = agent.server.lock().expect("server lock").clone() else { return };
        if let Err(e) = link::keep_linked(agent.clone(), server, token, cfg.ca.clone()).await {
            eprintln!("homecamd: server link: {e}");
        }
    });
    let looked = while_in_charge(&agent, || sight::keep_looking(&agent, cfg.index.as_deref()));
    tokio::join!(peers::run(agent.clone()), announced, named, linked, looked);
    Ok(())
}

/// Run `job` whenever this computer is in charge of the home, and stop it when it isn't.
async fn while_in_charge<F: Future<Output = ()>>(agent: &Agent, mut job: impl FnMut() -> F) {
    let mut charge = agent.peers.charge.subscribe();
    while charge.wait_for(|c| *c).await.is_ok() {
        tokio::select! {
            // a job that ended is done until the next time
            () = async { job().await; std::future::pending().await } => {}
            _ = charge.wait_for(|c| !*c) => {}
        }
    }
}
