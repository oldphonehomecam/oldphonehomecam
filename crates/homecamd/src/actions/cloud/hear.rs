//! What the server says.

use std::time::Instant;

use protocol::{Action, Msg, Reason, Role};
use storage::safe_id;

use crate::actions::cloud::link::Link;
use crate::adapters::cloud::connect::LinkOut;

impl Link<'_> {
    pub(crate) async fn on_message(&mut self, msg: Msg) {
        let computer = self.computer;
        match msg {
            Msg::Hello {
                role: Role::Viewer,
                camera: Some(device),
                codecs,
                ..
            } if safe_id(&device) => computer.saw_viewer(&device, &codecs),
            Msg::Welcome {
                home_name, tz, hour12, ..
            } => computer.set_home(&home_name, &tz, hour12),
            Msg::Want { hashes } => self.send_pieces(hashes).await,
            Msg::Forget { camera, recording } if safe_id(&camera) => {
                if let Err(e) = computer.forget(&camera, &recording, false).await {
                    eprintln!("homecamd: deleting {camera}/{recording}: {e}");
                }
            }
            Msg::Ack { hashes } => {
                self.progress = Instant::now();
                for h in &hashes {
                    self.inflight.remove(h);
                }
                let _ = computer.store().forwarding().sent(&hashes);
                computer.tell_sent(&hashes);
                computer.forward.notify_one();
            }
            Msg::Watch { camera, on, .. } => self.watch(camera, on).await,
            // the server's answer to a question this home computer asked (`ThisComputer::ask_cloud`)
            Msg::Reply { id, ok, error, data } => {
                let done = computer.cloud.asks.lock().expect("asks lock").remove(&id);
                if let Some(done) = done {
                    let _ = done.send(if ok {
                        Ok(data)
                    } else {
                        Err(error.unwrap_or(Reason::Unknown))
                    });
                }
            }
            Msg::Do { id, action } => {
                // answered once the camera plays it: the rest goes on meanwhile
                let waits = matches!(action, Action::Say { .. });
                let (computer, tx) = (computer.clone(), self.tx.clone());
                let run = async move {
                    let r = computer.act(action).await;
                    let _ = tx
                        .send(LinkOut::Text(
                            Msg::reply(id, r.map(|()| serde_json::Value::Null)).to_json(),
                        ))
                        .await;
                };
                if waits {
                    tokio::spawn(run);
                } else {
                    run.await;
                }
            }
            // including retired Msg::Owner (the home keeps its own password, docs/SIGN-IN.md)
            _ => {}
        }
    }

    /// Start or stop relaying a camera's live video to the server.
    pub(crate) async fn watch(&mut self, camera: String, on: bool) {
        if let Some(h) = self.relays.remove(&camera) {
            h.abort();
            self.computer.stop_watching(&camera).await;
        }
        if on {
            let mut w = self.computer.start_watching(&camera).await;
            let tx = self.tx.clone();
            self.relays.insert(
                camera,
                tokio::spawn(async move {
                    while let Some(f) = w.next().await {
                        if tx.send(LinkOut::Bin(f)).await.is_err() {
                            break;
                        }
                    }
                }),
            );
        }
    }
}
