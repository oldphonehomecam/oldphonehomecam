//! What the owner's actions do.

use protocol::{Action, Msg};
use shared::approvals::{approved_key, removed_key};

use crate::actions::home::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;

impl ThisComputer {
    /// Apply an owner action; returns an error message on failure.
    pub(crate) async fn act(&self, action: Action) -> Result<(), String> {
        let r = match action {
            Action::Login { .. } | Action::Resume { .. } => Ok(()),
            Action::SetRetention { retention, .. } => {
                if !retention.places.somewhere(self.has_cloud()) {
                    return Err("tick at least one place to keep the video".into());
                }
                let r = self.store.lock().expect("store lock").set(
                    "retention",
                    &serde_json::to_string(&retention).expect("retention serializes"),
                );
                self.send_camera_retention(None).await;
                r
            }
            Action::SetCamera { camera, name, settings } => {
                if settings.places.is_some_and(|p| !p.somewhere(self.has_cloud())) {
                    return Err("tick at least one place to keep this camera's video".into());
                }
                let r = self
                    .store
                    .lock()
                    .expect("store lock")
                    .upsert_camera(&self.home_id, &camera, &name, Some(&settings), None)
                    .map(|_| ());
                if r.is_ok() {
                    self.sight_changed.notify_one();
                    // a connected camera gets its new settings at once
                    let tx = self.cameras.lock().expect("cameras lock").get(&camera).cloned();
                    if let Some(tx) = tx {
                        let w = Msg::Welcome {
                            home_id: self.home_id.clone(),
                            home_name: self.get("home_name").unwrap_or_default(),
                            tz: self.get("home_tz").unwrap_or_default(),
                            owner: false,
                            settings: Some(settings),
                            codecs: self.codecs(),
                            hour12: self.hour12(),
                        };
                        let _ = tx.send(Out::Text(w.to_json())).await;
                    }
                    self.send_camera_retention(Some(&camera)).await;
                }
                r
            }
            Action::RemoveCamera { camera } => {
                self.wifi.remove(&camera).await;
                let r = {
                    let mut st = self.store.lock().expect("store lock");
                    let _ = st.delete_key(&approved_key(&camera));
                    let _ = st.set(&removed_key(&camera), "1");
                    st.remove_camera(&self.home_id, &camera)
                };
                // and off it goes: it has to be approved again to come back
                let connection = self.cameras.lock().expect("cameras lock").remove(&camera);
                if let Some(tx) = connection {
                    let _ = tx
                        .send(Out::Text(
                            Msg::Error {
                                message: "the owner removed this camera".into(),
                            }
                            .to_json(),
                        ))
                        .await;
                }
                self.sight_changed.notify_one();
                r
            }
            Action::ApproveCamera { camera } => {
                let r = self.store.lock().expect("store lock").set(&approved_key(&camera), "1");
                self.sight_changed.notify_one();
                r
            }
            Action::Computer { computer, what, .. } => return self.act_on_computer(&computer, what),
            Action::Say {
                camera, sound, volume, ..
            } => return self.say(&camera, sound, volume).await,
            Action::DeleteRecording { camera, recording, .. } => {
                let r = self.forget(&camera, &recording, true).await;
                self.announce_cameras().await;
                return r;
            }
        };
        self.announce_cameras().await;
        r.map_err(|e| e.to_string())
    }
}
