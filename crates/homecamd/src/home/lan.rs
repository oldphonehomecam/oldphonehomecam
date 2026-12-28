//! The home computer's own page on the home network: the web app, and `/ws/view`, where browser cameras
//! and viewers talk to it. Anyone on the home network may watch and add a camera (which then waits
//! for the owner's approval); the owner's actions need the owner password. From outside the home
//! network, cameras are refused and viewing needs the owner password.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message as WsMsg, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::Router;
use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use protocol::{Action, Msg, Query, Role, WifiAct};
use storage::db::safe_id;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use super::connection::{self, Connection, In, Out};
use super::this_computer::{ThisComputer, Waiter, LAN_LOGIN};
use crate::common::sync::{self, Inbox};
use crate::common::{auth, marks, now_ms, unix};

/// The web app as the home computer serves it, and `/ws/view` bridged into a connection (viewers, and
/// cameras when served over HTTPS).
pub(super) fn app(computer: Arc<ThisComputer>, web: Option<PathBuf>) -> Router {
    let mut app = Router::new()
        .route("/ws/view", get(view))
        .route("/files", get(super::files::files))
        .route("/files/", get(super::files::files))
        .route("/files/{*path}", get(super::files::files))
        // no_owner: no owner password yet (set on the home computer), so any camera here joins
        .route("/ws/computer", get(super::computers::answer))
        // where the home's cameras may send, the computer in charge first
        .route("/api/computers", get(|State(a): State<Arc<ThisComputer>>| async move { axum::Json(serde_json::json!({ "in_charge": a.in_charge(), "urls": a.all_urls() })) }))
        .route("/api/me", get(me))
        .route("/api/setup", post(setup))
        .route("/api/status", get(|State(a): State<Arc<ThisComputer>>| async move { axum::Json(status(&a)) }))
        .route(
            "/api/discover",
            post(|State(a): State<Arc<ThisComputer>>| async move {
                axum::Json(serde_json::json!([{ "id": a.home_id, "name": a.home_name(), "secure": a.secure_url(), "secure_ip": a.serves.1.map(|s| a.url("https", s)) }]))
            }),
        );
    if let Some(dir) = web.filter(|d| d.is_dir()) {
        app = app.fallback_service(crate::common::web_app(&dir));
    } else {
        #[cfg(feature = "embed-web")]
        {
            app = app.fallback(crate::common::web_embed::serve);
        }
    }
    app.layer(axum::middleware::from_fn_with_state(computer.clone(), elsewhere)).with_state(computer)
}

/// While another computer is in charge of the home, this one's pages are there: browsers are sent
/// on, and cameras are turned away, so that they try the next address they know.
async fn elsewhere(State(computer): State<Arc<ThisComputer>>, r: Request, next: Next) -> Response {
    let path = r.uri().path();
    if computer.in_charge() || matches!(path, "/ws/computer" | "/api/computers" | "/api/status" | "/api/discover") {
        return next.run(r).await;
    }
    let port = r.headers().get(header::HOST).and_then(|h| h.to_str().ok()).and_then(|h| h.rsplit_once(':')).and_then(|(_, p)| p.parse::<u16>().ok());
    let https = computer.serves.1.is_some_and(|a| Some(a.port()) == port);
    let Some(there) = computer.boss_url(https) else {
        // the one in charge just went, and this one takes over; or this one just started
        let text = if path.starts_with("/api/") || path.starts_with("/ws/") { "no computer of the home is in charge yet" } else { WAIT };
        return (StatusCode::SERVICE_UNAVAILABLE, [(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::REFRESH, "3")], text).into_response();
    };
    if path == "/api/me" {
        // a page that is open already goes there by itself
        return (StatusCode::MISDIRECTED_REQUEST, axum::Json(serde_json::json!({ "moved": there }))).into_response();
    }
    if path.starts_with("/api/") || path.starts_with("/ws/") {
        return (StatusCode::SERVICE_UNAVAILABLE, "another computer of the home is in charge").into_response();
    }
    let rest = r.uri().path_and_query().map_or("/", |p| p.as_str());
    Redirect::temporary(&format!("{there}{rest}")).into_response()
}

/// The page meanwhile: it loads again by itself.
const WAIT: &str = r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>One moment · Old Phone Home Cam</title>
<style>:root{color-scheme:light dark}body{font:1rem/1.5 system-ui,sans-serif;max-width:32rem;margin:20vh auto 0;padding:0 1rem}h1{font-size:1.4rem}</style>
<h1>One moment…</h1><p>The home's main computer isn't answering. This one takes over in less than a minute, and this page then opens by itself. The cameras go on recording.</p></html>"#;

/// The home in a few numbers, for the sign on the home computer's bar (`homecamd-tray`).
fn status(a: &ThisComputer) -> serde_json::Value {
    let s = a.home_info();
    let joining = a.joining().map(|j| match j {
        Ok(code) => serde_json::json!({ "code": code }),
        Err(why) => serde_json::json!({ "why": why }),
    });
    let live = s.cameras.iter().filter(|c| !c.pending && !c.settings.retired);
    serde_json::json!({
        "name": s.name,
        "cameras": live.clone().count(),
        "online": live.filter(|c| c.online).count(),
        "waiting": s.cameras.iter().filter(|c| c.pending).count(),
        "in_charge": a.in_charge(),
        "joining": joining,
    })
}

/// Who asks: `setup` says that this browser is on the home computer itself, and the home has no owner
/// yet, so it may make one.
async fn me(State(a): State<Arc<ThisComputer>>, ConnectInfo(caller): ConnectInfo<SocketAddr>, headers: HeaderMap) -> axum::Json<serde_json::Value> {
    let setup = may_set_up(&a, caller, &headers);
    axum::Json(serde_json::json!({ "owner": false, "lan": true, "no_owner": a.get("owner").is_none(), "setup": setup }))
}

/// Only at the home computer, only once: a browser there, on its own address. The address in `Host`
/// keeps out a web page that gave its own name this computer's address.
fn may_set_up(a: &ThisComputer, caller: SocketAddr, headers: &HeaderMap) -> bool {
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let here = matches!(host.rsplit_once(':').map_or(host, |(h, _)| h), "localhost" | "127.0.0.1");
    here && browser(a.public.is_some(), caller, headers).ip().is_loopback() && a.get("owner").is_none() && !a.has_cloud()
}

#[derive(serde::Deserialize)]
struct Setup {
    name: String,
    password: String,
}

/// The home's name and owner password, the first time. (Asked as JSON, which another home's page can't
/// send here.) Answers with the owner's login.
async fn setup(State(a): State<Arc<ThisComputer>>, ConnectInfo(caller): ConnectInfo<SocketAddr>, headers: HeaderMap, axum::Json(s): axum::Json<Setup>) -> Response {
    let no = |code: StatusCode, why: &str| (code, why.to_string()).into_response();
    if !may_set_up(&a, caller, &headers) {
        return no(StatusCode::FORBIDDEN, "this is done once, on the home computer itself");
    }
    let name = s.name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return no(StatusCode::BAD_REQUEST, "give the home a name of 1 to 60 characters");
    }
    if s.password.chars().count() < 10 {
        return no(StatusCode::BAD_REQUEST, "use at least 10 characters for the password");
    }
    a.set_owner(&auth::hash_password(&s.password));
    let _ = a.store.lock().expect("store lock").set("home_name", name);
    a.renamed.notify_one();
    axum::Json(serde_json::json!({ "login": new_login(&a), "urls": a.lan_urls() })).into_response()
}

/// An owner's login that a browser keeps, like the server's cookie.
fn new_login(a: &ThisComputer) -> String {
    let token = auth::token();
    let expires = unix() + 30 * 86400;
    let _ = a.store.lock().expect("store lock").set(&format!("{LAN_LOGIN}{}", auth::token_hash(&token)), &expires.to_string());
    token
}

async fn view(State(computer): State<Arc<ThisComputer>>, ConnectInfo(caller): ConnectInfo<SocketAddr>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    let caller = browser(computer.public.is_some(), caller, &headers);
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

/// The browser's address. A home with a public address (`PUBLIC_URL`) sits behind a reverse
/// proxy, which connects from this computer and names the browser in `X-Forwarded-For`: without
/// this, everyone coming through it would count as on the home network.
fn browser(proxied: bool, caller: SocketAddr, headers: &HeaderMap) -> SocketAddr {
    if !proxied || !caller.ip().is_loopback() {
        return caller;
    }
    let forwarded = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()?.trim().parse().ok());
    // no header from the proxy: an address that is no one's home network
    SocketAddr::new(forwarded.unwrap_or_else(|| std::net::Ipv4Addr::UNSPECIFIED.into()), caller.port())
}

/// One browser connection (camera or viewer), until the browser goes away or is refused.
async fn serve(computer: Arc<ThisComputer>, mut s: Connection) {
    let Some(In::Open { caller }) = s.rx.recv().await else { return };
    let lan = caller.ip().is_loopback() || connection::same_network(computer.lan_ip(), caller.ip());
    let mut c = Conn { computer, tx: s.tx, caller, lan, role: None, device: String::new(), owner: false, challenge: None, inbox: Inbox::default(), watching: HashMap::new() };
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

/// A camera asked to prove its key.
struct Challenge {
    nonce: String,
    id: String,
    label: String,
    key: String,
    /// a person started it just now: if the owner removed it, it may ask to join again
    asks_again: bool,
    /// it can play what the owner says
    talks: bool,
}

struct Conn {
    computer: Arc<ThisComputer>,
    tx: mpsc::Sender<Out>,
    caller: SocketAddr,
    /// on the home network
    lan: bool,
    /// set once the browser is in: a viewer after hello, a camera after its key's proof
    role: Option<Role>,
    device: String,
    owner: bool,
    challenge: Option<Challenge>,
    inbox: Inbox,
    /// live video sent to this viewer, by camera
    watching: HashMap<String, JoinHandle<()>>,
}

impl Conn {
    async fn say(&self, m: Msg) {
        let _ = self.tx.send(Out::Text(m.to_json())).await;
    }

    /// Tell the browser why, and end the connection (returns false, for `text`).
    async fn refuse(&self, why: &str) -> bool {
        self.say(Msg::Error { message: why.into() }).await;
        false
    }

    /// A message from the browser; false ends the connection.
    async fn text(&mut self, t: &str) -> bool {
        if self.role.is_none() && protocol::other_version(t) {
            return self.refuse(protocol::OTHER_VERSION).await;
        }
        let Ok(msg) = Msg::from_json(t) else { return true };
        let can_watch = self.lan || self.owner;
        match (msg, self.role) {
            (Msg::Hello { role, camera, name, codecs, key, fresh, talks, .. }, None) if self.challenge.is_none() => {
                let camera = Challenge { nonce: auth::token(), id: camera.unwrap_or_default(), label: name.unwrap_or_default(), key: key.unwrap_or_default(), asks_again: fresh, talks };
                return self.hello(role, &codecs, camera).await;
            }
            (Msg::Proof { sig }, None) => return self.proof(&sig).await,
            (Msg::Have { pieces }, Some(Role::Camera)) => self.have(pieces).await,
            (Msg::Power(p), Some(Role::Camera)) => {
                self.computer.power.lock().expect("power lock").insert(self.device.clone(), p);
            }
            (Msg::Said { id, error }, Some(Role::Camera)) => self.computer.voices.said(&self.device, id, error),
            (Msg::Query { id, query }, Some(Role::Viewer)) if can_watch => self.query(id, &query).await,
            (Msg::Watch { camera, on, .. }, Some(Role::Viewer)) if can_watch => self.watch(camera, on).await,
            (Msg::Do { id, action }, Some(_)) => self.act(id, action).await,
            (Msg::Wifi { id, what }, Some(Role::Viewer)) => self.wifi(id, what).await,
            _ => {}
        }
        true
    }

    /// A viewer is in; a camera must first prove it holds its key.
    async fn hello(&mut self, role: Role, codecs: &[String], c: Challenge) -> bool {
        if !safe_id(&c.id) {
            return self.refuse("a device id (letters, digits, '-') is required").await;
        }
        if role == Role::Camera {
            // a camera is its key: prove it holds it
            if c.key.is_empty() || auth::camera_id(&c.key) != c.id {
                return self.refuse("this camera page is out of date: reload it").await;
            }
            self.say(Msg::Challenge { nonce: c.nonce.clone() }).await;
            self.challenge = Some(c);
            return true;
        }
        self.computer.saw_viewer(&c.id, codecs);
        self.role = Some(role);
        self.device = c.id;
        self.say(self.computer.welcome(self.owner, None)).await;
        true
    }

    /// The camera's proof: in if approved (the newest connection of a camera wins), else it waits.
    async fn proof(&mut self, sig: &str) -> bool {
        let Some(Challenge { nonce, id, label, key, asks_again, talks }) = self.challenge.take() else { return false };
        if !auth::camera_proof_ok(&key, &nonce, sig) {
            return self.refuse("the camera's key did not check out").await;
        }
        let computer = self.computer.clone();
        // the owner removed it: it stays out until a person starts it again (not a reconnect,
        // which would put it straight back on the waiting list)
        if !computer.may_ask(&id, asks_again) {
            eprintln!("homecamd: camera {id} from {} was removed by the owner: refused", self.caller);
            return self.refuse("the owner removed this camera").await;
        }
        // from outside the home network (a home behind a proxy, `PUBLIC_URL`), only a camera the
        // owner approved already, here or by joining through the server: no waiting list
        if !self.lan && !marks::approved(&computer.store.lock().expect("store lock"), &id) {
            return self.refuse("cameras must be on the home network").await;
        }
        let (name, settings, approved, new) = computer.camera_joins(&id, &label);
        if !approved {
            eprintln!("homecamd: camera {id} ({name}) from {} waits for the owner's approval", self.caller);
            // the owner outside sees it now, not on the next minute's announce
            if new {
                computer.announce_cameras().await;
            }
            return self.refuse("waiting for the owner to approve this camera").await;
        }
        computer.voices.joined(&id, talks);
        // a reconnect, or another tab
        let old = computer.cameras.lock().expect("cameras lock").insert(id.clone(), self.tx.clone());
        if let Some(old) = old {
            let _ = old.send(Out::Text(Msg::Replaced.to_json())).await;
        }
        computer.health_changed.notify_one();
        eprintln!("homecamd: camera {id} ({name}) connected from {}", self.caller);
        self.role = Some(Role::Camera);
        self.device = id;
        self.say(computer.welcome(self.owner, Some(settings))).await;
        let certificates = computer.certificates();
        if !certificates.is_empty() {
            self.say(Msg::Home { certificates }).await;
        }
        computer.send_camera_retention(Some(&self.device)).await;
        for m in computer.recent_forgets(Some(&self.device)) {
            let _ = self.tx.send(Out::Text(m)).await;
        }
        computer.announce_cameras().await;
        true
    }

    /// What the camera has: want what the store lacks, acknowledge the rest.
    async fn have(&mut self, pieces: Vec<domain::Piece>) {
        let computer = &self.computer;
        let (home_id, camera) = (computer.home_id.clone(), self.device.clone());
        // video kept on the camera only: listed here, the bytes stay there
        let places = computer.places(&camera);
        let on_camera_only = !places.home && !places.cloud;
        let (want, ack) = self.inbox.have(&computer.store, pieces, |p| p.home_id == home_id && p.camera == camera && !p.kind.is_recap(), |_| on_camera_only);
        if !want.is_empty() {
            self.say(Msg::Want { hashes: want }).await;
        }
        if !ack.is_empty() {
            self.say(Msg::Ack { hashes: ack }).await;
        }
    }

    async fn query(&self, id: u32, query: &Query) {
        let computer = &self.computer;
        let reply = match query {
            Query::Homes => Ok(serde_json::to_value(vec![computer.home_info()]).expect("homes serialize")),
            Query::Health { .. } => Ok(serde_json::to_value(computer.health()).expect("health serializes")),
            // only the server makes them: asked through the link when there is one
            Query::DayRecap { .. } => computer.ask_cloud(query.clone()).await,
            Query::Fetch { hash } => match sync::stream_piece(&computer.store, hash, self.tx.clone(), Out::Binary).await {
                Ok(true) => Ok(serde_json::Value::Null),
                Ok(false) => computer.pull(hash, Waiter::Viewer(self.tx.clone())).await.map(|()| serde_json::Value::Null),
                Err(e) => Err(e),
            },
            q => sync::query(&computer.store, q),
        };
        self.say(Msg::reply(id, reply)).await;
    }

    /// Start or stop sending a camera's live video to this viewer.
    async fn watch(&mut self, camera: String, on: bool) {
        if let Some(h) = self.watching.remove(&camera) {
            h.abort();
            self.computer.stop_watching(&camera).await;
        }
        if on {
            let mut w = self.computer.start_watching(&camera).await;
            let tx = self.tx.clone();
            self.watching.insert(
                camera,
                tokio::spawn(async move {
                    while let Some(f) = w.next().await {
                        if tx.send(Out::Binary(f)).await.is_err() {
                            break;
                        }
                    }
                }),
            );
        }
    }

    /// The owner's login, resuming a login, or an owner action.
    async fn act(&mut self, id: u32, action: Action) {
        let r = match action {
            Action::Login { password } => match self.login(&password).await {
                // a login the browser keeps, like the server's cookie
                Ok(token) => return self.say(Msg::reply(id, Ok(serde_json::Value::String(token)))).await,
                Err(e) => Err(e),
            },
            Action::Resume { token } => {
                let key = format!("{LAN_LOGIN}{}", auth::token_hash(&token));
                let ok = self.computer.get(&key).and_then(|e| e.parse::<u64>().ok()).is_some_and(|e| e > unix());
                self.owner |= ok;
                if ok {
                    Ok(())
                } else {
                    Err("the owner login ended: log in again".to_string())
                }
            }
            _ if !self.owner => Err("the owner password is needed for this".to_string()),
            // answered once the camera plays it: the rest goes on meanwhile
            a @ Action::Say { .. } => {
                let (computer, tx) = (self.computer.clone(), self.tx.clone());
                tokio::spawn(async move {
                    let r = computer.act(a).await;
                    let _ = tx.send(Out::Text(Msg::reply(id, r.map(|()| serde_json::Value::Null)).to_json())).await;
                });
                return;
            }
            a => self.computer.act(a).await,
        };
        self.say(Msg::reply(id, r.map(|()| serde_json::Value::Null))).await;
    }

    /// The owner about Wi-Fi cameras: at home only, since it carries a camera's login. Looking takes
    /// a while: the rest goes on meanwhile.
    async fn wifi(&self, id: u32, what: WifiAct) {
        let refused = if !self.owner {
            Some("the owner password is needed for this")
        } else if !self.lan {
            Some("Wi-Fi cameras are added at home, on the home's Wi-Fi")
        } else {
            None
        };
        if let Some(why) = refused {
            return self.say(Msg::reply(id, Err(why.into()))).await;
        }
        let (computer, tx) = (self.computer.clone(), self.tx.clone());
        tokio::spawn(async move {
            let r = super::wifi::act(&computer, what).await;
            let _ = tx.send(Out::Text(Msg::reply(id, r).to_json())).await;
        });
    }

    /// Check the owner password (slowly when wrong, and limited per address); the new login's
    /// token when right, else why not, in the server's words.
    async fn login(&mut self, password: &str) -> Result<String, String> {
        let computer = &self.computer;
        let ip = self.caller.ip();
        let wait = computer.limiter.wait_s(ip);
        if wait > 0 {
            return Err(format!("too many wrong tries: wait {wait} s"));
        }
        let ok = computer.get("owner").is_some_and(|v| auth::verify_password(&v, password));
        computer.limiter.record(ip, ok);
        if !ok {
            tokio::time::sleep(Duration::from_millis(800)).await;
            return Err(format!("wrong password: {} tries left", computer.limiter.left(ip)));
        }
        self.owner = true;
        Ok(new_login(computer))
    }

    /// A binary frame from a camera: live video, a pulled video's, or a piece for the store.
    async fn binary(&mut self, b: Bytes) {
        if self.role != Some(Role::Camera) {
            return;
        }
        let computer = &self.computer;
        let Some((h, payload)) = protocol::decode_bin(&b) else { return };
        if h.id.starts_with("live/") {
            computer.publish_live(&self.device, b);
            return;
        }
        if computer.pulled_frame(&h, payload.len(), &b).await {
            return;
        }
        match self.inbox.take_frame(&h, payload) {
            Ok(Some((piece, bytes))) => {
                let hash = piece.hash.clone();
                let a = computer.clone();
                let res = tokio::task::spawn_blocking(move || -> Result<(), String> {
                    let prepared = storage::db::Store::prepare_put(&a.store_root, &piece, &bytes).map_err(|e| e.to_string())?;
                    a.store.lock().expect("store lock").commit_put(prepared).map_err(|e| e.to_string())?;
                    Ok(())
                })
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);
                match res {
                    Ok(()) => {
                        self.say(Msg::Ack { hashes: vec![hash] }).await;
                        computer.forward.notify_one();
                    }
                    Err(e) => eprintln!("homecamd: camera {}: {e}", self.device),
                }
            }
            Ok(None) => {}
            Err(e) => eprintln!("homecamd: camera {}: {e}", self.device),
        }
    }

    /// The browser went away: stop its live video; a camera goes offline (last seen now).
    async fn close(self) {
        let computer = &self.computer;
        for (camera, h) in self.watching {
            h.abort();
            computer.stop_watching(&camera).await;
        }
        if self.role != Some(Role::Camera) {
            return;
        }
        {
            let mut cameras = computer.cameras.lock().expect("cameras lock");
            if cameras.get(&self.device).is_some_and(|t| t.same_channel(&self.tx)) {
                cameras.remove(&self.device);
                computer.health_changed.notify_one();
            }
        }
        {
            // last seen now (unless the owner removed it meanwhile)
            let mut st = computer.store.lock().expect("store lock");
            if let Some(c) = st.camera(&computer.home_id, &self.device).ok().flatten() {
                let _ = st.upsert_camera(&computer.home_id, &self.device, &c.name, None, Some(now_ms()));
            }
        }
        eprintln!("homecamd: camera {} disconnected", self.device);
        computer.announce_cameras().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxied_browsers_are_not_home() {
        let local: SocketAddr = "127.0.0.1:5000".parse().unwrap();
        let mut h = HeaderMap::new();
        // no public address: this computer is this computer
        assert_eq!(browser(false, local, &h), local);
        // behind the proxy: the address it names, or none at all
        assert!(!browser(true, local, &h).ip().is_loopback());
        h.insert("x-forwarded-for", "203.0.113.9, 127.0.0.1".parse().unwrap());
        assert_eq!(browser(true, local, &h).ip().to_string(), "203.0.113.9");
        // straight from the home network, the header changes nothing
        let lan: SocketAddr = "192.168.1.20:5000".parse().unwrap();
        assert_eq!(browser(true, lan, &h), lan);
    }
}
