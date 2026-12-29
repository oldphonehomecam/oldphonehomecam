//! The WebSocket to the server: opened with the home's token, and what the home computer says written on it.

use std::sync::Arc;

use futures_util::stream::SplitSink;
use futures_util::SinkExt;
use shared::Error;
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::cloud::connect::{ws_url, LinkOut};

/// The link's WebSocket.
pub(crate) type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Opens the link: a WebSocket to the server, with the home's token.
pub(crate) async fn connect(
    computer: &ThisComputer,
    server: &str,
    token: &str,
    tls: Arc<rustls::ClientConfig>,
) -> Result<Socket, Error> {
    let mut req = ws_url(server, &format!("/ws/computer?home_id={}", computer.home_id)).into_client_request()?;
    req.headers_mut()
        .insert("authorization", format!("Bearer {token}").parse()?);
    let (ws, _) = tokio_tungstenite::connect_async_tls_with_config(
        req,
        None,
        false,
        Some(tokio_tungstenite::Connector::Rustls(tls)),
    )
    .await?;
    Ok(ws)
}

/// Sends what the home computer says to the server, until either side is gone.
pub(crate) async fn write(mut sink: SplitSink<Socket, Message>, mut rx: mpsc::Receiver<LinkOut>) {
    while let Some(m) = rx.recv().await {
        let m = match m {
            LinkOut::Text(t) => Message::Text(t.into()),
            LinkOut::Bin(b) => Message::Binary(b),
        };
        if sink.send(m).await.is_err() {
            break;
        }
    }
}
