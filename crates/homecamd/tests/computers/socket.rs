//! A browser's or a phone's connection to the home.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use protocol::{Action, Msg, Query, Reason};
use tokio_tungstenite::tungstenite::Message;

/// Open, until one of the two hangs up.
pub struct Ws(pub tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>);

impl Ws {
    pub async fn say(&mut self, m: &Msg) {
        self.0.send(Message::Text(m.to_json().into())).await.unwrap();
    }

    pub async fn hear(&mut self) -> Msg {
        loop {
            match tokio::time::timeout(Duration::from_secs(5), self.0.next())
                .await
                .expect("an answer")
                .expect("open")
                .expect("no error")
            {
                Message::Text(t) => return Msg::from_json(&t).unwrap(),
                Message::Close(_) => panic!("it hung up"),
                _ => {}
            }
        }
    }

    pub async fn reply(&mut self) -> Result<serde_json::Value, Reason> {
        loop {
            if let Msg::Reply { ok, error, data, .. } = self.hear().await {
                return if ok { Ok(data) } else { Err(error.expect("why not")) };
            }
        }
    }

    pub async fn act(&mut self, action: Action) -> Result<serde_json::Value, Reason> {
        self.say(&Msg::Do { id: 1, action }).await;
        self.reply().await
    }

    pub async fn ask<T: serde::de::DeserializeOwned>(&mut self, query: Query) -> T {
        self.say(&Msg::Query { id: 1, query }).await;
        serde_json::from_value(self.reply().await.unwrap()).unwrap()
    }
}
