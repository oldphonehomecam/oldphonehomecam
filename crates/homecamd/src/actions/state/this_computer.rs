//! The home computer's state: the store, the connected cameras, live video, videos pulled from cameras, the
//! link to the server.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};

use domain::{Ms, Power};
use shared::live::Live;
use shared::login_limit;
use shared::voices::Voices;
use storage::Store;
use tokio::sync::{mpsc, Notify};

use crate::adapters::cloud::connect::LinkOut;
use crate::adapters::http::connection::Out;

pub(crate) struct ThisComputer {
    pub(crate) home_id: String,
    pub(crate) store: Mutex<Store>,
    pub(crate) store_root: std::path::PathBuf,
    pub(crate) lan_ip: IpAddr,
    /// online cameras: their connection's sender, to tell them to stream live
    pub(crate) cameras: Mutex<HashMap<String, mpsc::Sender<Out>>>,
    pub(crate) lives: Mutex<HashMap<String, Arc<Live>>>,
    /// what the owner says to them
    pub(crate) voices: Voices,
    /// what each phone camera last said about its battery and heat
    pub(crate) power: Mutex<HashMap<String, Power>>,
    pub(crate) link: Mutex<Option<mpsc::Sender<LinkOut>>>,
    /// questions asked of the server over the link, waiting for its reply: by id
    pub(crate) asks: Mutex<HashMap<u32, tokio::sync::oneshot::Sender<Result<serde_json::Value, protocol::Reason>>>>,
    pub(crate) next_ask: std::sync::atomic::AtomicU32,
    /// videos held on a camera that someone is waiting for: their frames go straight through
    pub(crate) pulls: Mutex<HashMap<String, Vec<Waiter>>>,
    pub(crate) forward: Notify,
    /// a camera came or went: send the health report again
    pub(crate) health_changed: Notify,
    /// a camera's settings or list changed: re-check whether homecamd-recognition is wanted
    pub(crate) sight_changed: Notify,
    pub(crate) limiter: login_limit::Limiter,
    /// UTC ms
    pub(crate) started: Ms,
    /// the server it is linked to while it is in charge, and the token
    pub(crate) cloud: Mutex<Option<(String, String)>>,
    /// the home's other computers
    pub(crate) computers: crate::actions::state::computers::Computers,
    /// where it serves the app on the LAN: plain HTTP, HTTPS
    pub(crate) serves: (Option<SocketAddr>, Option<SocketAddr>),
    /// its address outside the home network (`Config::public`)
    pub(crate) public: Option<String>,
    /// the home's name (`<id>.<zone>`) and its certificate, once it has one (`names.rs`)
    pub(crate) named: Mutex<Option<(String, Arc<shared::tls::Certs>)>>,
    /// the home got another name: say it on the network
    pub(crate) renamed: Notify,
    /// the ready-made cameras this computer records
    pub(crate) wifi: crate::adapters::wifi::cameras::Wifi,
}

impl ThisComputer {
    /// The store, while the caller holds it.
    pub(crate) fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().expect("store lock")
    }
}

/// Who waits for a video pulled from a camera.
#[derive(Clone)]
pub(crate) enum Waiter {
    Viewer(mpsc::Sender<Out>),
    Server(mpsc::Sender<LinkOut>),
}
