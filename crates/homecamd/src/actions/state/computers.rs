//! This computer among the home's: its key, the others it hears, those that ask to join.

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Mutex;
use std::time::Instant;

use domain::Ms;
use protocol::computer::NotIn;
use recorder::DeviceKey;
use shared::Error;
use tokio::sync::{mpsc, watch};

use crate::adapters::http::connection::Out;
use crate::config::computer::from_env::computer_name;
use crate::config::computer::settings::{Join, Times};
use crate::models::computers::Beat;

/// Fewer pieces than this to copy, and a computer has caught up (new ones keep coming).
pub(crate) const CAUGHT_UP: u64 = 20;

pub(crate) struct Live {
    /// of its present connection: messages that go before pieces
    pub(crate) say: Option<mpsc::UnboundedSender<Out>>,
    pub(crate) connection: u64,
    pub(crate) heard: Instant,
    pub(crate) heard_ms: Ms,
    /// it sent all its settings (the first beat follows them)
    pub(crate) synced: bool,
    pub(crate) beat: Beat,
}

/// One that asks to join.
pub(crate) struct Pending {
    pub(crate) name: String,
    pub(crate) code: String,
    pub(crate) yes: watch::Sender<Option<bool>>,
}

/// This computer among the home's.
pub(crate) struct Computers {
    pub(crate) key: DeviceKey,
    pub(crate) name: String,
    pub(crate) times: Times,
    /// SHA-256 of its own certificate
    pub(crate) certificate: String,
    /// where its HTTPS page is; none: it can't have others
    pub(crate) port: Option<u16>,
    pub(crate) join: Join,
    pub(crate) dir: PathBuf,
    /// its own settings say which server the home is linked to: not what another computer says
    pub(crate) own_link: bool,
    pub(crate) live: Mutex<HashMap<String, Live>>,
    pub(crate) pending: Mutex<HashMap<String, Pending>>,
    /// joining: the code to show, or why not
    pub(crate) joining: Mutex<Result<String, NotIn>>,
    /// others' addresses as they say them on the network now
    pub(crate) seen: Mutex<HashMap<String, SocketAddr>>,
    pub(crate) dialing: Mutex<HashSet<String>>,
    pub(crate) connections: AtomicU64,
    pub(crate) ready: AtomicBool,
    pub(crate) started: Instant,
    /// since when nobody is known to be in charge
    pub(crate) vacant: Mutex<Option<Instant>>,
    pub(crate) charge: watch::Sender<bool>,
}

impl Computers {
    pub(crate) fn new(
        dir: &std::path::Path,
        port: Option<u16>,
        join: Join,
        times: Times,
        alone: bool,
        own_link: bool,
    ) -> Result<Self, Error> {
        let name = computer_name();
        let certificate = std::fs::read(dir.join("computer-tls.crt")).ok().and_then(|pem| {
            use rustls::pki_types::pem::PemObject;
            rustls::pki_types::CertificateDer::from_pem_slice(&pem)
                .ok()
                .map(|c| domain::hash(&c))
        });
        let file = dir.join("computer.key");
        let key = DeviceKey::load(&file)?;
        #[cfg(unix)]
        std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        Ok(Self {
            key,
            name,
            times,
            certificate: certificate.unwrap_or_default(),
            port,
            join,
            dir: dir.into(),
            own_link,
            live: Mutex::default(),
            pending: Mutex::default(),
            joining: Mutex::new(Err(NotIn::Looking)),
            seen: Mutex::default(),
            dialing: Mutex::default(),
            connections: AtomicU64::new(1),
            ready: AtomicBool::new(false),
            started: Instant::now(),
            vacant: Mutex::new(Some(Instant::now())),
            charge: watch::Sender::new(alone),
        })
    }
}
