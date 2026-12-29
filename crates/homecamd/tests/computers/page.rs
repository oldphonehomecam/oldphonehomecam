//! What a browser gets from a computer of the home.

use domain::Health;
use protocol::{Action, Msg, Query, Role};

use crate::computer::Computer;
use crate::socket::Ws;

impl Computer {
    /// GET a path: status and body.
    pub async fn get(&self, path: &str) -> (u16, String) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let Ok(mut s) = tokio::net::TcpStream::connect(("127.0.0.1", self.http)).await else {
            return (0, String::new());
        };
        s.write_all(
            format!(
                "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
                self.http
            )
            .as_bytes(),
        )
        .await
        .unwrap();
        let mut raw = String::new();
        s.read_to_string(&mut raw).await.unwrap();
        (raw.split(' ').nth(1).unwrap().parse().unwrap(), raw)
    }

    pub async fn status(&self) -> serde_json::Value {
        let (_, raw) = self.get("/api/status").await;
        serde_json::from_str(raw.split("\r\n\r\n").nth(1).unwrap_or("null")).unwrap_or_default()
    }

    pub async fn in_charge(&self) -> bool {
        self.status().await["in_charge"] == true
    }

    pub async fn ws(&self) -> Option<Ws> {
        tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{}/ws/view", self.http))
            .await
            .ok()
            .map(|x| Ws(x.0))
    }

    /// A viewer logged in as the owner.
    pub async fn owner(&self) -> Ws {
        let mut ws = self.ws().await.expect("its page");
        ws.say(&Msg::Hello {
            role: Role::Viewer,
            version: protocol::VERSION,
            home_id: String::new(),
            camera: Some("viewer".into()),
            name: None,
            codecs: vec!["avc1".into()],
            key: None,
            fresh: false,
            talks: false,
        })
        .await;
        assert!(matches!(ws.hear().await, Msg::Welcome { .. }));
        ws.act(Action::Login {
            password: "a long password".into(),
            code: String::new(),
        })
        .await
        .expect("the owner's password");
        ws
    }

    pub async fn health(&self) -> Health {
        self.owner().await.ask(Query::Health { home_id: "home".into() }).await
    }
}
