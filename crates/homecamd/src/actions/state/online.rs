//! The cameras connected to this computer now: how to reach each, its live video, what the owner
//! says to it, its battery and heat, and its videos someone is waiting for.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use domain::Power;
use shared::live::Live;
use shared::voices::Voices;
use tokio::sync::mpsc;

use crate::adapters::cloud::connect::LinkOut;
use crate::adapters::http::connection::Out;

#[derive(Default)]
pub(crate) struct Online {
    /// each online camera's connection: to tell it to stream live
    pub(crate) senders: Mutex<HashMap<String, mpsc::Sender<Out>>>,
    pub(crate) lives: Mutex<HashMap<String, Arc<Live>>>,
    /// what the owner says to them
    pub(crate) voices: Voices,
    /// what each phone camera last said about its battery and heat
    pub(crate) power: Mutex<HashMap<String, Power>>,
    /// videos held on a camera that someone is waiting for: their frames go straight through
    pub(crate) pulls: Mutex<HashMap<String, Vec<Waiter>>>,
}

impl Online {
    /// Each online camera's connection, while the caller holds them.
    pub(crate) fn senders(&self) -> MutexGuard<'_, HashMap<String, mpsc::Sender<Out>>> {
        self.senders.lock().expect("cameras lock")
    }

    /// The connection of a camera, if it is online.
    pub(crate) fn sender(&self, camera: &str) -> Option<mpsc::Sender<Out>> {
        self.senders().get(camera).cloned()
    }

    /// The cameras online now.
    pub(crate) fn ids(&self) -> Vec<String> {
        self.senders().keys().cloned().collect()
    }
}

/// Who waits for a video pulled from a camera.
#[derive(Clone)]
pub(crate) enum Waiter {
    Viewer(mpsc::Sender<Out>),
    Server(mpsc::Sender<LinkOut>),
}
