//! What each message from the home computer asks of the camera, as a [`Step`]: proving its key, sending
//! wanted pieces, dropping acknowledged ones, live video, the voice, and being refused or removed.

use protocol::{Msg, Reason, Say};

use crate::models::step::{Pending, Step};
use crate::services::upload::Upload;

impl<P: Pending> Upload<P> {
    /// What a message from the home computer asks of the camera.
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
            Msg::Want { hashes } => self.wanted(hashes, now),
            Msg::Ack { hashes } => self.acked(&hashes, now),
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
            Msg::Error {
                reason: Reason::CameraRemoved,
            } => Step::Removed,
            Msg::Error { reason } => Step::Refused {
                wait_s: if reason == Reason::CameraWaits { 5 } else { 20 },
                reason,
            },
            _ => Step::Nothing,
        }
    }

    /// Send the wanted pieces; those no longer in flight the camera reads again.
    fn wanted(&mut self, hashes: Vec<String>, now: f64) -> Step<P> {
        self.last_progress = now;
        Step::Send(
            hashes
                .into_iter()
                .map(|h| (h.clone(), self.inflight.get(&h).cloned()))
                .collect(),
        )
    }

    /// The home computer has these: drop each, or keep its video when the home keeps videos on the camera.
    fn acked(&mut self, hashes: &[String], now: f64) -> Step<P> {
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
}
