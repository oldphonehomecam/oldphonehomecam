//! What a camera sends: pieces for the store, live video, and that it goes.

use bytes::Bytes;
use protocol::{Msg, Role};
use shared::clock::now_ms;

use crate::actions::page::connection::Conn;

impl Conn {
    /// What the camera has: want what the store lacks, acknowledge the rest.
    pub(crate) async fn have(&mut self, pieces: Vec<domain::Piece>) {
        let computer = &self.computer;
        let (home_id, camera) = (computer.home_id.clone(), self.device.clone());
        // video kept on the camera only: listed here, the bytes stay there
        let places = computer.places(&camera);
        let on_camera_only = !places.home && !places.cloud;
        let (want, ack) = self.inbox.have(
            &computer.store,
            pieces,
            |p| p.home_id == home_id && p.camera == camera && !p.kind.is_recap(),
            |_| on_camera_only,
        );
        if !want.is_empty() {
            self.say(Msg::Want { hashes: want }).await;
        }
        if !ack.is_empty() {
            self.say(Msg::Ack { hashes: ack }).await;
        }
    }

    /// A binary frame from a camera: live video, a pulled video's, or a piece for the store.
    pub(crate) async fn binary(&mut self, b: Bytes) {
        if self.role != Some(Role::Camera) {
            return;
        }
        let computer = &self.computer;
        let Some((h, payload)) = protocol::decode_bin(&b) else {
            return;
        };
        if h.id.starts_with("live/") {
            computer.publish_live(&self.device, b);
            return;
        }
        if computer.pulled_frame(&h, payload.len(), &b).await {
            return;
        }
        match self.inbox.take_frame(&h, payload) {
            Ok(Some((piece, bytes))) => {
                let hash = piece.hash.clone();
                let a = computer.clone();
                let res = tokio::task::spawn_blocking(move || -> Result<(), String> {
                    let prepared =
                        storage::Store::prepare_put(&a.store_root, &piece, &bytes).map_err(|e| e.to_string())?;
                    a.store
                        .lock()
                        .expect("store lock")
                        .commit_put(prepared)
                        .map_err(|e| e.to_string())?;
                    Ok(())
                })
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);
                match res {
                    Ok(()) => {
                        self.say(Msg::Ack { hashes: vec![hash] }).await;
                        computer.forward.notify_one();
                    }
                    Err(e) => eprintln!("homecamd: camera {}: {e}", self.device),
                }
            }
            Ok(None) => {}
            Err(e) => eprintln!("homecamd: camera {}: {e}", self.device),
        }
    }

    /// The browser went away: stop its live video; a camera goes offline (last seen now).
    pub(crate) async fn close(self) {
        let computer = &self.computer;
        for (camera, h) in self.watching {
            h.abort();
            computer.stop_watching(&camera).await;
        }
        if self.role != Some(Role::Camera) {
            return;
        }
        {
            let mut cameras = computer.cameras.lock().expect("cameras lock");
            if cameras.get(&self.device).is_some_and(|t| t.same_channel(&self.tx)) {
                cameras.remove(&self.device);
                computer.health_changed.notify_one();
            }
        }
        {
            // last seen now (unless the owner removed it meanwhile)
            let mut st = computer.store.lock().expect("store lock");
            if let Some(c) = st.camera(&computer.home_id, &self.device).ok().flatten() {
                let _ = st.upsert_camera(&computer.home_id, &self.device, &c.name, None, Some(now_ms()));
            }
        }
        eprintln!("homecamd: camera {} disconnected", self.device);
        computer.announce_cameras().await;
    }
}
