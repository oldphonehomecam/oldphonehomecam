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
}

impl CloudLink {
    pub(crate) fn new(server: Option<(String, String)>) -> Self {
        Self {
            out: Mutex::default(),
            asks: Mutex::default(),
            next_ask: AtomicU32::new(1),
            linked: Mutex::new(server),
        }
    }
}
