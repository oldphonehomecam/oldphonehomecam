//! The agent's state: the store, the connected cameras, live video, clips pulled from cameras,
//! the link to the server; and what the owner's actions do to them.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use proto::{Action, CameraHealth, CameraSettings, Health, Hold, Keep, Kind, Ms, Msg, Places, Power, SiteInfo};
use store::db::Store;
use tokio::sync::{mpsc, Notify};

use super::session::{self, Out};
use crate::common::live::{Live, Watcher};
use crate::common::marks::{self, approved, approved_key, removed_key};
use crate::common::sync;
use crate::common::voice::Voices;
use crate::common::{auth, now_ms};

/// kv prefix of LAN owner sessions (token hash -> expiry, unix seconds)
pub(super) const LAN_SESSION: &str = "lan_session:";

/// What the link to the server carries out.
pub(super) enum LinkOut {
    Text(String),
    Bin(Bytes),
}

pub(super) struct Agent {
    pub(super) site: String,
    pub(super) store: Mutex<Store>,
    pub(super) store_root: std::path::PathBuf,
    pub(super) lan_ip: IpAddr,
    /// online cameras: their session's sender, to tell them to stream live
    pub(super) cameras: Mutex<HashMap<String, mpsc::Sender<Out>>>,
    pub(super) lives: Mutex<HashMap<String, Arc<Live>>>,
    /// what the owner says to them
    pub(super) voices: Voices,
    /// what each phone camera last said about its battery and heat
    pub(super) power: Mutex<HashMap<String, Power>>,
    pub(super) link: Mutex<Option<mpsc::Sender<LinkOut>>>,
    /// questions asked of the server over the link, waiting for its reply: by id
    pub(super) asks: Mutex<HashMap<u32, tokio::sync::oneshot::Sender<Result<serde_json::Value, String>>>>,
    pub(super) next_ask: std::sync::atomic::AtomicU32,
    /// clips held on a camera that someone is waiting for: their frames go straight through
    pub(super) pulls: Mutex<HashMap<String, Vec<Waiter>>>,
    pub(super) forward: Notify,
    /// a camera came or went: send the health report again
    pub(super) health_changed: Notify,
    /// a camera's settings or list changed: re-check whether homecamd-see is wanted
    pub(super) sight_changed: Notify,
    pub(super) limiter: auth::Limiter,
    /// UTC ms
    pub(super) started: Ms,
    /// the server it is linked to while it is in charge, and the token
    pub(super) server: Mutex<Option<(String, String)>>,
    /// the home's other computers
    pub(super) peers: super::peers::Peers,
    /// where it serves the app on the LAN: plain HTTP, HTTPS
    pub(super) serves: (Option<SocketAddr>, Option<SocketAddr>),
    /// its address outside the home network (`Config::public`)
    pub(super) public: Option<String>,
    /// the home's name (`<id>.<zone>`) and its certificate, once it has one (`names.rs`)
    pub(super) named: Mutex<Option<(String, Arc<crate::common::acme::Certs>)>>,
    /// the home got another name: say it on the network
    pub(super) renamed: Notify,
    /// the ready-made cameras this computer records
    pub(super) wifi: super::wifi::Wifi,
}

/// Who waits for a clip pulled from a camera.
#[derive(Clone)]
pub(super) enum Waiter {
    Viewer(mpsc::Sender<Out>),
    Server(mpsc::Sender<LinkOut>),
}

impl Agent {
    /// Ask the server a question about this home (a day recap: only the server makes them); an
    /// error when it isn't linked or doesn't answer within 10 s.
    pub(super) async fn ask_server(&self, query: proto::Query) -> Result<serde_json::Value, String> {
        let tx = self.link.lock().expect("link lock").clone().ok_or("not linked to a server")?;
        let id = self.next_ask.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (done, answer) = tokio::sync::oneshot::channel();
        self.asks.lock().expect("asks lock").insert(id, done);
        let r = async {
            tx.send(LinkOut::Text(Msg::Query { id, query }.to_json())).await.map_err(|_| "the server link closed".to_string())?;
            match tokio::time::timeout(std::time::Duration::from_secs(10), answer).await {
                Ok(Ok(r)) => r,
                Ok(Err(_)) => Err("the server link closed".into()),
                Err(_) => Err("the server didn't answer".into()),
            }
        }
        .await;
        self.asks.lock().expect("asks lock").remove(&id);
        r
    }

    /// Forward a live frame from `camera` only if at least one viewer is currently watching.
    pub(super) fn publish_live(&self, camera: &str, frame: Bytes) {
        let live = self.lives.lock().expect("lives lock").get(camera).cloned();
        if let Some(live) = live {
            live.publish(frame);
        }
    }

    pub(super) fn get(&self, key: &str) -> Option<String> {
        self.store.lock().expect("store lock").get(key).ok().flatten()
    }

    /// Where the home's video is kept (the owner's storage setting).
    pub(super) fn keep(&self) -> Keep {
        self.get("keep").and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default()
    }

    /// Where one camera's video is kept.
    pub(super) fn places(&self, camera: &str) -> Places {
        let settings = self.store.lock().expect("store lock").camera(&self.site, camera).ok().flatten().map_or_else(CameraSettings::default, |c| c.settings);
        self.keep().places_for(&settings)
    }

    /// Tell a connected camera (or all) whether to keep its clips.
    pub(super) async fn send_hold(&self, camera: Option<&str>) {
        let keep = self.keep();
        let txs: Vec<(String, mpsc::Sender<Out>)> =
            self.cameras.lock().expect("cameras lock").iter().filter(|(id, _)| camera.is_none_or(|c| c == id.as_str())).map(|(id, tx)| (id.clone(), tx.clone())).collect();
        for (id, tx) in txs {
            let hold = self.places(&id).camera.then_some(Hold { gb: keep.camera_gb, days: keep.camera_days });
            let _ = tx.send(Out::Text(Msg::Hold { hold }.to_json())).await;
        }
    }

    /// Someone wants a clip held on its camera: ask the camera, and pass its frames to them.
    pub(super) async fn pull(&self, hash: &str, who: Waiter) -> Result<(), String> {
        let piece = self.store.lock().expect("store lock").piece(hash).map_err(|e| e.to_string())?;
        let Some(p) = piece.filter(|p| p.held) else { return Err("not stored here".into()) };
        let tx = self.cameras.lock().expect("cameras lock").get(&p.camera).cloned();
        let Some(tx) = tx else { return Err("this video is kept on the camera, which is offline".into()) };
        self.pulls.lock().expect("pulls lock").entry(hash.to_string()).or_default().push(who);
        tx.send(Out::Text(Msg::Want { hashes: vec![hash.to_string()] }.to_json())).await.map_err(|_| "the camera just went offline".to_string())
    }

    /// A frame from a camera: true if it was a pulled clip's (passed on, not stored).
    pub(super) async fn pulled_frame(&self, h: &proto::Bin, len: usize, frame: &Bytes) -> bool {
        let Some(waiters) = sync::pull_waiters(&self.pulls, h, len) else { return false };
        for w in waiters {
            match w {
                Waiter::Viewer(tx) => {
                    let _ = tx.send(Out::Binary(frame.clone())).await;
                }
                Waiter::Server(tx) => {
                    let _ = tx.send(LinkOut::Bin(frame.clone())).await;
                }
            }
        }
        true
    }

    pub(super) fn has_server(&self) -> bool {
        self.server.lock().expect("server lock").is_some()
    }

    /// This machine's address on the home network now.
    pub(super) fn lan_ip(&self) -> IpAddr {
        session::lan_ip().unwrap_or(self.lan_ip)
    }

    pub(super) fn site_info(&self) -> SiteInfo {
        let online: Vec<String> = self.cameras.lock().expect("cameras lock").keys().cloned().collect();
        let st = self.store.lock().expect("store lock");
        let mut cameras = st.cameras(&self.site).unwrap_or_default();
        let recognises = super::sight::program().is_some();
        // a camera is online while connected; a Wi-Fi camera's recorder always is, so there it counts
        // whether the camera gives video
        for c in &mut cameras {
            c.online = online.contains(&c.id) && self.wifi.trouble(&c.id).is_none();
            c.pending = !approved(&st, &c.id);
            c.talks = c.online && self.voices.can(&c.id);
            c.recognises = recognises;
        }
        drop(st);
        SiteInfo { id: self.site.clone(), name: self.site_name(), tz: self.site_tz(), cameras, codecs: self.codecs(), keep: self.keep(), server: self.has_server(), hour12: self.hour12() }
    }

    /// How the home is doing (the health page).
    pub(super) fn health(&self) -> Health {
        let computers = self.computers();
        let cams = self.site_info().cameras;
        let power = self.power.lock().expect("power lock").clone();
        let st = self.store.lock().expect("store lock");
        let span = |camera: Option<&str>, kind| st.span(&self.site, camera, kind).unwrap_or_default();
        let cameras = cams
            .into_iter()
            .map(|c| CameraHealth {
                last_period: span(Some(&c.id), Kind::Period).1,
                last_still: span(Some(&c.id), Kind::Still).1,
                power: power.get(&c.id).copied(),
                retired: c.settings.retired,
                id: c.id,
                name: c.name,
                online: c.online,
                pending: c.pending,
                seen: c.seen,
            })
            .collect();
        Health {
            at: now_ms(),
            agent_online: true,
            agent_started: self.started,
            disk: crate::common::floor::disk(&st, &self.site),
            server_disk: None,
            server_linked: self.has_server().then(|| self.link.lock().expect("link lock").is_some()),
            unsent: if self.has_server() { st.unforwarded_count().unwrap_or(0) } else { 0 },
            cameras,
            lan: self.lan_urls(),
            computers,
        }
    }

    /// The addresses of its own pages (`0.0.0.0` stands for its LAN address): by its name first,
    /// when it has a certificate for it.
    pub(super) fn lan_urls(&self) -> Vec<String> {
        let (http, https) = self.serves;
        let lan = self.named_url().into_iter().chain(http.map(|a| self.url("http", a))).chain(https.map(|a| self.url("https", a)));
        self.public.clone().into_iter().chain(lan).collect()
    }

    /// Its HTTPS address, where a browser may use the camera: by its name (no warning) when it
    /// has a certificate for it, else by its address (self-signed: browsers warn once).
    pub(super) fn secure_url(&self) -> Option<String> {
        self.named_url().or_else(|| self.serves.1.map(|a| self.url("https", a)))
    }

    /// Its HTTPS address by the home's name, with a certificate for it.
    pub(super) fn named_url(&self) -> Option<String> {
        let port = self.serves.1?.port();
        let named = self.named.lock().expect("name lock");
        let (domain, certs) = named.as_ref()?;
        if !certs.has_cert() {
            return None;
        }
        Some(format!("https://{}:{port}", super::names::host(self.lan_ip(), domain)?))
    }

    pub(super) fn url(&self, scheme: &str, a: SocketAddr) -> String {
        let ip = if a.ip().is_unspecified() { self.lan_ip() } else { a.ip() };
        format!("{scheme}://{}", SocketAddr::new(ip, a.port()))
    }

    pub(super) fn site_name(&self) -> String {
        self.get("site_name").unwrap_or_else(|| self.site.clone())
    }

    /// The home's timezone: as the server set it, else this machine's.
    pub(super) fn site_tz(&self) -> String {
        self.get("site_tz").or_else(local_tz).unwrap_or_default()
    }

    fn hour12(&self) -> bool {
        marks::hour12(&self.store.lock().expect("store lock"))
    }

    /// What a browser session hears once it is in.
    pub(super) fn welcome(&self, owner: bool, settings: Option<CameraSettings>) -> Msg {
        Msg::Welcome { site: self.site.clone(), site_name: self.site_name(), tz: self.site_tz(), owner, settings, codecs: self.codecs(), hour12: self.hour12() }
    }

    /// Codec families every viewer seen in the last 30 days can decode (H.264 if none known).
    pub(super) fn codecs(&self) -> Vec<String> {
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
    /// May this camera ask to join? Not one the owner removed, until a person starts it again
    /// (`asks_again`), which forgets the removal.
    pub(super) fn may_ask(&self, id: &str, asks_again: bool) -> bool {
        let mut st = self.store.lock().expect("store lock");
        if st.get(&removed_key(id)).ok().flatten().is_none() {
            return true;
        }
        if asks_again {
            let _ = st.delete_key(&removed_key(id));
        }
        asks_again
    }

    pub(super) fn camera_joins(&self, id: &str, label: &str) -> (String, CameraSettings, bool, bool) {
        let mut st = self.store.lock().expect("store lock");
        let existing = st.camera(&self.site, id).ok().flatten();
        let label = if label.trim().is_empty() { "Camera" } else { label.trim() };
        let name = existing.as_ref().map_or_else(|| label.chars().take(60).collect(), |c| c.name.clone());
        let settings = st.upsert_camera(&self.site, id, &name, None, Some(now_ms())).map_or_else(|_| CameraSettings::default(), |c| c.settings);
        let approved = st.get(&approved_key(id)).ok().flatten().is_some() || st.get("owner").ok().flatten().is_none();
        if approved {
            let _ = st.set(&approved_key(id), "1");
        }
        drop(st);
        (name, settings, approved, existing.is_none())
    }

    /// Remember what a viewer plays (for the codec choice).
    pub(super) fn saw_viewer(&self, device: &str, codecs: &[String]) {
        let v = serde_json::json!({ "codecs": codecs, "seen": now_ms() });
        let _ = self.store.lock().expect("store lock").set(&format!("viewer:{device}"), &v.to_string());
    }

    pub(super) async fn to_server(&self, m: LinkOut) {
        let link = self.link.lock().expect("link lock").clone();
        if let Some(l) = link {
            let _ = l.send(m).await;
        }
    }

    pub(super) async fn announce_cameras(&self) {
        let info = self.site_info();
        self.to_server(LinkOut::Text(Msg::Cameras { cameras: info.cameras, codecs: info.codecs, keep: info.keep }.to_json())).await;
    }

    /// The owner deleted a period (here, or on the server: `to_server` false): drop it, and pass
    /// the delete on to the server and to the camera, once.
    pub(super) async fn forget(&self, camera: &str, period: &str, to_server: bool) -> Result<(), String> {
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
    pub(super) fn recent_forgets(&self, camera: Option<&str>) -> Vec<String> {
        let all = marks::recent_deletes(&mut self.store.lock().expect("store lock"), &self.site);
        all.into_iter().filter(|(cam, _)| camera.is_none_or(|c| c == cam)).map(|(camera, period)| Msg::Forget { camera, period }.to_json()).collect()
    }

    /// Apply an owner action; returns an error message on failure.
    pub(super) async fn act(&self, action: Action) -> Result<(), String> {
        let r = match action {
            Action::Login { .. } | Action::Resume { .. } => Ok(()),
            Action::SetKeep { keep, .. } => {
                if !keep.places.somewhere(self.has_server()) {
                    return Err("tick at least one place to keep the video".into());
                }
                let r = self.store.lock().expect("store lock").set("keep", &serde_json::to_string(&keep).expect("keep serializes"));
                self.send_hold(None).await;
                r
            }
            Action::SetCamera { camera, name, settings } => {
                if settings.keep.is_some_and(|p| !p.somewhere(self.has_server())) {
                    return Err("tick at least one place to keep this camera's video".into());
                }
                let r = self.store.lock().expect("store lock").upsert_camera(&self.site, &camera, &name, Some(&settings), None).map(|_| ());
                if r.is_ok() {
                    self.sight_changed.notify_one();
                    // a connected camera gets its new settings at once
                    let tx = self.cameras.lock().expect("cameras lock").get(&camera).cloned();
                    if let Some(tx) = tx {
                        let w = Msg::Welcome {
                            site: self.site.clone(),
                            site_name: self.get("site_name").unwrap_or_default(),
                            tz: self.get("site_tz").unwrap_or_default(),
                            owner: false,
                            settings: Some(settings),
                            codecs: self.codecs(),
                            hour12: self.hour12(),
                        };
                        let _ = tx.send(Out::Text(w.to_json())).await;
                    }
                    self.send_hold(Some(&camera)).await;
                }
                r
            }
            Action::RemoveCamera { camera } => {
                self.wifi.remove(&camera).await;
                let r = {
                    let mut st = self.store.lock().expect("store lock");
                    let _ = st.delete_key(&approved_key(&camera));
                    let _ = st.set(&removed_key(&camera), "1");
                    st.remove_camera(&self.site, &camera)
                };
                // and off it goes: it has to be approved again to come back
                let session = self.cameras.lock().expect("cameras lock").remove(&camera);
                if let Some(tx) = session {
                    let _ = tx.send(Out::Text(Msg::Error { message: "the owner removed this camera".into() }.to_json())).await;
                }
                self.sight_changed.notify_one();
                r
            }
            Action::ApproveCamera { camera } => {
                let r = self.store.lock().expect("store lock").set(&approved_key(&camera), "1");
                self.sight_changed.notify_one();
                r
            }
            Action::Computer { computer, what, .. } => return self.act_on_computer(&computer, what),
            Action::Say { camera, sound, volume, .. } => return self.say(&camera, sound, volume).await,
            Action::DeletePeriod { camera, period, .. } => {
                let r = self.forget(&camera, &period, true).await;
                self.announce_cameras().await;
                return r;
            }
        };
        self.announce_cameras().await;
        r.map_err(|e| e.to_string())
    }

    /// Play what the owner says on a camera: done once it starts to play.
    async fn say(&self, camera: &str, sound: String, volume: Option<u8>) -> Result<(), String> {
        let tx = self.cameras.lock().expect("cameras lock").get(camera).cloned().ok_or("the camera is offline")?;
        let own = self.store.lock().expect("store lock").camera(&self.site, camera).ok().flatten().and_then(|c| c.settings.voice);
        let (msg, asked) = self.voices.ask(camera, sound, volume.or(own).unwrap_or(proto::voice::VOLUME))?;
        // one that just went away: the wait ends by itself
        let _ = tx.send(Out::Text(msg.to_json())).await;
        self.voices.answer(asked).await
    }

    /// A watcher of a camera's live video; tells the camera to stream if it is the first.
    pub(super) async fn start_watching(&self, camera: &str) -> Watcher {
        let (w, first) = {
            let mut lives = self.lives.lock().expect("lives lock");
            lives.entry(camera.to_string()).or_default().watch()
        };
        if first {
            self.tell_camera(camera, true).await;
        }
        w
    }

    pub(super) async fn stop_watching(&self, camera: &str) {
        let last = {
            let mut lives = self.lives.lock().expect("lives lock");
            let last = lives.get(camera).is_some_and(|l| l.unwatch());
            if last {
                // drop the broadcast ring buffer once the last viewer leaves
                lives.remove(camera);
            }
            last
        };
        if last {
            self.tell_camera(camera, false).await;
        }
    }

    async fn tell_camera(&self, camera: &str, on: bool) {
        let tx = self.cameras.lock().expect("cameras lock").get(camera).cloned();
        if let Some(tx) = tx {
            let _ = tx.send(Out::Text(Msg::Watch { site: self.site.clone(), camera: camera.into(), on }.to_json())).await;
        }
    }

    /// The owner's password verifier, from the server; a new password ends the LAN sessions of
    /// the old one.
    pub(super) fn set_owner(&self, verifier: &str) {
        let mut st = self.store.lock().expect("store lock");
        if st.get("owner").ok().flatten().as_deref() != Some(verifier) {
            for (k, _) in st.get_prefix(LAN_SESSION).unwrap_or_default() {
                let _ = st.delete_key(&k);
            }
        }
        let _ = st.set("owner", verifier);
    }

    /// The home's name, timezone and clock, as the server has them.
    pub(super) fn set_site(&self, name: &str, tz: &str, hour12: bool) {
        let mut st = self.store.lock().expect("store lock");
        let _ = st.set("site_name", name);
        let _ = st.set("site_tz", tz);
        let _ = st.set(marks::HOUR12, if hour12 { "1" } else { "0" });
    }
}

/// This machine's timezone (IANA name), for a home without a server to say it.
fn local_tz() -> Option<String> {
    if let Some(tz) = std::env::var("TZ").ok().map(|t| t.trim_start_matches(':').to_string()).filter(|t| t.contains('/')) {
        return Some(tz);
    }
    jiff::tz::TimeZone::try_system().ok()?.iana_name().map(String::from)
}
