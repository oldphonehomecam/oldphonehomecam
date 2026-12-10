//! The LAN agent: the site's store. Browser cameras and viewers on the home network reach it
//! over WebRTC (introduced by the server); it keeps an outgoing link to the server, forwards every
//! piece to it, answers its signaling requests, and relays live video for outside viewers.
//!
//! Access: anyone on the LAN may watch and add a camera; owner actions need the owner password
//! (checked against the verifier the server sends). Sessions from outside the LAN are refused
//! for cameras and need the owner password for viewing.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use proto::{Action, Camera, Msg, Query, Role, SiteInfo};
use store::db::{safe_id, Store};
use tokio::sync::{mpsc, Notify};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

use crate::{auth, now_ms};
use crate::live::Live;
use crate::rtc::{self, In, Out};
use crate::sync::{self, Inbox};

type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Config {
    pub store: PathBuf,
    pub site: String,
    /// the server, `https://host[:port]` (or `http://` for local tests), and the agent's token;
    /// without one the agent serves the LAN only
    pub server: Option<(String, String)>,
    /// extra CA certificate (PEM) to trust for the server, for tests
    pub ca: Option<PathBuf>,
    /// serve the web app's viewer on the LAN over plain HTTP here (no camera mode: browsers
    /// allow cameras only on HTTPS pages)
    pub http: Option<std::net::SocketAddr>,
    pub web: Option<PathBuf>,
    /// a recorder on this machine: its camera id and recordings folder (live view follows it)
    pub local: Option<(String, PathBuf)>,
}

/// What the link to the server carries out.
enum LinkOut {
    Text(String),
    Bin(Arc<Vec<u8>>),
}

struct Agent {
    site: String,
    store: Mutex<Store>,
    lan_ip: IpAddr,
    /// online cameras: their session's sender, to tell them to stream live
    cameras: Mutex<HashMap<String, mpsc::Sender<Out>>>,
    lives: Mutex<HashMap<String, Arc<Live>>>,
    link: Mutex<Option<mpsc::Sender<LinkOut>>>,
    forward: Notify,
    local: Option<(String, PathBuf)>,
    tailer: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl Agent {
    fn live(&self, camera: &str) -> Arc<Live> {
        self.lives.lock().expect("lives lock").entry(camera.to_string()).or_default().clone()
    }

    fn get(&self, key: &str) -> Option<String> {
        self.store.lock().expect("store lock").get(key).ok().flatten()
    }

    fn site_info(&self) -> SiteInfo {
        let online: Vec<String> = self.cameras.lock().expect("cameras lock").keys().cloned().collect();
        let st = self.store.lock().expect("store lock");
        let mut cameras = st.cameras(&self.site).unwrap_or_default();
        // a browser camera is online while connected; a recorder on this machine while its
        // heartbeat (once a minute) is fresh
        let recent = now_ms() - 150_000;
        for c in &mut cameras {
            let beat = st.get(&crate::pieces::heartbeat_key(&self.site, &c.id)).ok().flatten().and_then(|v| v.parse::<i64>().ok());
            c.online = online.contains(&c.id) || beat.is_some_and(|b| b > recent);
        }
        drop(st);
        SiteInfo { id: self.site.clone(), name: self.get("site_name").unwrap_or(self.site.clone()), tz: self.get("site_tz").unwrap_or_default(), cameras, codecs: self.codecs() }
    }

    /// Codec families every viewer seen in the last 30 days can decode (H.264 if none known).
    fn codecs(&self) -> Vec<String> {
        let rows = self.store.lock().expect("store lock").get_prefix("viewer:").unwrap_or_default();
        let since = now_ms() - 30 * 86_400_000;
        let mut common: Option<HashSet<String>> = None;
        for (_, v) in rows {
            let Ok(j) = serde_json::from_str::<serde_json::Value>(&v) else { continue };
            if j["seen"].as_i64().unwrap_or(0) < since {
                continue;
            }
            let set: HashSet<String> = serde_json::from_value(j["codecs"].clone()).unwrap_or_default();
            common = Some(match common {
                None => set,
                Some(c) => c.intersection(&set).cloned().collect(),
            });
        }
        let mut v: Vec<String> = common.unwrap_or_default().into_iter().collect();
        if v.is_empty() {
            v.push("avc1".into());
        }
        v.sort();
        v
    }

    /// Remember what a viewer plays (for the codec choice).
    fn saw_viewer(&self, device: &str, codecs: &[String]) {
        let v = serde_json::json!({ "codecs": codecs, "seen": now_ms() });
        let _ = self.store.lock().expect("store lock").set(&format!("viewer:{device}"), &v.to_string());
    }

    async fn to_server(&self, m: LinkOut) {
        let link = self.link.lock().expect("link lock").clone();
        if let Some(l) = link {
            let _ = l.send(m).await;
        }
    }

    async fn announce_cameras(&self) {
        let info = self.site_info();
        self.to_server(LinkOut::Text(Msg::Cameras { cameras: info.cameras, codecs: info.codecs }.to_json())).await;
    }

    /// Apply an owner action; returns an error message on failure.
    async fn act(&self, action: Action) -> Result<(), String> {
        let r = match action {
            Action::Login { .. } => Ok(()),
            Action::SetCamera { camera, name, settings } => {
                let r = self.store.lock().expect("store lock").upsert_camera(&self.site, &camera, &name, Some(&settings), None).map(|_| ());
                if r.is_ok() {
                    // a connected camera gets its new settings at once
                    let tx = self.cameras.lock().expect("cameras lock").get(&camera).cloned();
                    if let Some(tx) = tx {
                        let w = Msg::Welcome { site: self.site.clone(), site_name: self.get("site_name").unwrap_or_default(), tz: self.get("site_tz").unwrap_or_default(), owner: false, settings: Some(settings), codecs: self.codecs() };
                        let _ = tx.send(Out::Text(w.to_json())).await;
                    }
                }
                r
            }
            Action::RemoveCamera { camera } => self.store.lock().expect("store lock").remove_camera(&self.site, &camera),
            Action::DeletePeriod { site, camera, period } => self.store.lock().expect("store lock").delete_period(&site, &camera, &period),
        };
        self.announce_cameras().await;
        r.map_err(|e| e.to_string())
    }
}

pub async fn run(cfg: Config) -> Result<(), Error> {
    if !safe_id(&cfg.site) {
        return Err(format!("SITE {:?}: use letters, digits and '-'", cfg.site).into());
    }
    let lan_ip = rtc::lan_ip().ok_or("no network interface")?;
    let agent = Arc::new(Agent {
        site: cfg.site.clone(),
        store: Mutex::new(Store::open(&cfg.store)?),
        lan_ip,
        cameras: Mutex::default(),
        lives: Mutex::default(),
        link: Mutex::default(),
        forward: Notify::new(),
        local: cfg.local.clone(),
        tailer: Mutex::default(),
    });
    eprintln!("homecamd: agent for site {} on {lan_ip}, store {}", cfg.site, cfg.store.display());
    if let Some(addr) = cfg.http {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        eprintln!("homecamd: viewer for the LAN on http://{addr}");
        tokio::spawn(lan_http(agent.clone(), listener, cfg.web.clone()));
    }
    let Some((server, token)) = cfg.server.clone() else {
        eprintln!("homecamd: no SERVER_URL: serving the LAN only");
        std::future::pending::<()>().await;
        return Ok(());
    };
    let tls = Arc::new(client_tls(cfg.ca.as_deref())?);
    let mut backoff = 1;
    loop {
        let started = Instant::now();
        match link(&agent, &cfg.site, &server, &token, tls.clone()).await {
            Ok(()) => eprintln!("homecamd: server link closed"),
            Err(e) => eprintln!("homecamd: server link: {e}"),
        }
        *agent.link.lock().expect("link lock") = None;
        if started.elapsed() > Duration::from_secs(60) {
            backoff = 1;
        }
        tokio::time::sleep(Duration::from_secs(backoff)).await;
        backoff = (backoff * 2).min(30);
    }
}

fn client_tls(ca: Option<&std::path::Path>) -> Result<rustls::ClientConfig, Error> {
    use rustls::pki_types::pem::PemObject;
    let mut roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    if let Some(ca) = ca {
        for c in rustls::pki_types::CertificateDer::pem_file_iter(ca)? {
            roots.add(c?)?;
        }
    }
    Ok(rustls::ClientConfig::builder_with_provider(crate::acme::provider())
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

fn ws_url(server: &str, path: &str) -> String {
    let s = server.trim_end_matches('/');
    let s = s.strip_prefix("https://").map(|r| format!("wss://{r}")).or_else(|| s.strip_prefix("http://").map(|r| format!("ws://{r}"))).unwrap_or(s.to_string());
    format!("{s}{path}")
}

/// The server's IPv4-only and IPv6-only names (`v4.` and `v6.` before its host name), when it
/// has a DNS name.
fn whoami_urls(server: &str) -> Vec<String> {
    let Some(rest) = server.strip_prefix("https://") else { return vec![] };
    let host = rest.split(['/', ':']).next().unwrap_or("");
    if host.is_empty() || host.parse::<IpAddr>().is_ok() || !host.contains('.') {
        return vec![];
    }
    ["v4", "v6"].iter().map(|p| ws_url(&server.replacen(host, &format!("{p}.{host}"), 1), "/ws/whoami")).collect()
}

async fn link(agent: &Arc<Agent>, site: &str, server: &str, token: &str, tls: Arc<rustls::ClientConfig>) -> Result<(), Error> {
    let mut req = ws_url(server, &format!("/ws/agent?site={site}")).into_client_request()?;
    req.headers_mut().insert("authorization", format!("Bearer {token}").parse()?);
    let (ws, _) = tokio_tungstenite::connect_async_tls_with_config(req, None, false, Some(tokio_tungstenite::Connector::Rustls(tls.clone()))).await?;
    eprintln!("homecamd: linked to {server}");
    let (mut sink, mut stream) = ws.split();
    let (tx, mut rx) = mpsc::channel::<LinkOut>(512);
    let writer = tokio::spawn(async move {
        while let Some(m) = rx.recv().await {
            let m = match m {
                LinkOut::Text(t) => Message::Text(t.into()),
                LinkOut::Bin(b) => Message::Binary(b.to_vec().into()),
            };
            if sink.send(m).await.is_err() {
                break;
            }
        }
    });
    *agent.link.lock().expect("link lock") = Some(tx.clone());
    agent.announce_cameras().await;

    // our public addresses for discovery
    let (urls, tls2, tx2) = (whoami_urls(server), tls.clone(), tx.clone());
    tokio::spawn(async move {
        let mut proofs = vec![];
        for u in urls {
            let c = tokio_tungstenite::Connector::Rustls(tls2.clone());
            let got = tokio::time::timeout(Duration::from_secs(10), tokio_tungstenite::connect_async_tls_with_config(u.as_str(), None, false, Some(c))).await;
            if let Ok(Ok((mut ws, _))) = got {
                if let Ok(Some(Ok(Message::Text(p)))) = tokio::time::timeout(Duration::from_secs(5), ws.next()).await {
                    proofs.push(p.to_string());
                }
            }
        }
        if !proofs.is_empty() {
            let _ = tx2.send(LinkOut::Text(Msg::Addresses { proofs }.to_json())).await;
        }
    });

    let mut inflight: HashSet<String> = HashSet::new();
    let mut progress = Instant::now();
    let mut announced = Instant::now();
    let mut relays: HashMap<String, tokio::task::JoinHandle<()>> = HashMap::new();
    let mut tick = tokio::time::interval(Duration::from_secs(2));
    let result = loop {
        tokio::select! {
            m = stream.next() => {
                let Some(m) = m else { break Ok(()) };
                let t = match m? {
                    Message::Text(t) => t,
                    Message::Close(_) => break Ok(()),
                    _ => continue,
                };
                let msg = match Msg::from_json(&t) {
                    Ok(m) => m,
                    Err(e) => { eprintln!("homecamd: server sent a bad message: {e}"); continue }
                };
                match msg {
                    Msg::Hello { role: Role::Viewer, camera: Some(device), codecs, .. } if safe_id(&device) => agent.saw_viewer(&device, &codecs),
                    Msg::Owner { verifier } => { let _ = agent.store.lock().expect("store lock").set("owner", &verifier); }
                    Msg::Welcome { site_name, tz, .. } => {
                        let mut st = agent.store.lock().expect("store lock");
                        let _ = st.set("site_name", &site_name);
                        let _ = st.set("site_tz", &tz);
                    }
                    Msg::Want { hashes } => {
                        progress = Instant::now();
                        for h in hashes {
                            match sync::fetch(&agent.store, &h) {
                                Ok(Some(frames)) => for f in frames {
                                    if tx.send(LinkOut::Bin(Arc::new(f))).await.is_err() { break; }
                                },
                                _ => { inflight.remove(&h); }
                            }
                        }
                    }
                    Msg::Ack { hashes } => {
                        progress = Instant::now();
                        for h in &hashes { inflight.remove(h); }
                        let _ = agent.store.lock().expect("store lock").mark_forwarded(&hashes);
                        agent.forward.notify_one();
                    }
                    Msg::Signal { id, sdp, .. } => {
                        let (agent, tx) = (agent.clone(), tx.clone());
                        tokio::spawn(async move {
                            let reply = match rtc::answer(&sdp, agent.lan_ip).await {
                                Ok((answer, session)) => {
                                    tokio::spawn(serve(agent.clone(), session));
                                    Msg::Answer { id, sdp: Some(answer), error: None }
                                }
                                Err(e) => Msg::Answer { id, sdp: None, error: Some(e) },
                            };
                            let _ = tx.send(LinkOut::Text(reply.to_json())).await;
                        });
                    }
                    Msg::Watch { camera, on, .. } => {
                        if let Some(h) = relays.remove(&camera) {
                            h.abort();
                            stop_watching(agent, &camera).await;
                        }
                        if on {
                            let mut w = start_watching(agent, &camera).await;
                            let tx = tx.clone();
                            relays.insert(camera, tokio::spawn(async move {
                                while let Some(f) = w.next().await {
                                    if tx.send(LinkOut::Bin(f)).await.is_err() { break; }
                                }
                            }));
                        }
                    }
                    Msg::Do { id, action } => {
                        let r = agent.act(action).await;
                        let reply = Msg::reply(id, r.map(|_| serde_json::Value::Null));
                        let _ = tx.send(LinkOut::Text(reply.to_json())).await;
                    }
                    _ => {}
                }
            }
            _ = tick.tick() => {}
            _ = agent.forward.notified() => {}
        }
        if announced.elapsed() > Duration::from_secs(60) {
            announced = Instant::now();
            agent.announce_cameras().await; // keeps the server's online marks current
        }
        if !inflight.is_empty() && progress.elapsed() > Duration::from_secs(60) {
            inflight.clear(); // the server never answered: offer again
        }
        if inflight.len() < 20 {
            let todo = agent.store.lock().expect("store lock").unforwarded(200).unwrap_or_default();
            let pieces: Vec<_> = todo.into_iter().filter(|p| !inflight.contains(&p.hash)).take(40).collect();
            if !pieces.is_empty() {
                progress = Instant::now();
                inflight.extend(pieces.iter().map(|p| p.hash.clone()));
                if tx.send(LinkOut::Text(Msg::Have { pieces }.to_json())).await.is_err() {
                    break Ok(());
                }
            }
        }
    };
    for (camera, h) in relays {
        h.abort();
        stop_watching(agent, &camera).await;
    }
    writer.abort();
    result
}

/// A watcher of a camera's live video; tells the camera to stream if it is the first.
async fn start_watching(agent: &Agent, camera: &str) -> crate::live::Watcher {
    let (w, first) = agent.live(camera).watch();
    if first {
        tell_camera(agent, camera, true).await;
    }
    w
}

async fn stop_watching(agent: &Agent, camera: &str) {
    if agent.live(camera).unwatch() {
        tell_camera(agent, camera, false).await;
    }
}

async fn tell_camera(agent: &Agent, camera: &str, on: bool) {
    let tx = agent.cameras.lock().expect("cameras lock").get(camera).cloned();
    if let Some(tx) = tx {
        let _ = tx.send(Out::Text(Msg::Watch { site: agent.site.clone(), camera: camera.into(), on }.to_json())).await;
        return;
    }
    // the recorder on this machine: follow its recordings
    if let Some((id, dir)) = agent.local.as_ref().filter(|(id, _)| id == camera) {
        let mut t = agent.tailer.lock().expect("tailer lock");
        if let Some(h) = t.take() {
            h.abort();
        }
        if on {
            *t = Some(tokio::spawn(crate::tail::follow(agent.live(id), agent.site.clone(), id.clone(), dir.clone())));
        }
    }
}

/// The LAN viewer over plain HTTP: the web app, and `/ws/view` bridged into a session as if it
/// came over WebRTC.
async fn lan_http(agent: Arc<Agent>, listener: tokio::net::TcpListener, web: Option<PathBuf>) {
    use axum::extract::ws::{Message as WsMsg, WebSocketUpgrade};
    use axum::extract::{ConnectInfo, State};
    use axum::routing::{get, post};
    use axum::Router;
    async fn view(State(agent): State<Arc<Agent>>, ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>, ws: WebSocketUpgrade) -> axum::response::Response {
        ws.on_upgrade(move |sock| async move {
            let (mut sink, mut stream) = sock.split();
            let (in_tx, rx) = mpsc::channel(256);
            let (tx, mut out_rx) = mpsc::channel::<Out>(256);
            let _ = in_tx.send(In::Open { peer }).await;
            let session = tokio::spawn(serve(agent, rtc::Session { rx, tx }));
            let writer = tokio::spawn(async move {
                while let Some(m) = out_rx.recv().await {
                    let m = match m {
                        Out::Text(t) => WsMsg::Text(t.into()),
                        Out::Binary(b) => WsMsg::Binary(b.into()),
                    };
                    if sink.send(m).await.is_err() {
                        break;
                    }
                }
            });
            while let Some(Ok(m)) = stream.next().await {
                let m = match m {
                    WsMsg::Text(t) => In::Text(t.to_string()),
                    WsMsg::Binary(b) => In::Binary(b.to_vec()),
                    WsMsg::Close(_) => break,
                    _ => continue,
                };
                if in_tx.send(m).await.is_err() {
                    break;
                }
            }
            drop(in_tx);
            let _ = session.await;
            writer.abort();
        })
    }
    let mut app = Router::new()
        .route("/ws/view", get(view))
        .route("/api/me", get(|| async { axum::Json(serde_json::json!({ "owner": false, "lan": true })) }))
        .route("/api/discover", post(|| async { axum::Json(serde_json::json!([])) }));
    if let Some(dir) = web {
        app = app.fallback_service(tower_http::services::ServeDir::new(&dir).precompressed_br().precompressed_gzip().fallback(tower_http::services::ServeFile::new(dir.join("index.html"))));
    }
    let app = app.with_state(agent);
    if let Err(e) = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await {
        eprintln!("homecamd: LAN viewer stopped: {e}");
    }
}

/// One browser session (camera or viewer).
async fn serve(agent: Arc<Agent>, mut s: rtc::Session) {
    let Some(In::Open { peer }) = s.rx.recv().await else { return };
    let lan = peer.ip().is_loopback() || rtc::same_network(agent.lan_ip, peer.ip());
    let (mut role, mut device, mut owner) = (None::<Role>, String::new(), false);
    let mut inbox = Inbox::default();
    let mut watching: HashMap<String, tokio::task::JoinHandle<()>> = HashMap::new();
    let say = |m: Msg| Out::Text(m.to_json());
    while let Some(m) = s.rx.recv().await {
        match m {
            In::Open { .. } => {}
            In::Text(t) => {
                let Ok(msg) = Msg::from_json(&t) else { continue };
                match (msg, role) {
                    (Msg::Hello { role: r, camera, name, codecs, .. }, None) => {
                        let id = camera.unwrap_or_default();
                        if !safe_id(&id) {
                            let _ = s.tx.send(say(Msg::Error { message: "a device id (letters, digits, '-') is required".into() })).await;
                            return;
                        }
                        if r == Role::Camera && !lan {
                            let _ = s.tx.send(say(Msg::Error { message: "cameras must be on the home network".into() })).await;
                            return;
                        }
                        let info = agent.site_info();
                        let settings = if r == Role::Camera {
                            let label = name.unwrap_or(id.clone());
                            let existing = agent.store.lock().expect("store lock").camera(&agent.site, &id).ok().flatten();
                            let name = existing.as_ref().map(|c| c.name.clone()).unwrap_or(label);
                            let cam = agent.store.lock().expect("store lock").upsert_camera(&agent.site, &id, &name, None, Some(now_ms()));
                            agent.cameras.lock().expect("cameras lock").insert(id.clone(), s.tx.clone());
                            eprintln!("homecamd: camera {id} ({name}) connected from {peer}");
                            cam.ok().map(|c: Camera| c.settings)
                        } else {
                            agent.saw_viewer(&id, &codecs);
                            None
                        };
                        role = Some(r);
                        device = id;
                        let w = Msg::Welcome { site: agent.site.clone(), site_name: info.name, tz: info.tz, owner, settings, codecs: agent.codecs() };
                        let _ = s.tx.send(say(w)).await;
                        agent.announce_cameras().await;
                    }
                    (Msg::Have { pieces }, Some(Role::Camera)) => {
                        let (site, cam) = (agent.site.clone(), device.clone());
                        let (want, ack) = inbox.have(&agent.store, pieces, |p| p.site == site && p.camera == cam);
                        if !want.is_empty() {
                            let _ = s.tx.send(say(Msg::Want { hashes: want })).await;
                        }
                        if !ack.is_empty() {
                            let _ = s.tx.send(say(Msg::Ack { hashes: ack })).await;
                        }
                    }
                    (Msg::Query { id, query }, Some(Role::Viewer)) if lan || owner => {
                        let reply = match &query {
                            Query::Sites => Ok(serde_json::to_value(vec![agent.site_info()]).expect("sites serialize")),
                            Query::Fetch { hash } => match sync::fetch(&agent.store, hash) {
                                Ok(Some(frames)) => {
                                    for f in frames {
                                        if s.tx.send(Out::Binary(f)).await.is_err() {
                                            break;
                                        }
                                    }
                                    Ok(serde_json::Value::Null)
                                }
                                Ok(None) => Err("not stored here".to_string()),
                                Err(e) => Err(e),
                            },
                            q => sync::query(&agent.store, q),
                        };
                        let _ = s.tx.send(say(Msg::reply(id, reply))).await;
                    }
                    (Msg::Watch { camera, on, .. }, Some(Role::Viewer)) if lan || owner => {
                        if let Some(h) = watching.remove(&camera) {
                            h.abort();
                            stop_watching(&agent, &camera).await;
                        }
                        if on {
                            let mut w = start_watching(&agent, &camera).await;
                            let tx = s.tx.clone();
                            watching.insert(camera, tokio::spawn(async move {
                                while let Some(f) = w.next().await {
                                    if tx.send(Out::Binary(f.to_vec())).await.is_err() {
                                        break;
                                    }
                                }
                            }));
                        }
                    }
                    (Msg::Do { id, action }, Some(_)) => {
                        let r = match action {
                            Action::Login { password } => {
                                let ok = agent.get("owner").is_some_and(|v| auth::verify_password(&v, &password));
                                if !ok {
                                    tokio::time::sleep(Duration::from_millis(800)).await;
                                }
                                owner |= ok;
                                if ok { Ok(()) } else { Err("wrong password".to_string()) }
                            }
                            _ if !owner => Err("the owner password is needed for this".to_string()),
                            a => agent.act(a).await,
                        };
                        let _ = s.tx.send(say(Msg::reply(id, r.map(|_| serde_json::Value::Null)))).await;
                    }
                    _ => {}
                }
            }
            In::Binary(b) => {
                if role != Some(Role::Camera) {
                    continue;
                }
                let Some((h, payload)) = proto::decode_bin(&b) else { continue };
                if h.id.starts_with("live/") {
                    agent.live(&device).publish(b);
                    continue;
                }
                match inbox.frame(&agent.store, &h, payload) {
                    Ok(Some(hash)) => {
                        let _ = s.tx.send(say(Msg::Ack { hashes: vec![hash] })).await;
                        agent.forward.notify_one();
                    }
                    Ok(None) => {}
                    Err(e) => eprintln!("homecamd: camera {device}: {e}"),
                }
            }
        }
    }
    for (camera, h) in watching {
        h.abort();
        stop_watching(&agent, &camera).await;
    }
    if role == Some(Role::Camera) {
        {
            let mut cams = agent.cameras.lock().expect("cameras lock");
            if cams.get(&device).is_some_and(|t| t.same_channel(&s.tx)) {
                cams.remove(&device);
            }
        }
        {
            let mut st = agent.store.lock().expect("store lock");
            let name = st.camera(&agent.site, &device).ok().flatten().map(|c| c.name).unwrap_or(device.clone());
            let _ = st.upsert_camera(&agent.site, &device, &name, None, Some(now_ms()));
        }
        eprintln!("homecamd: camera {device} disconnected");
        agent.announce_cameras().await;
    }
}
