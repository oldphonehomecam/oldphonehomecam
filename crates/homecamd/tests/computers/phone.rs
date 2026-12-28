//! A phone that is a camera of the home.

use std::path::Path;

use domain::{Kind, Piece};
use futures_util::SinkExt;
use protocol::{Msg, Role};
use recorder::DeviceKey;
use tokio_tungstenite::tungstenite::Message;

use crate::computer::Computer;
use crate::socket::Ws;

/// A phone with its key.
pub struct Phone {
    pub key: DeviceKey,
}

impl Phone {
    pub fn new(dir: &Path) -> Self {
        Self {
            key: DeviceKey::load(&dir.join("phone.key")).unwrap(),
        }
    }

    /// Connect; the answer to its proof.
    pub async fn connect(&self, c: &Computer) -> (Ws, Msg) {
        let mut ws = c.ws().await.expect("a computer in charge");
        ws.say(&Msg::Hello {
            role: Role::Camera,
            version: protocol::VERSION,
            home_id: "home".into(),
            camera: Some(self.key.id.clone()),
            name: Some("Porch".into()),
            codecs: vec![],
            key: Some(self.key.public.clone()),
            fresh: false,
            talks: false,
        })
        .await;
        let Msg::Challenge { nonce } = ws.hear().await else {
            panic!("a challenge")
        };
        ws.say(&Msg::Proof {
            sig: self.key.sign(&nonce).unwrap(),
        })
        .await;
        let m = ws.hear().await;
        (ws, m)
    }

    /// Send a video of one chunk; its hash.
    pub async fn records(&self, ws: &mut Ws, start: i64) -> String {
        let id = format!("p{start}");
        let rec = serde_json::json!({ "id": id, "home_id": "home", "camera": self.key.id, "start": start, "end": start + 5000, "open": false, "rev": 1, "kind": "motion", "peak_pct": 5.0, "moving_frames": 9, "boxes": [] }).to_string();
        let chunk = format!("video of {start}").repeat(20_000);
        let mut last = String::new();
        for (kind, bytes) in [(Kind::Recording, rec.as_bytes()), (Kind::Chunk, chunk.as_bytes())] {
            let p = Piece::new("home", &self.key.id, kind, start, start + 2000, Some(&id), 1, bytes);
            last.clone_from(&p.hash);
            ws.say(&Msg::Have {
                pieces: vec![p.clone()],
            })
            .await;
            loop {
                match ws.hear().await {
                    Msg::Want { .. } => break,
                    Msg::Error { message } => panic!("{message}"),
                    _ => {}
                }
            }
            for f in protocol::piece_frames(&p.hash, bytes) {
                ws.0.send(Message::Binary(f.into())).await.unwrap();
            }
            while !matches!(ws.hear().await, Msg::Ack { .. }) {}
        }
        last
    }
}
