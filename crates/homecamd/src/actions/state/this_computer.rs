//! The home computer's state: the store, the cameras online, the link to the server, where it is
//! reached, the home's other computers.

use std::sync::{Mutex, MutexGuard};

use domain::Ms;
use shared::login_limit;
use storage::Store;
use tokio::sync::Notify;

use crate::actions::state::cloud_link::CloudLink;
use crate::actions::state::online::Online;
use crate::actions::state::reach::Reach;

pub(crate) struct ThisComputer {
    pub(crate) home_id: String,
    pub(crate) store: Mutex<Store>,
    pub(crate) store_root: std::path::PathBuf,
    /// a new piece to send on
    pub(crate) forward: Notify,
    /// the cameras connected now
    pub(crate) online: Online,
    /// the link to the server
    pub(crate) cloud: CloudLink,
    /// where it can be reached
    pub(crate) reach: Reach,
    /// a camera came or went: send the health report again
    pub(crate) health_changed: Notify,
    /// a camera's settings or list changed: re-check whether homecamd-recognition is wanted
    pub(crate) sight_changed: Notify,
    pub(crate) limiter: login_limit::Limiter,
    /// UTC ms
    pub(crate) started: Ms,
    /// the home's other computers
    pub(crate) computers: crate::actions::state::computers::Computers,
    /// the ready-made cameras this computer records
    pub(crate) wifi: crate::adapters::wifi::cameras::Wifi,
}

impl ThisComputer {
    /// The store, while the caller holds it.
    pub(crate) fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().expect("store lock")
    }
}
