//! The camera's side of the exchange with its home computer, without I/O, so every camera (browser,
//! Android, Linux) follows the same rules. After the home computer's welcome, offer what the outbox holds
//! (40 pieces at a time, at most every 2 s, while nothing is in flight); send what the home computer
//! wants; on its ack, drop each piece, or keep its video when the home keeps videos on the camera;
//! offer again if the home computer goes quiet for a minute. The camera does the I/O for each [`Step`].

use std::collections::HashMap;

use domain::CameraRetention;
use protocol::{Msg, Say};

use crate::models::step::{Pending, Step};

/// One connection's state. Times are seconds on any steady clock.
pub struct Upload<P> {
    /// offered and not yet acknowledged, by hash
    inflight: HashMap<String, P>,
    last_offer: Option<f64>,
    /// the home computer's last sign of taking pieces
    last_progress: f64,
    pub(crate) welcomed: bool,
    /// keep sent videos for the home (the home computer says so on each connect)
    pub(super) retention: Option<CameraRetention>,
}

impl<P: Pending> Upload<P> {
    pub fn new(now: f64) -> Self {
        Self {
            inflight: HashMap::new(),
            last_offer: None,
            last_progress: now,
            welcomed: false,
            retention: None,
        }
    }

    pub const fn welcomed(&self) -> bool {
        self.welcomed
    }

    /// Is it time to offer more? Then read the outbox's ready pieces and call [`Self::offer`].
    /// Also starts over when the home computer went quiet with pieces in flight.
    pub fn due(&mut self, now: f64) -> bool {
        let due = self.welcomed && self.inflight.is_empty() && self.last_offer.is_none_or(|t| now - t > 2.0);
        if due {
            self.last_offer = Some(now);
        }
        if !self.inflight.is_empty() && now - self.last_progress > 60.0 {
            self.inflight.clear(); // the home computer went quiet: offer again
        }
        due
    }

    /// The offer of the first 40 ready pieces, if there are any.
    pub fn offer(&mut self, ready: Vec<P>, now: f64) -> Option<Msg> {
        let batch: Vec<P> = ready.into_iter().take(40).collect();
        if batch.is_empty() {
            return None;
        }
        let pieces = batch.iter().map(|p| p.piece().clone()).collect();
        self.inflight = batch.into_iter().map(|p| (p.piece().hash.clone(), p)).collect();
        self.last_progress = now;
        Some(Msg::Have { pieces })
    }

    /// A wanted piece could not be read: it is no longer in flight.
    pub fn lost(&mut self, hash: &str) {
        self.inflight.remove(hash);
    }

    pub fn on_message(&mut self, m: Msg, now: f64) -> Step<P> {
        match m {
            Msg::Challenge { nonce } => Step::Prove(nonce),
            Msg::Welcome {
                home_name,
                settings,
                codecs,
                ..
            } => {
                self.welcomed = true;
                Step::Welcome {
                    home_name,
                    settings,
                    codecs,
                }
            }
            Msg::Want { hashes } => {
                self.last_progress = now;
                Step::Send(
                    hashes
                        .into_iter()
                        .map(|h| (h.clone(), self.inflight.get(&h).cloned()))
                        .collect(),
                )
            }
            Msg::Ack { hashes } => {
                self.last_progress = now;
                let pieces = hashes
                    .iter()
                    .filter_map(|h| self.inflight.remove(h))
                    .map(|p| {
                        let keep = self.retention.is_some() && p.piece().kind.is_video();
                        (p, keep)
                    })
                    .collect();
                Step::Done {
                    pieces,
                    prune: self.retention,
                }
            }
            Msg::CameraRetention { retention } => {
                self.retention = retention;
                Step::Nothing
            }
            Msg::Home { certificates } => Step::Home(certificates),
            Msg::Watch { on, .. } => Step::Live(on),
            Msg::Say(Say { id, sound, volume }) => {
                protocol::voice::decode(&sound).map_or(Step::Nothing, |pcm| Step::Say { id, volume, pcm })
            }
            Msg::Forget { recording, .. } => {
                self.inflight
                    .retain(|_, p| p.piece().recording.as_deref() != Some(recording.as_str()));
                Step::Forget(recording)
            }
            Msg::Replaced => Step::Replaced,
            Msg::Error { message } if message.contains("removed this camera") => Step::Removed,
            Msg::Error { message } if message.contains("approve") => Step::Refused {
                status: "waiting for the owner to approve this camera (on the watch page)".into(),
                approving: true,
                wait_s: 5,
            },
            Msg::Error { message } => Step::Refused {
                status: format!("the home computer refused: {message}"),
                approving: false,
                wait_s: 20,
            },
            _ => Step::Nothing,
        }
    }
}
