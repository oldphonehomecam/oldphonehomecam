//! `/ws/view`: a browser's socket, for as long as it is open.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message as WsMsg, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::http::HeaderMap;
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use shared::receive_pieces::Inbox;
use tokio::sync::mpsc;

use crate::actions::page::connection::Conn;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::browser::browser;
use crate::adapters::http::connection::{Connection, In, Out};
use crate::adapters::network::same_network;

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
        let connection = tokio::spawn(serve(computer, Connection { rx, tx }));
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

/// One browser connection (camera or viewer), until the browser goes away or is refused.
pub(crate) async fn serve(computer: Arc<ThisComputer>, mut s: Connection) {
    let Some(In::Open { caller }) = s.rx.recv().await else {
        return;
    };
    let lan = caller.ip().is_loopback() || same_network(computer.lan_ip(), caller.ip());
    let mut c = Conn {
        computer,
        tx: s.tx,
        caller,
        lan,
        role: None,
        device: String::new(),
        owner: false,
        challenge: None,
        inbox: Inbox::default(),
        watching: HashMap::new(),
    };
    let mut charge = c.computer.computers.charge.subscribe();
    loop {
        let m = tokio::select! {
            m = s.rx.recv() => m,
            _ = charge.wait_for(|c| !*c) => None,
        };
        let Some(m) = m else { break };
        let go_on = match m {
            In::Open { .. } => true,
            In::Text(t) => c.text(&t).await,
            In::Binary(b) => {
                c.binary(b).await;
                true
            }
        };
        if !go_on {
            break;
        }
    }
    c.close().await;
}
