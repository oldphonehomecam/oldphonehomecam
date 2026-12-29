//! `/ws/view`: a browser's socket, for as long as it is open.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message as WsMsg, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::http::HeaderMap;
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;

use crate::actions::page::serve_browser::serve_browser;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::browser::browser;
use crate::adapters::http::connection::{Connection, In, Out};

/// Opens the socket, and passes what comes and goes between it and the browser's connection.
pub(crate) async fn view(
    State(computer): State<Arc<ThisComputer>>,
    ConnectInfo(caller): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let caller = browser(computer.reach.public.is_some(), caller, &headers);
    ws.on_upgrade(move |sock| async move {
        let (mut sink, mut stream) = sock.split();
        let (in_tx, rx) = mpsc::channel(64);
        let (tx, mut out_rx) = mpsc::channel::<Out>(64);
        let _ = in_tx.send(In::Open { caller }).await;
        let connection = tokio::spawn(serve_browser(computer, Connection { rx, tx }));
        let writer = tokio::spawn(async move {
            while let Some(m) = out_rx.recv().await {
                let m = match m {
                    Out::Text(t) => WsMsg::Text(t.into()),
                    Out::Binary(b) => WsMsg::Binary(b),
                };
                if sink.send(m).await.is_err() {
                    return;
                }
            }
            // a proper goodbye: a camera then comes back in 2 s, where a cut line makes it wait 10
            let _ = sink.send(WsMsg::Close(None)).await;
        });
        // until the browser goes, or this end is done (another computer takes over)
        loop {
            let m = tokio::select! {
                m = stream.next() => m,
                () = in_tx.closed() => break,
            };
            let Some(Ok(m)) = m else { break };
            let m = match m {
                WsMsg::Text(t) => In::Text(t.to_string()),
                WsMsg::Binary(b) => In::Binary(b),
                WsMsg::Close(_) => break,
                _ => continue,
            };
            if in_tx.send(m).await.is_err() {
                break;
            }
        }
        drop(in_tx);
        let _ = connection.await;
        let stop = writer.abort_handle();
        if tokio::time::timeout(Duration::from_secs(1), writer).await.is_err() {
            stop.abort();
        }
    })
}
