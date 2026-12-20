//! The agent: the home's store. Browser cameras and viewers on the home network use its own page
//! (`lan`); this machine's camera and phones send to it the same way. With a server, it keeps an
//! outgoing link to it (`link`): every piece goes there too, and outside viewers watch through it.
//!
//! - `agent`: its state, and what the owner's actions do
//! - `lan`: its page on the home network and the browser sessions
//! - `files`: the home's video files as they are on disk, on the home network
//! - `link`: the link to the server
//! - `names`: the home's name, for a real certificate on its HTTPS page
//! - `session`: one browser session's messages, and the home-network check

mod agent;
mod files;
mod lan;
mod link;
mod names;
pub mod session;

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use store::db::{safe_id, Store};
use tokio::sync::Notify;

use self::agent::Agent;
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
}

pub async fn run(cfg: Config) -> Result<(), Error> {
    if !safe_id(&cfg.site) {
        return Err(format!("SITE {:?}: use letters, digits and '-'", cfg.site).into());
    }
    // read again for every session (DHCP renewals, Wi-Fi reconnects); this is the fallback
    let lan_ip = session::lan_ip().unwrap_or_else(|| IpAddr::from([127, 0, 0, 1]));
    store::db::claim_folder(&cfg.store, &cfg.site)?;
    let agent = Arc::new(Agent {
        site: cfg.site.clone(),
        store: Mutex::new(Store::open_with(&cfg.store, cfg.index.as_deref())?),
        lan_ip,
        cameras: Mutex::default(),
        power: Mutex::default(),
        lives: Mutex::default(),
        link: Mutex::default(),
        asks: Mutex::default(),
        next_ask: std::sync::atomic::AtomicU32::new(1),
        pulls: Mutex::default(),
        forward: Notify::new(),
        health_changed: Notify::new(),
        limiter: auth::Limiter::default(),
        started: now_ms(),
        has_server: cfg.server.is_some(),
        serves: (cfg.http, cfg.https),
        public: cfg.public.clone(),
        named: Mutex::default(),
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
    if let Some(addr) = cfg.https {
        let own = crate::common::acme::self_signed(&cfg.store, lan_ip)?;
        let by_name = Arc::new(names::ByName { own, named: Arc::default(), suffix: std::sync::RwLock::default() });
        let listener = tokio::net::TcpListener::bind(addr).await?;
        match &cfg.names {
            Some(server) => {
                eprintln!("homecamd: web app for the LAN on https://{addr} (by the home's name: a real certificate)");
                let ca = names::Ca { directory: cfg.acme.0.clone(), root: cfg.acme.1.clone() };
                tokio::spawn(names::keep(agent.clone(), server.clone(), cfg.ca.clone(), ca, cfg.store.clone(), by_name.clone()));
            }
            None => eprintln!("homecamd: web app for the LAN on https://{addr} (self-signed: browsers warn once; NAMES_SERVER gives a real certificate)"),
        }
        tokio::spawn(crate::common::acme::serve_tls(listener, crate::common::acme::server_config(by_name), app));
    }
    // phones on the home Wi-Fi find it without typing an address
    let _announced = cfg.http.and_then(|addr| announce(&agent, lan_ip, addr.port(), cfg.https.map(|a| a.port())));
    let Some((server, token)) = cfg.server else {
        eprintln!("homecamd: no SERVER_URL: serving the LAN only");
        std::future::pending::<()>().await;
        return Ok(());
    };
    link::keep_linked(agent, server, token, cfg.ca).await
}

/// Say on the home network that this home is here (mDNS, `_homecam._tcp`): its name, and its
/// page's ports. Lives as long as what it returns.
fn announce(agent: &Agent, ip: IpAddr, http: u16, https: Option<u16>) -> Option<mdns_sd::ServiceDaemon> {
    if ip.is_loopback() {
        return None;
    }
    let name = agent.site_name();
    let mut txt = std::collections::HashMap::from([("site".to_string(), agent.site.clone()), ("name".to_string(), name.clone())]);
    if let Some(p) = https {
        txt.insert("https".into(), p.to_string());
    }
    let host = format!("homecam-{}.local.", agent.site);
    let shown = mdns_sd::ServiceDaemon::new().and_then(|d| {
        d.register(mdns_sd::ServiceInfo::new("_homecam._tcp.local.", &name, &host, ip, http, txt)?)?;
        Ok(d)
    });
    match shown {
        Ok(d) => {
            eprintln!("homecamd: announced on the home network as {name:?} (mDNS _homecam._tcp)");
            Some(d)
        }
        Err(e) => {
            eprintln!("homecamd: can't announce on the home network (phones need its address typed): {e}");
            None
        }
    }
}
