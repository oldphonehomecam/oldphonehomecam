//! This computer's link to the server, while it is in charge of the home.

use std::collections::HashMap;
use std::sync::atomic::AtomicU32;
use std::sync::Mutex;

use tokio::sync::{mpsc, oneshot};

use crate::adapters::cloud::connect::LinkOut;

type Reply = oneshot::Sender<Result<serde_json::Value, protocol::Reason>>;

pub(crate) struct CloudLink {
    /// the open link, to send on
    pub(crate) out: Mutex<Option<mpsc::Sender<LinkOut>>>,
    /// questions asked of the server over the link, waiting for its reply: by id
    pub(crate) asks: Mutex<HashMap<u32, Reply>>,
    pub(crate) next_ask: AtomicU32,
    /// the server it is linked to, and the token
    pub(crate) linked: Mutex<Option<(String, String)>>,
    /// cloud Ed25519 public key (hex) for "Log in with your account"
    pub(crate) signing_key: Option<String>,
    /// one-time nonces waiting for a cloud statement: nonce -> expiry unix secs
    pub(crate) auth_nonces: Mutex<HashMap<String, u64>>,
    /// pending 6-digit authenticator secret while the owner enables TOTP
    pub(crate) pending_totp: Mutex<Option<String>>,
}

impl CloudLink {
    pub(crate) fn new(server: Option<(String, String)>, signing_key: Option<String>) -> Self {
        Self {
            out: Mutex::default(),
            asks: Mutex::default(),
            next_ask: AtomicU32::new(1),
            linked: Mutex::new(server),
            signing_key: signing_key.filter(|k| k.trim().len() == 64),
            auth_nonces: Mutex::default(),
            pending_totp: Mutex::default(),
        }
    }

    pub(crate) fn cloud_url(&self) -> Option<String> {
        self.linked.lock().expect("cloud").as_ref().map(|(u, _)| u.clone())
    }

    pub(crate) fn can_account_login(&self) -> bool {
        self.signing_key.is_some() && self.cloud_url().is_some()
    }
}
