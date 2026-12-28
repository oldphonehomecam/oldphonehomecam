//! What the owner says to a camera, on its way there: given a number, handed to the camera, and
//! answered when it starts to play. Nothing of it is kept. The home and the server share it.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use protocol::Msg;
use tokio::sync::oneshot;

/// a camera on a slow link gets the message within this, or it didn't work
const WAIT: Duration = Duration::from_secs(20);

type Answer = Result<(), String>;

/// Cameras are named as the caller names them, one name each.
#[derive(Default)]
pub struct Voices {
    /// cameras that said they can play it
    able: Mutex<HashSet<String>>,
    waiting: Mutex<HashMap<(String, u32), oneshot::Sender<Answer>>>,
    next: AtomicU32,
}

/// A message handed out, waiting for its camera.
pub struct Asked {
    key: (String, u32),
    answer: oneshot::Receiver<Answer>,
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
        Ok((Msg::Say { id, sound, volume: volume.min(100) }, Asked { key, answer }))
    }

    /// Whether the camera started to play it.
    pub async fn answer(&self, asked: Asked) -> Answer {
        let r = tokio::time::timeout(WAIT, asked.answer).await;
        self.waiting.lock().expect("voices lock").remove(&asked.key);
        r.ok().and_then(Result::ok).unwrap_or_else(|| Err("the camera didn't answer".into()))
    }

    /// A camera's `Msg::Said`.
    pub fn said(&self, camera: &str, id: u32, error: Option<String>) {
        let tx = self.waiting.lock().expect("voices lock").remove(&(camera.to_string(), id));
        if let Some(tx) = tx {
            // a camera's words, shown to the owner
            let _ = tx.send(error.map_or(Ok(()), |e| Err(e.chars().take(200).collect())));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_its_own_camera_answers() {
        let v = Voices::default();
        let sound = protocol::voice::encode(&[0; 160]);
        assert!(v.ask("a", sound.clone(), 70).is_err(), "it never said it can");
        v.joined("a", true);
        assert!(v.ask("a", "?".into(), 70).is_err());
        let (Msg::Say { id, volume, .. }, asked) = v.ask("a", sound.clone(), 200).unwrap() else { panic!() };
        assert_eq!(volume, 100);
        v.said("b", id, Some("not mine".into()));
        v.said("a", id, None);
        assert_eq!(v.answer(asked).await, Ok(()));
        let (Msg::Say { id, .. }, asked) = v.ask("a", sound, 70).unwrap() else { panic!() };
        v.said("a", id, Some("no speaker".into()));
        assert_eq!(v.answer(asked).await, Err("no speaker".into()));
        v.joined("a", false);
        assert!(!v.can("a"));
    }
}
