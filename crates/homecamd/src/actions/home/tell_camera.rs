//! What the home computer tells its cameras: what to keep, what the owner says.

use domain::CameraRetention;
use protocol::{Msg, Reason};
use tokio::sync::mpsc;

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;

impl ThisComputer {
    /// Tell a connected camera (or all) whether to keep its videos.
    pub(crate) async fn send_camera_retention(&self, camera: Option<&str>) {
        let retention = self.retention();
        let txs: Vec<(String, mpsc::Sender<Out>)> = self
            .cameras
            .lock()
            .expect("cameras lock")
            .iter()
            .filter(|(id, _)| camera.is_none_or(|c| c == id.as_str()))
            .map(|(id, tx)| (id.clone(), tx.clone()))
            .collect();
        for (id, tx) in txs {
            let retention = self.places(&id).camera.then_some(CameraRetention {
                gb: retention.camera_gb,
                days: retention.camera_days,
            });
            let _ = tx.send(Out::Text(Msg::CameraRetention { retention }.to_json())).await;
        }
    }

    /// Play what the owner says on a camera: done once it starts to play.
    pub(crate) async fn say(&self, camera: &str, sound: String, volume: Option<u8>) -> Result<(), Reason> {
        let tx = self
            .cameras
            .lock()
            .expect("cameras lock")
            .get(camera)
            .cloned()
            .ok_or(Reason::CameraOffline)?;
        let own = self
            .store
            .lock()
            .expect("store lock")
            .camera(&self.home_id, camera)
            .ok()
            .flatten()
            .and_then(|c| c.settings.voice);
        let (msg, asked) = self
            .voices
            .ask(camera, sound, volume.or(own).unwrap_or(protocol::voice::VOLUME))?;
        // one that just went away: the wait ends by itself
        let _ = tx.send(Out::Text(msg.to_json())).await;
        self.voices.answer(asked).await
    }
}
