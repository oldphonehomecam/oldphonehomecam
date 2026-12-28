//! The home computer's link to the server: it connects out, offers every piece the server lacks (have,
//! want, ack), reports health, relays live video and pulled videos for outside viewers, and applies
//! the owner's actions and deletes that come from outside, and asks the server what only it has
//! (a day recap). It reconnects with a backoff.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, Stream, StreamExt};
use protocol::{Action, Msg, Role};
use storage::db::safe_id;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::{self, Message};

use super::this_computer::{LinkOut, ThisComputer, Waiter};
use super::Error;
use crate::common::sync;

/// Stay linked to `server` for good: link, and after a drop link again (1 s, doubling to 30 s;
/// back to 1 s after a link that lasted a minute).
pub(super) async fn keep_linked(computer: Arc<ThisComputer>, server: String, token: String, ca: Option<std::path::PathBuf>) -> Result<(), Error> {
    let tls = Arc::new(client_tls(ca.as_deref())?);
    let mut backoff = 1;
    loop {
        let started = Instant::now();
        match link(&computer, &server, &token, tls.clone()).await {
            Ok(()) => eprintln!("homecamd: cloud link closed"),
            Err(e) => eprintln!("homecamd: cloud link: {e}"),
        }
        *computer.link.lock().expect("link lock") = None;
        if started.elapsed() > Duration::from_secs(60) {
            backoff = 1;
        }
        tokio::time::sleep(Duration::from_secs(backoff)).await;
        backoff = (backoff * 2).min(30);
    }
}

pub(super) fn client_tls(ca: Option<&std::path::Path>) -> Result<rustls::ClientConfig, Error> {
    use rustls::pki_types::pem::PemObject;
    let mut roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    if let Some(ca) = ca {
        for c in rustls::pki_types::CertificateDer::pem_file_iter(ca)? {
            roots.add(c?)?;
        }
    }
    Ok(rustls::ClientConfig::builder_with_provider(crate::common::acme::provider()).with_safe_default_protocol_versions()?.with_root_certificates(roots).with_no_client_auth())
}

fn ws_url(server: &str, path: &str) -> String {
    let s = server.trim_end_matches('/');
    let s = s.strip_prefix("https://").map(|r| format!("wss://{r}")).or_else(|| s.strip_prefix("http://").map(|r| format!("ws://{r}"))).unwrap_or_else(|| s.to_string());
    format!("{s}{path}")
}

/// One link, until it drops.
async fn link(computer: &Arc<ThisComputer>, server: &str, token: &str, tls: Arc<rustls::ClientConfig>) -> Result<(), Error> {
    let mut req = ws_url(server, &format!("/ws/computer?home_id={}", computer.home_id)).into_client_request()?;
    req.headers_mut().insert("authorization", format!("Bearer {token}").parse()?);
    let (ws, _) = tokio_tungstenite::connect_async_tls_with_config(req, None, false, Some(tokio_tungstenite::Connector::Rustls(tls))).await?;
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
    *computer.link.lock().expect("link lock") = Some(tx.clone());
    computer.announce_cameras().await;
    for m in computer.recent_forgets(None) {
        let _ = tx.send(LinkOut::Text(m)).await;
    }
    // how the home is doing, for the health page outside: now, once a minute, and when a
    // camera comes or goes (after a home computer restart they reconnect within seconds)
    let (a, tx2) = (computer.clone(), tx.clone());
    let reporter = tokio::spawn(async move {
        loop {
            if tx2.send(LinkOut::Text(Msg::Health(a.health()).to_json())).await.is_err() {
                break;
            }
            tokio::select! {
                () = tokio::time::sleep(Duration::from_secs(60)) => {}
                () = a.health_changed.notified() => {}
            }
        }
    });
    let mut l = Link { computer, tx, inflight: HashSet::new(), progress: Instant::now(), announced: Instant::now(), relays: HashMap::new() };
    let result = l.run(stream).await;
    for (camera, h) in l.relays {
        h.abort();
        computer.stop_watching(&camera).await;
    }
    reporter.abort();
    writer.abort();
    result
}

struct Link<'a> {
    computer: &'a Arc<ThisComputer>,
    tx: mpsc::Sender<LinkOut>,
    /// pieces offered and not yet acknowledged
    inflight: HashSet<String>,
    /// the server's last sign of taking pieces
    progress: Instant,
    announced: Instant,
    /// live video relayed to the server, by camera
    relays: HashMap<String, JoinHandle<()>>,
}

impl Link<'_> {
    /// Messages from the server, and pieces offered as they come, until the link drops.
    async fn run(&mut self, mut stream: impl Stream<Item = Result<Message, tungstenite::Error>> + Unpin) -> Result<(), Error> {
        let mut tick = tokio::time::interval(Duration::from_secs(2));
        loop {
            tokio::select! {
                m = stream.next() => {
                    let Some(m) = m else { return Ok(()) };
                    let t = match m? {
                        Message::Text(t) => t,
                        Message::Close(_) => return Ok(()),
                        _ => continue,
                    };
                    match Msg::from_json(&t) {
                        Ok(msg) => self.on_message(msg).await,
                        Err(e) => eprintln!("homecamd: server sent a bad message: {e}"),
                    }
                }
                _ = tick.tick() => {}
                () = self.computer.forward.notified() => {}
            }
            if self.announced.elapsed() > Duration::from_secs(60) {
                self.announced = Instant::now();
                self.computer.announce_cameras().await; // keeps the server's online marks current
            }
            if !self.offer().await {
                return Ok(());
            }
        }
    }

    async fn on_message(&mut self, msg: Msg) {
        let computer = self.computer;
        match msg {
            Msg::Hello { role: Role::Viewer, camera: Some(device), codecs, .. } if safe_id(&device) => computer.saw_viewer(&device, &codecs),
            Msg::Owner { verifier } => computer.set_owner(&verifier),
            Msg::Welcome { home_name, tz, hour12, .. } => computer.set_home(&home_name, &tz, hour12),
            Msg::Want { hashes } => self.send_pieces(hashes).await,
            Msg::Forget { camera, recording } if safe_id(&camera) => {
                if let Err(e) = computer.forget(&camera, &recording, false).await {
                    eprintln!("homecamd: deleting {camera}/{recording}: {e}");
                }
            }
            Msg::Ack { hashes } => {
                self.progress = Instant::now();
                for h in &hashes {
                    self.inflight.remove(h);
                }
                let _ = computer.store.lock().expect("store lock").mark_forwarded(&hashes);
                computer.tell_sent(&hashes);
                computer.forward.notify_one();
            }
            Msg::Watch { camera, on, .. } => self.watch(camera, on).await,
            // the server's answer to a question this home computer asked (`ThisComputer::ask_cloud`)
            Msg::Reply { id, ok, error, data } => {
                let done = computer.asks.lock().expect("asks lock").remove(&id);
                if let Some(done) = done {
                    let _ = done.send(if ok { Ok(data) } else { Err(error.unwrap_or_default()) });
                }
            }
            Msg::Do { id, action } => {
                // answered once the camera plays it: the rest goes on meanwhile
                let waits = matches!(action, Action::Say { .. });
                let (computer, tx) = (computer.clone(), self.tx.clone());
                let run = async move {
                    let r = computer.act(action).await;
                    let _ = tx.send(LinkOut::Text(Msg::reply(id, r.map(|()| serde_json::Value::Null)).to_json())).await;
                };
                if waits {
                    tokio::spawn(run);
                } else {
                    run.await;
                }
            }
            _ => {}
        }
    }

    /// The server wants these pieces: from the store, or pulled from the camera that holds them.
    async fn send_pieces(&mut self, hashes: Vec<String>) {
        self.progress = Instant::now();
        for h in hashes {
            match sync::stream_piece(&self.computer.store, &h, self.tx.clone(), LinkOut::Bin).await {
                Ok(true) => {}
                // held on a camera: someone watching through the server
                Ok(false) if self.computer.pull(&h, Waiter::Server(self.tx.clone())).await.is_ok() => {}
                _ => {
                    self.inflight.remove(&h);
                }
            }
        }
    }

    /// Start or stop relaying a camera's live video to the server.
    async fn watch(&mut self, camera: String, on: bool) {
        if let Some(h) = self.relays.remove(&camera) {
            h.abort();
            self.computer.stop_watching(&camera).await;
        }
        if on {
            let mut w = self.computer.start_watching(&camera).await;
            let tx = self.tx.clone();
            self.relays.insert(
                camera,
                tokio::spawn(async move {
                    while let Some(f) = w.next().await {
                        if tx.send(LinkOut::Bin(f)).await.is_err() {
                            break;
                        }
                    }
                }),
            );
        }
    }

    /// Offer the next pieces the server lacks (at most 20 in flight); false once the link is gone.
    async fn offer(&mut self) -> bool {
        if !self.inflight.is_empty() && self.progress.elapsed() > Duration::from_secs(60) {
            self.inflight.clear(); // the server never answered: offer again
        }
        if self.inflight.len() >= 20 {
            return true;
        }
        let computer = self.computer;
        let retention = computer.retention();
        let (todo, cameras) = {
            let st = computer.store.lock().expect("store lock");
            (st.unforwarded(200).unwrap_or_default(), st.cameras(&computer.home_id).unwrap_or_default())
        };
        // video not kept on the server goes there as an entry only (held): watching it from
        // outside pulls it from here through the server, which keeps nothing
        let in_cloud = |p: &domain::Piece| !p.kind.is_video() || cameras.iter().find(|c| c.id == p.camera).is_none_or(|c| retention.places_for(&c.settings).cloud);
        let pieces: Vec<_> = todo.into_iter().filter(|p| !self.inflight.contains(&p.hash)).take(40).map(|p| if in_cloud(&p) { p } else { domain::Piece { held: true, ..p } }).collect();
        if pieces.is_empty() {
            return true;
        }
        self.progress = Instant::now();
        self.inflight.extend(pieces.iter().map(|p| p.hash.clone()));
        self.tx.send(LinkOut::Text(Msg::Have { pieces }.to_json())).await.is_ok()
    }
}
