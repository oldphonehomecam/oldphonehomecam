//! What a viewer asks: recordings, live video.

use protocol::{Msg, Query, Reason};
use shared::{answer_query, send_pieces};

use crate::actions::page::connection::Conn;
use crate::actions::state::this_computer::Waiter;
use crate::adapters::http::connection::Out;

impl Conn {
    pub(crate) async fn query(&self, id: u32, query: &Query) {
        let computer = &self.computer;
        let reply = match query {
            Query::Homes => Ok(serde_json::to_value(vec![computer.home_info()]).expect("homes serialize")),
            Query::Health { .. } => Ok(serde_json::to_value(computer.health()).expect("health serializes")),
            // only the server makes them: asked through the link when there is one
            Query::DayRecap { .. } => computer.ask_cloud(query.clone()).await,
            Query::Fetch { hash } => {
                match send_pieces::stream_piece(&computer.store, hash, self.tx.clone(), Out::Binary).await {
                    Ok(true) => Ok(serde_json::Value::Null),
                    Ok(false) => computer
                        .pull(hash, Waiter::Viewer(self.tx.clone()))
                        .await
                        .map(|()| serde_json::Value::Null),
                    Err(e) => Err(Reason::failed(e)),
                }
            }
            q => answer_query::query(&computer.store, q),
        };
        self.say(Msg::reply(id, reply)).await;
    }

    /// Start or stop sending a camera's live video to this viewer.
    pub(crate) async fn watch(&mut self, camera: String, on: bool) {
        if let Some(h) = self.watching.remove(&camera) {
            h.abort();
            self.computer.stop_watching(&camera).await;
        }
        if on {
            let mut w = self.computer.start_watching(&camera).await;
            let tx = self.tx.clone();
            self.watching.insert(
                camera,
                tokio::spawn(async move {
                    while let Some(f) = w.next().await {
                        if tx.send(Out::Binary(f)).await.is_err() {
                            break;
                        }
                    }
                }),
            );
        }
    }
}
