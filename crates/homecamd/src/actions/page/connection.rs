//! One browser connection (camera or viewer) and what comes in on it.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use protocol::{Msg, Reason, Role, Said};
use shared::receive_pieces::Inbox;
use shared::token;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;

/// A camera asked to prove its key.
pub(crate) struct Challenge {
    pub(crate) nonce: String,
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) key: String,
    /// a person started it just now: if the owner removed it, it may ask to join again
    pub(crate) asks_again: bool,
    /// it can play what the owner says
    pub(crate) talks: bool,
}

pub(crate) struct Conn {
    pub(crate) computer: Arc<ThisComputer>,
    pub(crate) tx: mpsc::Sender<Out>,
    pub(crate) caller: SocketAddr,
    /// on the home network
    pub(crate) lan: bool,
    /// set once the browser is in: a viewer after hello, a camera after its key's proof
    pub(crate) role: Option<Role>,
    pub(crate) device: String,
    pub(crate) owner: bool,
    pub(crate) challenge: Option<Challenge>,
    pub(crate) inbox: Inbox,
    /// live video sent to this viewer, by camera
    pub(crate) watching: HashMap<String, JoinHandle<()>>,
}

impl Conn {
    pub(crate) async fn say(&self, m: Msg) {
        let _ = self.tx.send(Out::Text(m.to_json())).await;
    }

    /// Tell the browser why, and end the connection (returns false, for `text`).
    pub(crate) async fn refuse(&self, reason: Reason) -> bool {
        self.say(Msg::Error { reason }).await;
        false
    }

    /// A message from the browser; false ends the connection.
    pub(crate) async fn text(&mut self, t: &str) -> bool {
        if self.role.is_none() && protocol::other_version(t) {
            return self.refuse(Reason::OtherVersion).await;
        }
        let Ok(msg) = Msg::from_json(t) else { return true };
        let can_watch = self.lan || self.owner;
        match (msg, self.role) {
            (
                Msg::Hello {
                    role,
                    camera,
                    name,
                    codecs,
                    key,
                    fresh,
                    talks,
                    ..
                },
                None,
            ) if self.challenge.is_none() => {
                let camera = Challenge {
                    nonce: token::token(),
                    id: camera.unwrap_or_default(),
                    label: name.unwrap_or_default(),
                    key: key.unwrap_or_default(),
                    asks_again: fresh,
                    talks,
                };
                return self.hello(role, &codecs, camera).await;
            }
            (Msg::Proof { sig }, None) => return self.proof(&sig).await,
            (Msg::Have { pieces }, Some(Role::Camera)) => self.have(pieces).await,
            (Msg::Power(p), Some(Role::Camera)) => {
                self.computer
                    .online
                    .power
                    .lock()
                    .expect("power lock")
                    .insert(self.device.clone(), p);
            }
            (Msg::Said(Said { id, error }), Some(Role::Camera)) => {
                self.computer.online.voices.said(&self.device, id, error);
            }
            (Msg::Query { id, query }, Some(Role::Viewer)) if can_watch => self.query(id, &query).await,
            (Msg::Watch { camera, on, .. }, Some(Role::Viewer)) if can_watch => self.watch(camera, on).await,
            (Msg::Do { id, action }, Some(_)) => self.act(id, action).await,
            (Msg::Wifi { id, what }, Some(Role::Viewer)) => self.wifi(id, what).await,
            _ => {}
        }
        true
    }
}
