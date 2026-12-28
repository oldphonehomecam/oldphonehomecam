//! Keeps the link to the server: connects again when it drops, waiting longer each time.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use protocol::Msg;
use shared::Error;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

use crate::actions::cloud::link::Link;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::cloud::connect::{client_tls, ws_url, LinkOut};

/// Stay linked to `server` for good: link, and after a drop link again (1 s, doubling to 30 s;
/// back to 1 s after a link that lasted a minute).
pub(crate) async fn keep_linked(
    computer: Arc<ThisComputer>,
    server: String,
    token: String,
    ca: Option<std::path::PathBuf>,
) -> Result<(), Error> {
    let tls = Arc::new(client_tls(ca.as_deref())?);
    let mut backoff = 1;
    loop {
        let started = Instant::now();
        match link(&computer, &server, &token, tls.clone()).await {
            Ok(()) => eprintln!("homecamd: cloud link closed"),
            Err(e) => eprintln!("homecamd: cloud link: {e}"),
        }
        *computer.cloud.out.lock().expect("link lock") = None;
        if started.elapsed() > Duration::from_secs(60) {
            backoff = 1;
        }
        tokio::time::sleep(Duration::from_secs(backoff)).await;
        backoff = (backoff * 2).min(30);
    }
}

/// One link, until it drops.
pub(crate) async fn link(
    computer: &Arc<ThisComputer>,
    server: &str,
    token: &str,
    tls: Arc<rustls::ClientConfig>,
) -> Result<(), Error> {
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
    eprintln!("homecamd: linked to {server}");
    let (mut sink, stream) = ws.split();
    let (tx, mut rx) = mpsc::channel::<LinkOut>(64);
    let writer = tokio::spawn(async move {
        while let Some(m) = rx.recv().await {
            let m = match m {
                LinkOut::Text(t) => Message::Text(t.into()),
                LinkOut::Bin(b) => Message::Binary(b),
            };
            if sink.send(m).await.is_err() {
                break;
            }
        }
    });
    *computer.cloud.out.lock().expect("link lock") = Some(tx.clone());
    computer.announce_cameras().await;
    for m in computer.recent_forgets(None) {
        let _ = tx.send(LinkOut::Text(m)).await;
    }
    // how the home is doing, for the health page outside: now, once a minute, and when a
    // camera comes or goes (after a home computer restart they reconnect within seconds)
    let (a, tx2) = (computer.clone(), tx.clone());
    let reporter = tokio::spawn(async move {
        loop {
            if tx2
                .send(LinkOut::Text(Msg::Health(a.health()).to_json()))
                .await
                .is_err()
            {
                break;
            }
            tokio::select! {
                () = tokio::time::sleep(Duration::from_secs(60)) => {}
                () = a.health_changed.notified() => {}
            }
        }
    });
    let mut l = Link {
        computer,
        tx,
        inflight: HashSet::new(),
        progress: Instant::now(),
        announced: Instant::now(),
        relays: HashMap::new(),
    };
    let result = l.run(stream).await;
    for (camera, h) in l.relays {
        h.abort();
        computer.stop_watching(&camera).await;
    }
    reporter.abort();
    writer.abort();
    result
}
