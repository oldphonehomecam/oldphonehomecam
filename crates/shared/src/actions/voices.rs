//! What the owner says to a camera, on its way there: given a number, handed to the camera, and answered
//! when it starts to play. Nothing of it is kept. The home and the server share it.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use protocol::{Msg, Say};
use tokio::sync::oneshot;

/// a camera on a slow link gets the message within this, or it didn't work
pub(crate) const WAIT: Duration = Duration::from_secs(20);

pub(crate) type Answer = Result<(), String>;

/// Cameras are named as the caller names them, one name each.
#[derive(Default)]
pub struct Voices {
    /// cameras that said they can play it
    pub(crate) able: Mutex<HashSet<String>>,
    pub(crate) waiting: Mutex<HashMap<(String, u32), oneshot::Sender<Answer>>>,
    pub(crate) next: AtomicU32,
}

/// A message handed out, waiting for its camera.
pub struct Asked {
    pub(crate) key: (String, u32),
    pub(crate) answer: oneshot::Receiver<Answer>,
}

impl Voices {
    /// A camera connected.
    pub fn joined(&self, camera: &str, talks: bool) {
        let mut able = self.able.lock().expect("voices lock");
        if talks {
            able.insert(camera.into());
        } else {
            able.remove(camera);
        }
    }

    /// Could it play a message when it last connected?
    pub fn can(&self, camera: &str) -> bool {
        self.able.lock().expect("voices lock").contains(camera)
    }

    /// The message to send to the camera, and what to wait for ([`Self::answer`]) after that.
    pub fn ask(&self, camera: &str, sound: String, volume: u8) -> Result<(Msg, Asked), String> {
        if protocol::voice::decode(&sound).is_none() {
            return Err("that isn't a voice message of at most 30 seconds".into());
        }
        if !self.can(camera) {
            return Err("this camera can't play sound".into());
        }
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, answer) = oneshot::channel();
        let key = (camera.to_string(), id);
        self.waiting.lock().expect("voices lock").insert(key.clone(), tx);
        Ok((
            Msg::Say(Say {
                id,
                sound,
                volume: volume.min(100),
            }),
            Asked { key, answer },
        ))
    }

    /// Whether the camera started to play it.
    pub async fn answer(&self, asked: Asked) -> Answer {
        let r = tokio::time::timeout(WAIT, asked.answer).await;
        self.waiting.lock().expect("voices lock").remove(&asked.key);
        r.ok()
            .and_then(Result::ok)
            .unwrap_or_else(|| Err("the camera didn't answer".into()))
    }

    /// A camera's `Msg::Said`.
    pub fn said(&self, camera: &str, id: u32, error: Option<String>) {
        let tx = self
            .waiting
            .lock()
            .expect("voices lock")
            .remove(&(camera.to_string(), id));
        if let Some(tx) = tx {
            // a camera's words, shown to the owner
            let _ = tx.send(error.map_or(Ok(()), |e| Err(e.chars().take(200).collect())));
        }
    }
}
