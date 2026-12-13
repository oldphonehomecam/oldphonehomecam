//! The LAN agent: the site's store. Browser cameras and viewers on the home network reach it
//! over WebRTC (introduced by the server); it keeps an outgoing link to the server, forwards every
//! piece to it, answers its signaling requests, and relays live video for outside viewers.
//!
//! Access: anyone on the LAN may watch and add a camera; owner actions need the owner password
//! (checked against the verifier the server sends). Sessions from outside the LAN are refused
//! for cameras and need the owner password for viewing.

pub mod rtc;
mod folder;

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use proto::{Action, CameraHealth, CameraSettings, Hold, Keep, Places, Health, Kind, Ms, Msg, Power, Query, Role, SiteInfo};
use store::db::{safe_id, Store};
use tokio::sync::{mpsc, Notify};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

use crate::common::marks::{self, approved, approved_key};
use crate::common::{auth, now_ms};
use crate::common::live::Live;
use self::rtc::{In, Out};
use crate::common::sync::{self, Inbox};

type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Config {
    /// the home folder
    pub store: PathBuf,
    /// the index, when not in the folder (a folder on a network share)
    pub index: Option<PathBuf>,
    pub site: String,
    /// the server, `https://host[:port]` (or `http://` for local tests), and the agent's token;
    /// without one the agent serves the LAN only
    pub server: Option<(String, String)>,
    /// extra CA certificate (PEM) to trust for the server, for tests
    pub ca: Option<PathBuf>,
    /// serve the web app's viewer on the LAN over plain HTTP here (no camera mode: browsers
    /// allow cameras only on HTTPS pages)
    pub http: Option<std::net::SocketAddr>,
    /// the same over HTTPS with a self-signed certificate: lets phones on the LAN be cameras
    /// without a server (browsers allow cameras only on HTTPS pages)
    pub https: Option<std::net::SocketAddr>,
    pub web: Option<PathBuf>,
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
    /// what each phone camera last said about its battery and heat
    power: Mutex<HashMap<String, Power>>,
    link: Mutex<Option<mpsc::Sender<LinkOut>>>,
    /// clips held on a camera that someone is waiting for: their frames go straight through
    pulls: Mutex<HashMap<String, Vec<Waiter>>>,
    forward: Notify,
    limiter: auth::Limiter,
    /// UTC ms
    started: Ms,
    has_server: bool,
}

/// Who waits for a clip pulled from a camera.
#[derive(Clone)]
enum Waiter {
    Viewer(mpsc::Sender<Out>),
    Server(mpsc::Sender<LinkOut>),
}

impl Agent {
    fn live(&self, camera: &str) -> Arc<Live> {
        self.lives.lock().expect("lives lock").entry(camera.to_string()).or_default().clone()
    }

    fn get(&self, key: &str) -> Option<String> {
        self.store.lock().expect("store lock").get(key).ok().flatten()
    }

    /// Where the home's video is kept (the owner's storage setting).
    fn keep(&self) -> Keep {
        self.get("keep").and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default()
    }

    /// Where one camera's video is kept.
    fn places(&self, camera: &str) -> Places {
        let settings = self.store.lock().expect("store lock").camera(&self.site, camera).ok().flatten().map(|c| c.settings).unwrap_or_default();
        self.keep().places_for(&settings)
    }

    /// Tell a connected camera (or all) whether to keep its clips.
    async fn send_hold(&self, camera: Option<&str>) {
        let keep = self.keep();
        let txs: Vec<(String, mpsc::Sender<Out>)> =
            self.cameras.lock().expect("cameras lock").iter().filter(|(id, _)| camera.is_none_or(|c| c == id.as_str())).map(|(id, tx)| (id.clone(), tx.clone())).collect();
        for (id, tx) in txs {
            let hold = self.places(&id).camera.then_some(Hold { gb: keep.camera_gb, days: keep.camera_days });
            let _ = tx.send(Out::Text(Msg::Hold { hold }.to_json())).await;
        }
    }

    /// Someone wants a clip held on its camera: ask the camera, and pass its frames to them.
    async fn pull(&self, hash: &str, who: Waiter) -> Result<(), String> {
        let piece = self.store.lock().expect("store lock").piece(hash).map_err(|e| e.to_string())?;
        let Some(p) = piece.filter(|p| p.held) else { return Err("not stored here".into()) };
        let tx = self.cameras.lock().expect("cameras lock").get(&p.camera).cloned();
        let Some(tx) = tx else { return Err("this video is kept on the camera, which is offline".into()) };
        self.pulls.lock().expect("pulls lock").entry(hash.to_string()).or_default().push(who);
        tx.send(Out::Text(Msg::Want { hashes: vec![hash.to_string()] }.to_json())).await.map_err(|_| "the camera just went offline".to_string())
    }

    /// A frame from a camera: true if it was a pulled clip's (passed on, not stored).
    async fn pulled_frame(&self, h: &proto::Bin, len: usize, frame: &[u8]) -> bool {
        let Some(waiters) = sync::pull_waiters(&self.pulls, h, len) else { return false };
        for w in waiters {
            match w {
                Waiter::Viewer(tx) => {
                    let _ = tx.send(Out::Binary(frame.to_vec())).await;
                }
                Waiter::Server(tx) => {
                    let _ = tx.send(LinkOut::Bin(Arc::new(frame.to_vec()))).await;
                }
            }
        }
        true
    }

    /// This machine's address on the home network now.
    fn lan_ip(&self) -> std::net::IpAddr {
        rtc::lan_ip().unwrap_or(self.lan_ip)
    }

    fn site_info(&self) -> SiteInfo {
        let online: Vec<String> = self.cameras.lock().expect("cameras lock").keys().cloned().collect();
        let st = self.store.lock().expect("store lock");
        let mut cameras = st.cameras(&self.site).unwrap_or_default();
        // a camera is online while connected
        for c in &mut cameras {
            c.online = online.contains(&c.id);
            c.pending = !approved(&st, &c.id);
        }
        drop(st);
        SiteInfo { id: self.site.clone(), name: self.site_name(), tz: self.site_tz(), cameras, codecs: self.codecs(), keep: self.keep(), server: self.has_server }
    }

    /// How the home is doing (the health page).
    fn health(&self) -> Health {
        let cams = self.site_info().cameras;
        let power = self.power.lock().expect("power lock").clone();
        let st = self.store.lock().expect("store lock");
        let span = |camera: Option<&str>, kind| st.span(&self.site, camera, kind).unwrap_or_default();
        let cameras = cams
            .into_iter()
            .map(|c| CameraHealth { last_period: span(Some(&c.id), Kind::Period).1, last_still: span(Some(&c.id), Kind::Still).1, power: power.get(&c.id).copied(), id: c.id, name: c.name, online: c.online, pending: c.pending, seen: c.seen })
            .collect();
        Health {
            at: now_ms(),
            agent_online: true,
            agent_started: self.started,
            disk: crate::common::floor::disk(&st, &self.site),
            server_disk: None,
            server_linked: self.has_server.then(|| self.link.lock().expect("link lock").is_some()),
            unsent: if self.has_server { st.unforwarded_count().unwrap_or(0) } else { 0 },
            cameras,
        }
    }

    fn site_name(&self) -> String {
        self.get("site_name").unwrap_or(self.site.clone())
    }

    /// The home's timezone: as the server set it, else this machine's.
    fn site_tz(&self) -> String {
        self.get("site_tz").or_else(local_tz).unwrap_or_default()
    }

    /// What a browser session hears once it is in.
    fn welcome(&self, owner: bool, settings: Option<CameraSettings>) -> Msg {
        Msg::Welcome { site: self.site.clone(), site_name: self.site_name(), tz: self.site_tz(), owner, settings, codecs: self.codecs() }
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

    /// A camera that proved its key: listed (by `label` the first time), and approved if the
    /// owner did so, or if there is no owner yet to ask. Returns its name, settings, approval.
    fn camera_joins(&self, id: &str, label: &str) -> (String, CameraSettings, bool) {
        let mut st = self.store.lock().expect("store lock");
        let existing = st.camera(&self.site, id).ok().flatten();
        let label = if label.trim().is_empty() { "Camera" } else { label.trim() };
        let name = existing.as_ref().map(|c| c.name.clone()).unwrap_or(label.chars().take(60).collect());
        let settings = st.upsert_camera(&self.site, id, &name, None, Some(now_ms())).map(|c| c.settings).unwrap_or_default();
        let approved = st.get(&approved_key(id)).ok().flatten().is_some() || st.get("owner").ok().flatten().is_none();
        if approved {
            let _ = st.set(&approved_key(id), "1");
        }
        drop(st);
        (name, settings, approved)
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
        self.to_server(LinkOut::Text(Msg::Cameras { cameras: info.cameras, codecs: info.codecs, keep: info.keep }.to_json())).await;
    }

    /// The owner deleted a period (here, or on the server: `to_server` false): drop it, and pass
    /// the delete on to the server and to the camera, once.
    async fn forget(&self, camera: &str, period: &str, to_server: bool) -> Result<(), String> {
        let fresh = {
            let tz = marks::zone(&self.site_tz());
            let mut st = self.store.lock().expect("store lock");
            // that day's recap is built again without it
            if !marks::is_deleted(&st, &self.site, camera, period) {
                if let Ok(Some(p)) = st.period(&self.site, camera, period) {
                    if let Err(e) = marks::forget(&mut st, camera, p.start, &tz) {
                        eprintln!("homecamd: recap of {camera}: {e}");
                    }
                }
            }
            marks::drop_deleted(&mut st, &self.site, camera, period).map_err(|e| e.to_string())?
        };
        if fresh {
            let m = Msg::Forget { camera: camera.into(), period: period.into() }.to_json();
            if to_server {
                self.to_server(LinkOut::Text(m.clone())).await;
            }
            let tx = self.cameras.lock().expect("cameras lock").get(camera).cloned();
            if let Some(tx) = tx {
                let _ = tx.send(Out::Text(m)).await;
            }
        }
        Ok(())
    }

    /// The deletes of the last days, of one camera or all, as messages to send on a (re)connect.
    fn recent_forgets(&self, camera: Option<&str>) -> Vec<String> {
        let all = marks::recent_deletes(&mut self.store.lock().expect("store lock"), &self.site);
        all.into_iter()
            .filter(|(cam, _)| camera.is_none_or(|c| c == cam))
            .map(|(camera, period)| Msg::Forget { camera, period }.to_json())
            .collect()
    }

    /// Apply an owner action; returns an error message on failure.
    async fn act(&self, action: Action) -> Result<(), String> {
        let r = match action {
            Action::Login { .. } | Action::Resume { .. } => Ok(()),
            Action::SetKeep { keep, .. } => {
                if !keep.places.somewhere(self.has_server) {
                    return Err("tick at least one place to keep the video".into());
                }
                let r = self.store.lock().expect("store lock").set("keep", &serde_json::to_string(&keep).expect("keep serializes"));
                self.send_hold(None).await;
                r
            }
            Action::SetCamera { camera, name, settings } => {
                if settings.keep.is_some_and(|p| !p.somewhere(self.has_server)) {
                    return Err("tick at least one place to keep this camera's video".into());
                }
                let r = self.store.lock().expect("store lock").upsert_camera(&self.site, &camera, &name, Some(&settings), None).map(|_| ());
                if r.is_ok() {
                    // a connected camera gets its new settings at once
                    let tx = self.cameras.lock().expect("cameras lock").get(&camera).cloned();
                    if let Some(tx) = tx {
                        let w = Msg::Welcome { site: self.site.clone(), site_name: self.get("site_name").unwrap_or_default(), tz: self.get("site_tz").unwrap_or_default(), owner: false, settings: Some(settings), codecs: self.codecs() };
                        let _ = tx.send(Out::Text(w.to_json())).await;
                    }
                    self.send_hold(Some(&camera)).await;
                }
                r
            }
            Action::RemoveCamera { camera } => {
                let r = {
                    let mut st = self.store.lock().expect("store lock");
                    let _ = st.delete_key(&approved_key(&camera));
                    st.remove_camera(&self.site, &camera)
                };
                // and off it goes: it has to be approved again to come back
                let session = self.cameras.lock().expect("cameras lock").remove(&camera);
                if let Some(tx) = session {
                    let _ = tx.send(Out::Text(Msg::Error { message: "the owner removed this camera".into() }.to_json())).await;
                }
                r
            }
            Action::ApproveCamera { camera } => self.store.lock().expect("store lock").set(&approved_key(&camera), "1"),
            Action::DeletePeriod { camera, period, .. } => {
                let r = self.forget(&camera, &period, true).await;
                self.announce_cameras().await;
                return r;
            }
        };
        self.announce_cameras().await;
        r.map_err(|e| e.to_string())
    }
}

pub async fn run(cfg: Config) -> Result<(), Error> {
    if !safe_id(&cfg.site) {
        return Err(format!("SITE {:?}: use letters, digits and '-'", cfg.site).into());
    }
    // read again for every session (DHCP renewals, Wi-Fi reconnects); this is the fallback
    let lan_ip = rtc::lan_ip().unwrap_or(std::net::IpAddr::from([127, 0, 0, 1]));
    store::db::claim_folder(&cfg.store, &cfg.site)?;
    let agent = Arc::new(Agent {
        site: cfg.site.clone(),
        store: Mutex::new(Store::open_with(&cfg.store, cfg.index.as_deref())?),
        lan_ip,
        cameras: Mutex::default(),
        power: Mutex::default(),
        lives: Mutex::default(),
        link: Mutex::default(),
        pulls: Mutex::default(),
        forward: Notify::new(),
        limiter: auth::Limiter::default(),
        started: now_ms(),
        has_server: cfg.server.is_some(),
    });
    eprintln!("homecamd: agent for site {} on {lan_ip}, store {}", cfg.site, cfg.store.display());
    // the disk floor: cameras' uploads fill it too, not only a recorder here
    crate::common::floor::floor_hourly(agent.clone(), |a| &a.store);
    folder::take_in_loop(agent.clone());
    // the storage setting: days limits, and video this home does not keep, every 10 minutes
    let a = agent.clone();
    crate::common::floor::every(Duration::from_secs(600), move || {
        let keep = a.keep();
        let mut st = a.store.lock().expect("store lock");
        let cameras = st.cameras(&a.site).unwrap_or_default();
        crate::common::floor::apply_keep(&mut st, &a.site, &keep, &cameras, crate::common::floor::Here::Home);
    });
    let app = lan_app(agent.clone(), cfg.web.clone());
    if let Some(addr) = cfg.http {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        eprintln!("homecamd: web app for the LAN on http://{addr} (watching only)");
        let app = app.clone();
        tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await });
    }
    if let Some(addr) = cfg.https {
        let certs = crate::common::acme::self_signed(&cfg.store, lan_ip)?;
        let listener = tokio::net::TcpListener::bind(addr).await?;
        eprintln!("homecamd: web app for the LAN on https://{addr} (self-signed: browsers warn once)");
        tokio::spawn(crate::common::acme::serve_tls(listener, crate::common::acme::server_config(certs), app));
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
    Ok(rustls::ClientConfig::builder_with_provider(crate::common::acme::provider())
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
    for m in agent.recent_forgets(None) {
        let _ = tx.send(LinkOut::Text(m)).await;
    }
    // how the home is doing, for the health page outside: now and once a minute
    let (a, tx3) = (agent.clone(), tx.clone());
    let reporter = tokio::spawn(async move {
        loop {
            if tx3.send(LinkOut::Text(Msg::Health(a.health()).to_json())).await.is_err() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });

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
                    Msg::Owner { verifier } => {
                        let mut st = agent.store.lock().expect("store lock");
                        // a new password ends the LAN sessions of the old one
                        if st.get("owner").ok().flatten().as_deref() != Some(verifier.as_str()) {
                            for (k, _) in st.get_prefix(LAN_SESSION).unwrap_or_default() {
                                let _ = st.delete_key(&k);
                            }
                        }
                        let _ = st.set("owner", &verifier);
                    }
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
                                // held on a camera: someone watching through the server
                                Ok(None) if agent.pull(&h, Waiter::Server(tx.clone())).await.is_ok() => {}
                                _ => { inflight.remove(&h); }
                            }
                        }
                    }
                    Msg::Forget { camera, period } if safe_id(&camera) => {
                        if let Err(e) = agent.forget(&camera, &period, false).await {
                            eprintln!("homecamd: deleting {camera}/{period}: {e}");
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
                            let reply = match rtc::answer(&sdp, agent.lan_ip()).await {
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
            let keep = agent.keep();
            let (todo, cameras) = {
                let st = agent.store.lock().expect("store lock");
                (st.unforwarded(200).unwrap_or_default(), st.cameras(&agent.site).unwrap_or_default())
            };
            // video of cameras whose video is not kept on the server never goes there
            let to_server = |p: &proto::Piece| p.held || !p.kind.is_video() || cameras.iter().find(|c| c.id == p.camera).is_none_or(|c| keep.places_for(&c.settings).server);
            let (todo, held): (Vec<_>, Vec<_>) = todo.into_iter().partition(to_server);
            if !held.is_empty() {
                let hashes: Vec<String> = held.into_iter().map(|p| p.hash).collect();
                let _ = agent.store.lock().expect("store lock").mark_forwarded(&hashes);
            }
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
    reporter.abort();
    writer.abort();
    result
}

/// A watcher of a camera's live video; tells the camera to stream if it is the first.
async fn start_watching(agent: &Agent, camera: &str) -> crate::common::live::Watcher {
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
    }
}

/// The web app as the agent serves it on the LAN, and `/ws/view` bridged into a session as if it
/// came over WebRTC (viewers, and cameras when served over HTTPS).
fn lan_app(agent: Arc<Agent>, web: Option<PathBuf>) -> axum::Router {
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
        .route("/api/discover", post(|State(a): State<Arc<Agent>>| async move { axum::Json(serde_json::json!([{ "id": a.site, "name": a.site_name() }])) }));
    if let Some(dir) = web {
        app = app.fallback_service(tower_http::services::ServeDir::new(&dir).precompressed_br().precompressed_gzip().fallback(tower_http::services::ServeFile::new(dir.join("index.html"))));
    }
    app.with_state(agent)
}

/// This machine's timezone (IANA name), for a home without a server to say it.
fn local_tz() -> Option<String> {
    if let Some(tz) = std::env::var("TZ").ok().map(|t| t.trim_start_matches(':').to_string()).filter(|t| t.contains('/')) {
        return Some(tz);
    }
    let link = std::fs::read_link("/etc/localtime").ok()?;
    let s = link.to_string_lossy();
    s.split_once("zoneinfo/").map(|(_, tz)| tz.to_string())
}

/// kv prefix of LAN owner sessions (token hash -> expiry, unix seconds)
const LAN_SESSION: &str = "lan_session:";


/// One browser session (camera or viewer).
async fn serve(agent: Arc<Agent>, mut s: rtc::Session) {
    let Some(In::Open { peer }) = s.rx.recv().await else { return };
    let lan = peer.ip().is_loopback() || rtc::same_network(agent.lan_ip(), peer.ip());
    let (mut role, mut device, mut owner) = (None::<Role>, String::new(), false);
    // a camera's challenge: nonce, id, name, key
    let mut challenge: Option<(String, String, String, String)> = None;
    let mut inbox = Inbox::default();
    let mut watching: HashMap<String, tokio::task::JoinHandle<()>> = HashMap::new();
    let say = |m: Msg| Out::Text(m.to_json());
    while let Some(m) = s.rx.recv().await {
        match m {
            In::Open { .. } => {}
            In::Text(t) => {
                let Ok(msg) = Msg::from_json(&t) else { continue };
                match (msg, role) {
                    (Msg::Hello { role: r, camera, name, codecs, key, .. }, None) if challenge.is_none() => {
                        let id = camera.unwrap_or_default();
                        if !safe_id(&id) {
                            let _ = s.tx.send(say(Msg::Error { message: "a device id (letters, digits, '-') is required".into() })).await;
                            return;
                        }
                        if r == Role::Camera {
                            if !lan {
                                let _ = s.tx.send(say(Msg::Error { message: "cameras must be on the home network".into() })).await;
                                return;
                            }
                            // a camera is its key: prove it holds it
                            let Some(key) = key.filter(|k| auth::camera_id(k) == id) else {
                                let _ = s.tx.send(say(Msg::Error { message: "this camera page is out of date: reload it".into() })).await;
                                return;
                            };
                            let nonce = auth::token();
                            challenge = Some((nonce.clone(), id, name.unwrap_or_default(), key));
                            let _ = s.tx.send(say(Msg::Challenge { nonce })).await;
                            continue;
                        }
                        agent.saw_viewer(&id, &codecs);
                        role = Some(r);
                        device = id;
                        let _ = s.tx.send(say(agent.welcome(owner, None))).await;
                    }
                    (Msg::Proof { sig }, None) => {
                        let Some((nonce, id, label, key)) = challenge.take() else { return };
                        if !auth::camera_proof_ok(&key, &nonce, &sig) {
                            let _ = s.tx.send(say(Msg::Error { message: "the camera's key did not check out".into() })).await;
                            return;
                        }
                        let (name, settings, approved) = agent.camera_joins(&id, &label);
                        if !approved {
                            eprintln!("homecamd: camera {id} ({name}) from {peer} waits for the owner's approval");
                            let _ = s.tx.send(say(Msg::Error { message: "waiting for the owner to approve this camera".into() })).await;
                            return;
                        }
                        // the newest session of a camera wins (a reconnect, or another tab)
                        let old = agent.cameras.lock().expect("cameras lock").insert(id.clone(), s.tx.clone());
                        if let Some(old) = old {
                            let _ = old.send(say(Msg::Replaced)).await;
                        }
                        eprintln!("homecamd: camera {id} ({name}) connected from {peer}");
                        role = Some(Role::Camera);
                        device = id;
                        let _ = s.tx.send(say(agent.welcome(owner, Some(settings)))).await;
                        agent.send_hold(Some(&device)).await;
                        for m in agent.recent_forgets(Some(&device)) {
                            let _ = s.tx.send(Out::Text(m)).await;
                        }
                        agent.announce_cameras().await;
                    }
                    (Msg::Have { pieces }, Some(Role::Camera)) => {
                        let (site, cam) = (agent.site.clone(), device.clone());
                        // video kept on the camera only: listed here, the bytes stay there
                        let places = agent.places(&cam);
                        let on_camera_only = !places.home && !places.server;
                        let (want, ack) = inbox.have(&agent.store, pieces, |p| p.site == site && p.camera == cam && !p.kind.is_recap(), |_| on_camera_only);
                        if !want.is_empty() {
                            let _ = s.tx.send(say(Msg::Want { hashes: want })).await;
                        }
                        if !ack.is_empty() {
                            let _ = s.tx.send(say(Msg::Ack { hashes: ack })).await;
                        }
                    }
                    (Msg::Power(p), Some(Role::Camera)) => {
                        agent.power.lock().expect("power lock").insert(device.clone(), p);
                    }
                    (Msg::Query { id, query }, Some(Role::Viewer)) if lan || owner => {
                        let reply = match &query {
                            Query::Sites => Ok(serde_json::to_value(vec![agent.site_info()]).expect("sites serialize")),
                            Query::Health { .. } => Ok(serde_json::to_value(agent.health()).expect("health serializes")),
                            Query::Fetch { hash } => match sync::fetch(&agent.store, hash) {
                                Ok(Some(frames)) => {
                                    for f in frames {
                                        if s.tx.send(Out::Binary(f)).await.is_err() {
                                            break;
                                        }
                                    }
                                    Ok(serde_json::Value::Null)
                                }
                                Ok(None) => agent.pull(hash, Waiter::Viewer(s.tx.clone())).await.map(|_| serde_json::Value::Null),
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
                                let wait = agent.limiter.wait_s(peer.ip());
                                let ok = wait == 0 && agent.get("owner").is_some_and(|v| auth::verify_password(&v, &password));
                                if wait == 0 {
                                    agent.limiter.record(peer.ip(), ok);
                                }
                                if !ok {
                                    tokio::time::sleep(Duration::from_millis(800)).await;
                                }
                                owner |= ok;
                                if ok {
                                    // a session the browser keeps, like the server's cookie
                                    let token = auth::token();
                                    let expires = crate::common::unix() + 30 * 86400;
                                    let _ = agent.store.lock().expect("store lock").set(&format!("{LAN_SESSION}{}", auth::token_hash(&token)), &expires.to_string());
                                    let _ = s.tx.send(say(Msg::reply(id, Ok(serde_json::Value::String(token))))).await;
                                    continue;
                                }
                                Err("wrong password".to_string())
                            }
                            Action::Resume { token } => {
                                let key = format!("{LAN_SESSION}{}", auth::token_hash(&token));
                                let ok = agent.get(&key).and_then(|e| e.parse::<u64>().ok()).is_some_and(|e| e > crate::common::unix());
                                owner |= ok;
                                if ok { Ok(()) } else { Err("the owner session ended: log in again".to_string()) }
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
                if agent.pulled_frame(&h, payload.len(), &b).await {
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
            // last seen now (unless the owner removed it meanwhile)
            let mut st = agent.store.lock().expect("store lock");
            if let Some(c) = st.camera(&agent.site, &device).ok().flatten() {
                let _ = st.upsert_camera(&agent.site, &device, &c.name, None, Some(now_ms()));
            }
        }
        eprintln!("homecamd: camera {device} disconnected");
        agent.announce_cameras().await;
    }
}
