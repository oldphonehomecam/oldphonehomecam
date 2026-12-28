//! Live video, only while someone watches.

use bytes::Bytes;
use protocol::Msg;
use shared::live::Viewer;

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;

impl ThisComputer {
    /// Forward a live frame from `camera` only if at least one viewer is currently watching.
    pub(crate) fn publish_live(&self, camera: &str, frame: Bytes) {
        let live = self.lives.lock().expect("lives lock").get(camera).cloned();
        if let Some(live) = live {
            live.publish(frame);
        }
    }

    /// A viewer of a camera's live video; tells the camera to stream if it is the first.
    pub(crate) async fn start_watching(&self, camera: &str) -> Viewer {
        let (w, first) = {
            let mut lives = self.lives.lock().expect("lives lock");
            lives.entry(camera.to_string()).or_default().watch()
        };
        if first {
            self.tell_camera(camera, true).await;
        }
        w
    }

    pub(crate) async fn stop_watching(&self, camera: &str) {
        let last = {
            let mut lives = self.lives.lock().expect("lives lock");
            let last = lives.get(camera).is_some_and(|l| l.unwatch());
            if last {
                // drop the broadcast ring buffer once the last viewer leaves
                lives.remove(camera);
            }
            last
        };
        if last {
            self.tell_camera(camera, false).await;
        }
    }

    pub(crate) async fn tell_camera(&self, camera: &str, on: bool) {
        let tx = self.cameras.lock().expect("cameras lock").get(camera).cloned();
        if let Some(tx) = tx {
            let _ = tx
                .send(Out::Text(
                    Msg::Watch {
                        home_id: self.home_id.clone(),
                        camera: camera.into(),
                        on,
                    }
                    .to_json(),
                ))
                .await;
        }
    }
}
