//! What a viewer asks a store.

use crate::adapters::store::client::{Client, LiveFn};
use crate::models::res::Res;
use domain::HomeInfo;
use protocol::{Action, Msg, Query};
use serde::de::DeserializeOwned;

impl Client {
    /// The homes and their cameras.
    pub async fn homes(&self) -> Res<Vec<HomeInfo>> {
        let early = self.early.borrow_mut().take();
        match early {
            Some(rx) => serde_json::from_value(Self::answer(rx).await?).map_err(|e| e.to_string()),
            None => self.query(Query::Homes).await,
        }
    }

    pub async fn query<T: DeserializeOwned>(&self, q: Query) -> Res<T> {
        let v = self.request(|id| Msg::Query { id, query: q }).await?;
        serde_json::from_value(v).map_err(|e| e.to_string())
    }

    pub async fn act(&self, action: Action) -> Res<()> {
        self.act_for(action).await.map(|_| ())
    }

    /// An owner action and what it replied with.
    pub async fn act_for(&self, action: Action) -> Res<serde_json::Value> {
        self.request(|id| Msg::Do { id, action }).await
    }

    /// About Wi-Fi cameras, at home.
    pub async fn wifi<T: DeserializeOwned>(&self, what: protocol::WifiAct) -> Res<T> {
        serde_json::from_value(self.request(|id| Msg::Wifi { id, what }).await?).map_err(|e| e.to_string())
    }

    /// The home this connection's home computer serves (empty through the server).
    pub fn home_id(&self) -> String {
        match &*self.welcome.borrow() {
            Some(Msg::Welcome { home_id, .. }) => home_id.clone(),
            _ => String::new(),
        }
    }

    /// Watch a camera live: `on_frame` gets every live frame (header, payload).
    pub fn watch(&self, home_id: &str, camera: &str, on_frame: Option<LiveFn>) {
        let key = format!("{home_id}/{camera}");
        let on = on_frame.is_some();
        match on_frame {
            Some(f) => self.live.borrow_mut().insert(key, f),
            None => self.live.borrow_mut().remove(&key),
        };
        let _ = self.link.send(&Msg::Watch {
            home_id: home_id.into(),
            camera: camera.into(),
            on,
        });
    }

    /// End the connection: its link closes, and with it the routing of what comes back.
    pub fn close(&self) {
        self.link.close();
    }

    /// Talking to the home computer (which names its home), not the server.
    pub fn is_lan(&self) -> bool {
        !self.home_id().is_empty()
    }
}
