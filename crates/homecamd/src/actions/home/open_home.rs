//! Opens a home's store, and what the home computer keeps in memory.

use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use shared::clock::now_ms;
use shared::login_limit;
use shared::tls::Certs;
use shared::voices::Voices;
use shared::Error;
use storage::{safe_id, Store};
use tokio::sync::Notify;

use crate::actions::computers::records::alone;
use crate::actions::computers::secrets::cloud_link;
use crate::actions::state::computers::Computers;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::network::lan_ip;
use crate::adapters::wifi::cameras::Wifi;
use crate::config::computer::settings::{Config, Join};

/// The home computer, and its own certificate if it has an HTTPS page.
pub(crate) fn open_home(cfg: &Config) -> Result<(Arc<ThisComputer>, Option<Arc<Certs>>), Error> {
    if !safe_id(&cfg.home_id) {
        return Err(format!("HOME_ID {:?}: use letters, digits and '-'", cfg.home_id).into());
    }
    // read again for every connection (DHCP renewals, Wi-Fi reconnects); this is the fallback
    let lan_ip = lan_ip().unwrap_or_else(|| IpAddr::from([127, 0, 0, 1]));
    storage::claim_folder(&cfg.store, &cfg.home_id)?;
    let own = cfg
        .https
        .map(|_| shared::tls::self_signed(&cfg.store, lan_ip))
        .transpose()?;
    let store = Store::open_with(&cfg.store, cfg.index.as_deref())?;
    // the only computer of its home is in charge from the start
    let alone = alone(&store, cfg.join != Join::Own);
    let computers = Computers::new(
        &cfg.store,
        cfg.https.map(|a| a.port()),
        cfg.join,
        cfg.times,
        alone,
        cfg.cloud.is_some(),
    )?;
    // its own link; else what the home's other computers gave it
    let cloud = cfg.cloud.clone().or_else(|| cloud_link(&cfg.store));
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
        limiter: login_limit::Limiter::default(),
        started: now_ms(),
        cloud: Mutex::new(cloud),
        computers,
        serves: (cfg.http, cfg.https),
        public: cfg.public.clone(),
        named: Mutex::default(),
        renamed: Notify::new(),
        wifi: Wifi::load(&cfg.store),
    });
    eprintln!(
        "homecamd: home computer for home {} on {lan_ip}, store {}",
        cfg.home_id,
        cfg.store.display()
    );
    Ok((computer, own))
}
