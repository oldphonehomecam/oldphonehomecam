//! What the home computer tells and asks the server.

use protocol::{Cameras, Msg};

use crate::actions::home::this_computer::ThisComputer;
use crate::adapters::cloud::connect::LinkOut;

impl ThisComputer {
    /// Ask the server a question about this home (a day recap: only the server makes them); an
    /// error when it isn't linked or doesn't answer within 10 s.
    pub(crate) async fn ask_cloud(&self, query: protocol::Query) -> Result<serde_json::Value, String> {
        let tx = self
            .link
            .lock()
            .expect("link lock")
            .clone()
            .ok_or("not linked to the cloud")?;
        let id = self.next_ask.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (done, answer) = tokio::sync::oneshot::channel();
        self.asks.lock().expect("asks lock").insert(id, done);
        let r = async {
            tx.send(LinkOut::Text(Msg::Query { id, query }.to_json()))
                .await
                .map_err(|_| "the cloud link closed".to_string())?;
            match tokio::time::timeout(std::time::Duration::from_secs(10), answer).await {
                Ok(Ok(r)) => r,
                Ok(Err(_)) => Err("the cloud link closed".into()),
                Err(_) => Err("the cloud didn't answer".into()),
            }
        }
        .await;
        self.asks.lock().expect("asks lock").remove(&id);
        r
    }

    pub(crate) async fn to_cloud(&self, m: LinkOut) {
        let link = self.link.lock().expect("link lock").clone();
        if let Some(l) = link {
            let _ = l.send(m).await;
        }
    }

    pub(crate) async fn announce_cameras(&self) {
        let info = self.home_info();
        self.to_cloud(LinkOut::Text(
            Msg::Cameras(Cameras {
                cameras: info.cameras,
                codecs: info.codecs,
                retention: info.retention,
            })
            .to_json(),
        ))
        .await;
    }
}
