//! The home, as the home computer on this computer says.

use std::time::Duration;

use protocol::answers::HomeStatus;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// The home computer's `/api/status` on this computer (plain HTTP/1.0, one request).
pub(crate) async fn home(port: u16) -> Option<HomeStatus> {
    let get = async {
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.ok()?;
        s.write_all(b"GET /api/status HTTP/1.0\r\nHost: localhost\r\n\r\n")
            .await
            .ok()?;
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).await.ok()?;
        let text = String::from_utf8_lossy(&buf);
        let (head, body) = text.split_once("\r\n\r\n")?;
        if !head.starts_with("HTTP/1.1 200") && !head.starts_with("HTTP/1.0 200") {
            return None;
        }
        serde_json::from_str(body).ok()
    };
    tokio::time::timeout(Duration::from_secs(2), get).await.ok().flatten()
}
