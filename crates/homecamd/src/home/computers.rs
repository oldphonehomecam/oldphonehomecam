//! Several computers in one home (docs/ARCHITECTURE.md, Several home computers): one is in charge
//! and does everything a home's only computer does; the others keep a copy of all it has and watch
//! it. When it's gone for 30 s the next one takes over, and gives it back once it has caught up.
//!
//! - who: each has a key; the owner lets a new one in, by the 4 digits both show. A record per
//!   computer (`computer:<id>`) and which one is the main (`main`) are settings all of them share.
//! - talking: the one that joined later connects to the earlier ones' `/ws/computer`, over TLS. Their
//!   certificates are self-signed, so each signs the certificate it sees with its key: one in
//!   between can't pass for either.
//! - the copy: settings with the time they changed (the newest wins), and pieces, named by their
//!   content. Both can take in recordings at the same time, cut off from each other, and end up
//!   the same: nothing needs a majority.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::ws::{Message as WsMsg, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use domain::{ComputerHealth, Disk, Ms};
use futures_util::{SinkExt, StreamExt};
use protocol::computer::{code, signed, ComputerMsg, Secrets, VERSION};
use protocol::{ComputerAct, Msg};
use recorder::DeviceKey;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Message as TMsg;

use super::this_computer::ThisComputer;
use super::{connection, Error};
use crate::common::floor;
use crate::common::sync::{self, Inbox};
use crate::common::{auth, now_ms};

/// Whose computer this is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Join {
    /// its own home's: the first one
    Own,
    /// it joins the home of its home found on this network
    Found,
    /// it joins the home whose HTTPS page is here
    At(SocketAddr),
}

/// How long things take; tests use shorter ones.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    /// between two signs of life
    pub beat: Duration,
    /// without any, a computer counts as gone
    pub dead: Duration,
    /// how long one that just started waits to hear from the others, and a lesser one for a better
    pub patience: Duration,
}

impl Default for Times {
    fn default() -> Self {
        Self { beat: Duration::from_secs(5), dead: Duration::from_secs(30), patience: Duration::from_secs(10) }
    }
}

/// Fewer pieces than this to copy, and a computer has caught up (new ones keep coming).
const CAUGHT_UP: u64 = 20;
/// The files a computer in charge gives the others, under the store.
const FILES: [&str; 5] = ["name.json", "name-cert/cert.pem", "name-cert/key.pem", "name-cert/issued", "name-cert/account.json"];
const SERVER_FILE: &str = "cloud-link.json";
const RECORD: &str = "computer:";

/// A computer of the home, as all of them have it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
struct Computer {
    key: String,
    name: String,
    /// UTC ms
    joined: Ms,
    /// where it answers, `<ip>:<port>`
    at: String,
    /// SHA-256 of its certificate, as it says itself: the home's cameras send only to these
    #[serde(default)]
    certificate: String,
}

/// How a computer said it is.
#[derive(Clone, Default)]
struct Beat {
    ready: bool,
    charge: bool,
    behind: u64,
    disk: Disk,
    urls: Vec<String>,
}

struct Live {
    /// of its present connection: messages that go before pieces
    say: Option<mpsc::UnboundedSender<connection::Out>>,
    connection: u64,
    heard: Instant,
    heard_ms: Ms,
    /// it sent all its settings (the first beat follows them)
    synced: bool,
    beat: Beat,
}

/// One that asks to join.
struct Pending {
    name: String,
    code: String,
    yes: watch::Sender<Option<bool>>,
}

/// This computer among the home's.
pub(super) struct Computers {
    key: DeviceKey,
    name: String,
    times: Times,
    /// SHA-256 of its own certificate
    certificate: String,
    /// where its HTTPS page is; none: it can't have others
    port: Option<u16>,
    join: Join,
    dir: PathBuf,
    /// its own settings say which server the home is linked to: not what another computer says
    own_link: bool,
    live: Mutex<HashMap<String, Live>>,
    pending: Mutex<HashMap<String, Pending>>,
    /// joining: the code to show, or why not
    joining: Mutex<Result<String, String>>,
    /// others' addresses as they say them on the network now
    seen: Mutex<HashMap<String, SocketAddr>>,
    dialing: Mutex<HashSet<String>>,
    connections: AtomicU64,
    ready: AtomicBool,
    started: Instant,
    /// since when nobody is known to be in charge
    vacant: Mutex<Option<Instant>>,
    pub(super) charge: watch::Sender<bool>,
}

/// A computer, to say who is in charge: the main one first, then by when they joined.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Standing {
    pub rank: (bool, Ms, String),
    pub ready: bool,
    pub charge: bool,
}

/// Is `me` in charge, with these others alive? The best one that is ready is. When a better one is
/// here but not ready, and nobody is in charge, it gets `patience` to become so (both just started).
pub fn leads(me: &Standing, others: &[Standing], vacant: Duration, patience: Duration) -> bool {
    let better = || others.iter().filter(|o| o.rank < me.rank);
    if !me.ready || better().any(|o| o.ready) {
        return false;
    }
    me.charge || better().next().is_none() || (!others.iter().any(|o| o.charge) && vacant >= patience)
}

impl Computers {
    pub(super) fn new(dir: &std::path::Path, port: Option<u16>, join: Join, times: Times, alone: bool, own_link: bool) -> Result<Self, Error> {
        let name = std::env::var("COMPUTER_NAME").ok().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).or_else(platform::host_name).unwrap_or_else(|| "Computer".into());
        let certificate = std::fs::read(dir.join("computer-tls.crt")).ok().and_then(|pem| {
            use rustls::pki_types::pem::PemObject;
            rustls::pki_types::CertificateDer::from_pem_slice(&pem).ok().map(|c| domain::hash(&c))
        });
        let file = dir.join("computer.key");
        let key = DeviceKey::load(&file)?;
        #[cfg(unix)]
        std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        Ok(Self {
            key,
            name,
            times,
            certificate: certificate.unwrap_or_default(),
            port,
            join,
            dir: dir.into(),
            own_link,
            live: Mutex::default(),
            pending: Mutex::default(),
            joining: Mutex::new(Err("looking for the home".into())),
            seen: Mutex::default(),
            dialing: Mutex::default(),
            connections: AtomicU64::new(1),
            ready: AtomicBool::new(false),
            started: Instant::now(),
            vacant: Mutex::new(Some(Instant::now())),
            charge: watch::Sender::new(alone),
        })
    }
}

/// The home's computers by id, this one too; none while it is the only one.
fn records(computer: &ThisComputer) -> HashMap<String, Computer> {
    let rows = computer.store.lock().expect("store lock").get_prefix(RECORD).unwrap_or_default();
    rows.into_iter().filter_map(|(k, v)| Some((k[RECORD.len()..].to_string(), serde_json::from_str(&v).ok()?))).collect()
}

/// The server the home is linked to, as the computer in charge said it.
pub(super) fn cloud_link(dir: &std::path::Path) -> Option<(String, String)> {
    serde_json::from_slice(&std::fs::read(dir.join(SERVER_FILE)).ok()?).ok()
}

/// Has this computer company, or does it look for it? Decides whether it may be in charge at once.
pub(super) fn alone(store: &storage::db::Store, joins: bool) -> bool {
    !joins && store.get_prefix(RECORD).is_ok_and(|r| r.len() < 2) && store.get("out").is_ok_and(|o| o.is_none())
}

impl ThisComputer {
    pub(super) fn in_charge(&self) -> bool {
        *self.computers.charge.borrow()
    }

    /// Where the others reach this computer.
    fn answers_at(&self) -> Option<String> {
        self.serves.1.map(|a| SocketAddr::new(if a.ip().is_unspecified() { self.lan_ip() } else { a.ip() }, a.port()).to_string())
    }

    /// The certificates of the home's computers, this one's first; none without a secure page.
    pub(super) fn certificates(&self) -> Vec<String> {
        let own = self.computers.certificate.clone();
        let mut v: Vec<String> = records(self).into_iter().filter(|(id, _)| *id != self.computers.key.id).map(|(_, c)| c.certificate).filter(|c| !c.is_empty() && *c != own).collect();
        v.sort_unstable();
        std::iter::once(own).filter(|c| !c.is_empty()).chain(v).collect()
    }

    /// Tell the cameras here when the home's computers changed.
    fn tell_cameras(&self, told: &mut Vec<String>) {
        let now = self.certificates();
        if *told != now {
            let m = Msg::Home { certificates: now.clone() }.to_json();
            for tx in self.cameras.lock().expect("cameras lock").values() {
                let _ = tx.try_send(connection::Out::Text(m.clone()));
            }
            *told = now;
        }
    }

    /// This computer's id, when the home has several.
    pub(super) fn several(&self) -> Option<String> {
        (records(self).len() > 1).then(|| self.computers.key.id.clone())
    }

    /// A page of the computer in charge, for a browser that opened this one: over HTTPS, or not.
    pub(super) fn boss_url(&self, https: bool) -> Option<String> {
        let live = self.computers.live.lock().expect("live lock");
        // not one that just went quiet: its page wouldn't open
        let boss = live.values().find(|l| l.beat.charge && l.say.is_some())?;
        let want = if https { "https://" } else { "http://" };
        boss.beat.urls.iter().find(|u| u.starts_with(want)).cloned()
    }

    /// The pages of the home's other computers known now, the one in charge first: where its
    /// cameras may send when this one is off. The home's certificate is for all of them, so a
    /// browser camera gets each one's name before that computer uses it itself.
    pub(super) fn all_urls(&self) -> Vec<String> {
        let domain = self.named.lock().expect("name lock").as_ref().filter(|(_, certs)| certs.has_cert()).map(|(d, _)| d.clone());
        let live = self.computers.live.lock().expect("live lock");
        let mut v: Vec<&Live> = live.values().filter(|l| l.heard.elapsed() < self.computers.times.dead).collect();
        v.sort_by_key(|l| !l.beat.charge);
        let named = |l: &Live| {
            let at: SocketAddr = l.beat.urls.iter().find_map(|u| u.strip_prefix("https://")?.parse().ok())?;
            Some(format!("https://{}:{}", super::names::host(at.ip(), domain.as_deref()?)?, at.port()))
        };
        let mut urls: Vec<String> = v.iter().flat_map(|l| named(l).into_iter().chain(l.beat.urls.iter().cloned())).collect();
        urls.dedup();
        urls
    }

    /// Joining: the code to compare, or why there is none; none once in, or for a home's own.
    pub(super) fn joining(&self) -> Option<Result<String, String>> {
        let me = &self.computers;
        (me.join != Join::Own && !records(self).contains_key(&me.key.id)).then(|| me.joining.lock().expect("joining lock").clone())
    }

    /// The home's computers for its pages: when there are several, or one asks to join.
    pub(super) fn computers(&self) -> Vec<ComputerHealth> {
        let me = &self.computers;
        let known = records(self);
        let main = self.get("main").unwrap_or_default();
        let live = me.live.lock().expect("live lock");
        let st = self.store.lock().expect("store lock");
        let mut v: Vec<(Ms, ComputerHealth)> = known
            .into_iter()
            .map(|(id, c)| {
                let l = live.get(&id);
                let own = id == me.key.id;
                let online = own || l.is_some_and(|l| l.heard.elapsed() < me.times.dead);
                let h = ComputerHealth {
                    main: id == main,
                    in_charge: if own { self.in_charge() } else { online && l.is_some_and(|l| l.beat.charge) },
                    online,
                    seen: if own { now_ms() } else { l.map_or(0, |l| l.heard_ms) },
                    behind: if own { 0 } else { st.computer_lacks(&id).unwrap_or(0) },
                    disk: if own { floor::disk(&st, &self.home_id) } else { l.map_or_else(Disk::default, |l| l.beat.disk.clone()) },
                    urls: if own { self.lan_urls() } else { l.map_or_default(|l| l.beat.urls.clone()) },
                    name: c.name,
                    id,
                    ..ComputerHealth::default()
                };
                (c.joined, h)
            })
            .collect();
        drop((st, live));
        v.sort_by_key(|(joined, c)| (!c.main, *joined, c.id.clone()));
        let mut v: Vec<ComputerHealth> = v.into_iter().map(|x| x.1).collect();
        let asks = me.pending.lock().expect("pending lock");
        v.extend(asks.iter().map(|(id, p)| ComputerHealth { id: id.clone(), name: p.name.clone(), online: true, code: Some(p.code.clone()), seen: now_ms(), ..Default::default() }));
        // one that let its last other go is the only one again
        if v.len() < 2 && !v.iter().any(|c| c.code.is_some()) {
            vec![]
        } else {
            v
        }
    }

    /// The owner lets one in, takes one out, or makes one the main.
    pub(super) fn act_on_computer(&self, id: &str, what: ComputerAct) -> Result<(), String> {
        let me = &self.computers;
        match what {
            ComputerAct::Approve => {
                let asks = me.pending.lock().expect("pending lock");
                asks.get(id).ok_or("it isn't asking any more: look at its screen")?.yes.send_replace(Some(true));
            }
            ComputerAct::Remove => {
                if let Some(p) = me.pending.lock().expect("pending lock").get(id) {
                    p.yes.send_replace(Some(false));
                    return Ok(());
                }
                if self.get("main").as_deref() == Some(id) {
                    return Err("it is the home's main computer: make another one the main first".into());
                }
                if id == me.key.id {
                    return Err("it is in charge now: wait until the main one is back".into());
                }
                {
                    let mut st = self.store.lock().expect("store lock");
                    st.delete_key(&format!("{RECORD}{id}")).and_then(|()| st.remove_computer(id)).map_err(|e| e.to_string())?;
                }
                let gone = me.live.lock().expect("live lock").remove(id);
                if let Some(say) = gone.and_then(|l| l.say) {
                    let _ = say.send(connection::Out::Text(ComputerMsg::Refused { why: REMOVED.into() }.to_json()));
                }
            }
            ComputerAct::Main => {
                if !records(self).contains_key(id) {
                    return Err("no such computer in this home".into());
                }
                self.store.lock().expect("store lock").set("main", id).map_err(|e| e.to_string())?;
            }
        }
        self.health_changed.notify_one();
        Ok(())
    }

    /// The server has these: the others needn't send them again when they take over.
    pub(super) fn tell_sent(&self, hashes: &[String]) {
        let live = self.computers.live.lock().expect("live lock");
        for say in live.values().filter_map(|l| l.say.as_ref()) {
            let _ = say.send(connection::Out::Text(ComputerMsg::Sent { hashes: hashes.to_vec() }.to_json()));
        }
    }

    /// Another computer (which signed for `key`) is in the home from now on.
    fn let_in(&self, id: &str, key: &str, name: &str, at: SocketAddr) -> Result<(), Error> {
        let me = &self.computers;
        let mut st = self.store.lock().expect("store lock");
        st.track()?;
        if st.get(&format!("{RECORD}{}", me.key.id))?.is_none() {
            let own = Computer { key: me.key.public.clone(), name: me.name.clone(), joined: self.started, at: self.answers_at().ok_or("no HTTPS page")?, certificate: me.certificate.clone() };
            st.set(&format!("{RECORD}{}", me.key.id), &serde_json::to_string(&own)?)?;
        }
        if st.get("main")?.is_none() {
            st.set("main", &me.key.id)?;
        }
        let c = Computer { key: key.into(), name: name.into(), joined: now_ms(), at: at.to_string(), certificate: String::new() };
        st.set(&format!("{RECORD}{id}"), &serde_json::to_string(&c)?)?;
        st.add_computer(id)?;
        drop(st);
        eprintln!("homecamd: {name} ({id}) is one of this home's computers now");
        self.health_changed.notify_one();
        Ok(())
    }

    /// The store keeps what each of the other computers in the records lacks, and nobody else.
    fn follow_records(&self) {
        let known = records(self);
        if known.is_empty() {
            return;
        }
        let mut st = self.store.lock().expect("store lock");
        let r = st.track().and_then(|()| {
            for id in known.keys().filter(|id| **id != self.computers.key.id) {
                st.add_computer(id)?;
            }
            for id in st.computers()? {
                if !known.contains_key(&id) {
                    st.remove_computer(&id)?;
                }
            }
            Ok(())
        });
        if let Err(e) = r {
            eprintln!("homecamd: the other computers' lists: {e}");
        }
    }

    /// The owner took this computer out: it keeps its videos, and nothing that opens the home.
    fn thrown_out(&self) {
        eprintln!("homecamd: the owner took this computer out of the home. It keeps its copy of the videos and does nothing more; to join again: ./install.sh --join");
        {
            let mut st = self.store.lock().expect("store lock");
            let _ = st.set("out", "1");
            let _ = st.start_over();
        }
        for f in FILES.iter().chain(&[SERVER_FILE]) {
            let _ = std::fs::remove_file(self.computers.dir.join(f));
        }
        *self.computers.joining.lock().expect("joining lock") = Err(REMOVED.into());
    }

    fn secrets(&self) -> Secrets {
        let read = |f: &str| std::fs::read_to_string(self.computers.dir.join(f)).ok().map(|t| (f.to_string(), t));
        Secrets { cloud: self.cloud.lock().expect("cloud lock").clone(), files: FILES.iter().filter_map(|f| read(f)).collect() }
    }

    fn keep_secrets(&self, s: &Secrets) -> std::io::Result<()> {
        let dir = &self.computers.dir;
        let write = |f: &str, text: &str| {
            let path = dir.join(f);
            if std::fs::read_to_string(&path).is_ok_and(|t| t == text) {
                return Ok(());
            }
            std::fs::create_dir_all(path.parent().expect("under the store"))?;
            platform::write_private(&path, text.as_bytes())
        };
        for (f, text) in s.files.iter().filter(|(f, _)| FILES.contains(&f.as_str())) {
            write(f, text)?;
        }
        if self.computers.own_link {
            return Ok(());
        }
        match &s.cloud {
            Some(link) => write(SERVER_FILE, &serde_json::to_string(link).expect("strings serialize"))?,
            None => {
                let _ = std::fs::remove_file(dir.join(SERVER_FILE));
            }
        }
        self.cloud.lock().expect("cloud lock").clone_from(&s.cloud);
        Ok(())
    }
}

const REMOVED: &str = "the owner took this computer out of the home";

// ----- who is in charge

/// Decide every second who is in charge, and look for the others. Runs forever.
pub(super) async fn run(computer: Arc<ThisComputer>) {
    let me = &computer.computers;
    computer.follow_records();
    let mut mdns = None;
    let mut told = computer.certificates();
    let mut tick = tokio::time::interval(Duration::from_secs(1).min(me.times.beat));
    loop {
        tick.tick().await;
        // a home's only computer has nobody to look for
        if mdns.is_none() && (me.join != Join::Own || !records(&computer).is_empty()) {
            mdns = super::mdns::Computers::start(&computer.home_id, &me.key.id, computer.lan_ip(), computer.serves.1);
        }
        if let Some(m) = &mdns {
            m.heard(|id, at| {
                me.seen.lock().expect("seen lock").insert(id, at);
            });
        }
        decide(&computer);
        computer.tell_cameras(&mut told);
        dial(&computer, mdns.as_ref());
    }
}

fn decide(computer: &ThisComputer) {
    let me = &computer.computers;
    let known = records(computer);
    let out = computer.get("out").is_some();
    // the others find it where it is now, and the cameras know it when it takes over
    if let (Some(own), Some(at)) = (known.get(&me.key.id), computer.answers_at()) {
        if own.at != at || own.certificate != me.certificate {
            let own = Computer { at, certificate: me.certificate.clone(), ..own.clone() };
            let _ = computer.store.lock().expect("store lock").set(&format!("{RECORD}{}", me.key.id), &serde_json::to_string(&own).expect("a record serializes"));
        }
    }
    let lead = match known.get(&me.key.id) {
        _ if out => false,
        None => me.join == Join::Own,
        Some(own) => {
            let main = computer.get("main").unwrap_or_default();
            let rank = |id: &str, joined: Ms| (id != main, joined, id.to_string());
            let live = me.live.lock().expect("live lock");
            let alive: Vec<(&String, &Live)> = live.iter().filter(|(id, l)| known.contains_key(*id) && l.heard.elapsed() < me.times.dead).collect();
            let now = computer.in_charge();
            // it has what it needs: nobody to get it from, or got it
            let ready = now || if alive.is_empty() { me.started.elapsed() >= me.times.patience } else { alive.iter().all(|(_, l)| l.synced && (!l.beat.charge || l.beat.behind <= CAUGHT_UP)) };
            me.ready.store(ready, Ordering::Relaxed);
            let others: Vec<Standing> = alive.iter().map(|(id, l)| Standing { rank: rank(id, known[*id].joined), ready: l.beat.ready, charge: l.beat.charge }).collect();
            drop(live);
            let vacant = {
                let mut v = me.vacant.lock().expect("vacant lock");
                if now || others.iter().any(|o| o.charge) {
                    *v = None;
                } else if v.is_none() {
                    *v = Some(Instant::now());
                }
                v.map_or(Duration::ZERO, |t| t.elapsed())
            };
            leads(&Standing { rank: rank(&me.key.id, own.joined), ready, charge: now }, &others, vacant, me.times.patience)
        }
    };
    let changed = me.charge.send_if_modified(|c| std::mem::replace(c, lead) != lead);
    // for the recaps, their own program: the one in charge makes them
    let said = if lead { "1" } else { "0" };
    if (known.len() > 1 || !lead) && computer.get("in_charge").as_deref() != Some(said) {
        let _ = computer.store.lock().expect("store lock").set("in_charge", said);
    }
    if changed {
        eprintln!("homecamd: {}", if lead { "this computer is in charge of the home now" } else { "another computer is in charge of the home; this one keeps a copy" });
        computer.health_changed.notify_one();
    }
}

/// Connect to the computers that joined before this one, and to a home to join.
fn dial(computer: &Arc<ThisComputer>, mdns: Option<&super::mdns::Computers>) {
    let me = &computer.computers;
    if me.port.is_none() || computer.get("out").is_some() {
        return;
    }
    let known = records(computer);
    let mut to: Vec<(String, Option<String>, Vec<SocketAddr>)> = vec![];
    if let Some(own) = known.get(&me.key.id) {
        let live = me.live.lock().expect("live lock");
        let seen = me.seen.lock().expect("seen lock");
        for (id, c) in known.iter().filter(|(id, c)| (c.joined, id.as_str()) < (own.joined, me.key.id.as_str())) {
            if live.get(id).is_none_or(|l| l.say.is_none()) {
                to.push((id.clone(), Some(c.key.clone()), seen.get(id).copied().into_iter().chain(c.at.parse().ok()).collect()));
            }
        }
    } else if me.join != Join::Own {
        let typed = if let Join::At(a) = me.join { Some(a) } else { None };
        let at: Vec<SocketAddr> = typed.into_iter().chain(mdns.and_then(super::mdns::Computers::home)).collect();
        if at.is_empty() {
            *me.joining.lock().expect("joining lock") = Err("can't find the home on this network yet: is its computer on?".into());
        } else {
            to.push((String::new(), None, at));
        }
    }
    for (id, key, mut at) in to {
        if !me.dialing.lock().expect("dialing lock").insert(id.clone()) {
            continue;
        }
        at.dedup();
        let computer = computer.clone();
        tokio::spawn(async move {
            for a in at {
                match connect(&computer, a, key.as_deref()).await {
                    Ok(()) => break,
                    Err(e) => {
                        if key.is_none() {
                            *computer.computers.joining.lock().expect("joining lock") = Err(e.to_string());
                        }
                        // once a try is noise while the other is off
                        if computer.computers.live.lock().expect("live lock").get(&id).is_none_or(|l| l.heard.elapsed() < Duration::from_secs(60)) {
                            eprintln!("homecamd: the home's computer at {a}: {e}");
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_secs(3).min(computer.computers.times.beat)).await;
            computer.computers.dialing.lock().expect("dialing lock").remove(&id);
        });
    }
}

// ----- one connection

/// The two sides of a connection, whichever library it came from. `say` goes before `send`: what
/// is said never waits for pieces, so two computers sending each other a lot can't lock up.
struct Wire {
    hear: mpsc::Receiver<connection::In>,
    say: mpsc::UnboundedSender<connection::Out>,
    send: mpsc::Sender<connection::Out>,
}

impl Wire {
    fn say(&self, m: &ComputerMsg) {
        let _ = self.say.send(connection::Out::Text(m.to_json()));
    }

    /// The next message, within `t`.
    async fn next(&mut self, t: Duration) -> Result<ComputerMsg, Error> {
        match tokio::time::timeout(t, self.hear.recv()).await {
            Ok(Some(connection::In::Text(t))) => Ok(serde_json::from_str(&t)?),
            Ok(Some(_)) => Err("it said something else than expected".into()),
            Ok(None) => Err("it hung up".into()),
            Err(_) => Err("it doesn't answer".into()),
        }
    }
}

/// The wire of a socket: `out` and `inn` turn its messages into ours.
fn wire<S, M, E>(sock: S, out: fn(connection::Out) -> M, bye: M, inn: fn(M) -> Option<connection::In>) -> Wire
where
    S: futures_util::Stream<Item = Result<M, E>> + futures_util::Sink<M> + Send + Unpin + 'static,
    M: Send + 'static,
    E: Send,
{
    let (mut sink, mut stream) = sock.split();
    let (say, mut said) = mpsc::unbounded_channel::<connection::Out>();
    let (send, mut sent) = mpsc::channel::<connection::Out>(16);
    let (heard, hear) = mpsc::channel(256);
    tokio::spawn(async move {
        loop {
            let m = tokio::select! {
                biased;
                m = said.recv() => m,
                Some(m) = sent.recv() => Some(m),
            };
            let Some(m) = m else { break };
            if sink.send(out(m)).await.is_err() {
                return;
            }
        }
        let _ = sink.send(bye).await;
        let _ = sink.close().await;
    });
    tokio::spawn(async move {
        while let Some(Ok(m)) = stream.next().await {
            let Some(m) = inn(m) else { continue };
            if heard.send(m).await.is_err() {
                break;
            }
        }
    });
    Wire { hear, say, send }
}

const HELLO: Duration = Duration::from_secs(10);

/// `/ws/computer`: another computer of this home, or one that asks to join.
pub(super) async fn answer(State(computer): State<Arc<ThisComputer>>, ConnectInfo(caller): ConnectInfo<SocketAddr>, ws: WebSocketUpgrade) -> Response {
    if computer.computers.port.is_none() || !(caller.ip().is_loopback() || connection::same_network(computer.lan_ip(), caller.ip())) {
        return (StatusCode::FORBIDDEN, "the home's computers are on its network").into_response();
    }
    ws.on_upgrade(move |sock: WebSocket| async move {
        let w = wire(
            sock,
            |m| match m {
                connection::Out::Text(t) => WsMsg::Text(t.into()),
                connection::Out::Binary(b) => WsMsg::Binary(b),
            },
            WsMsg::Close(None),
            |m| match m {
                WsMsg::Text(t) => Some(connection::In::Text(t.to_string())),
                WsMsg::Binary(b) => Some(connection::In::Binary(b)),
                _ => None,
            },
        );
        if let Err(e) = answered(&computer, w, caller.ip()).await {
            eprintln!("homecamd: another computer at {}: {e}", caller.ip());
        }
    })
}

async fn answered(computer: &Arc<ThisComputer>, mut w: Wire, ip: IpAddr) -> Result<(), Error> {
    let me = &computer.computers;
    let ComputerMsg::Hello { version, home_id, key, name, commit, port } = w.next(HELLO).await? else { return Err("no hello".into()) };
    let refuse = |w: &Wire, why: &str| {
        w.say(&ComputerMsg::Refused { why: why.into() });
        Err(why.to_string().into())
    };
    if version != VERSION {
        return refuse(&w, "the two computers have different versions of homecam: update both");
    }
    if home_id != computer.home_id {
        return refuse(&w, "that is another home");
    }
    let nonce = auth::token();
    w.say(&ComputerMsg::Challenge { key: me.key.public.clone(), name: me.name.clone(), sig: me.key.sign(&signed("other", &commit, &nonce, &me.certificate))?, nonce: nonce.clone() });
    let ComputerMsg::Proof { nonce: theirs, sig } = w.next(HELLO).await? else { return Err("no proof".into()) };
    if domain::hash(theirs.as_bytes()) != commit || !auth::camera_proof_ok(&key, &signed("dialer", &commit, &nonce, &me.certificate), &sig) {
        return refuse(&w, "its key did not check out");
    }
    let id = auth::camera_id(&key);
    if !records(computer).contains_key(&id) {
        if !computer.in_charge() {
            return refuse(&w, "this isn't the computer in charge: ask that one");
        }
        let name: String = if name.trim().is_empty() { "Computer".into() } else { name.trim().chars().take(60).collect() };
        w.say(&ComputerMsg::Waiting);
        let (yes, mut answer) = watch::channel(None);
        eprintln!("homecamd: {name} at {ip} asks to join this home as a computer: the owner decides");
        me.pending.lock().expect("pending lock").insert(id.clone(), Pending { name: name.clone(), code: code(&key, &me.key.public, &theirs, &nonce), yes });
        computer.health_changed.notify_one();
        let mut still = tokio::time::interval(HELLO / 3);
        let said = loop {
            tokio::select! {
                r = answer.wait_for(Option::is_some) => break r.ok().and_then(|v| *v),
                // it hung up
                _ = w.hear.recv() => break None,
                _ = still.tick() => w.say(&ComputerMsg::Waiting),
            }
        };
        me.pending.lock().expect("pending lock").remove(&id);
        computer.health_changed.notify_one();
        match said {
            Some(true) => computer.let_in(&id, &key, &name, SocketAddr::new(ip, port))?,
            Some(false) => return refuse(&w, "the owner didn't let it in"),
            None => return Ok(()),
        }
    }
    w.say(&ComputerMsg::In);
    talk(computer, &id, w).await;
    Ok(())
}

/// Connect to a computer of this home at `at`: the one with `key`, or (joining) whoever is there.
async fn connect(computer: &Arc<ThisComputer>, at: SocketAddr, key: Option<&str>) -> Result<(), Error> {
    let me = &computer.computers;
    // any certificate: the key's signature over it is what counts, below
    let home = recorder::Pinned::new(vec![]);
    let connector = tokio_tungstenite::Connector::Rustls(home.config());
    let ask = tokio_tungstenite::connect_async_tls_with_config(format!("wss://{at}/ws/computer"), None, false, Some(connector));
    let (ws, _) = tokio::time::timeout(HELLO, ask).await.map_err(|_| "it doesn't answer")?.map_err(|e| match e {
        tokio_tungstenite::tungstenite::Error::Http(r) if r.status() == 404 => Error::from("its homecam is older than this one: update that computer first (./install.sh there)"),
        e => e.into(),
    })?;
    let certificate = home.seen.lock().expect("seen lock").clone();
    let mut w = wire(
        ws,
        |m| match m {
            connection::Out::Text(t) => TMsg::Text(t.into()),
            connection::Out::Binary(b) => TMsg::Binary(b),
        },
        TMsg::Close(None),
        |m| match m {
            TMsg::Text(t) => Some(connection::In::Text(t.to_string())),
            TMsg::Binary(b) => Some(connection::In::Binary(b)),
            _ => None,
        },
    );
    let mine = auth::token();
    let commit = domain::hash(mine.as_bytes());
    w.say(&ComputerMsg::Hello {
        version: VERSION,
        home_id: computer.home_id.clone(),
        key: me.key.public.clone(),
        name: me.name.clone(),
        commit: commit.clone(),
        port: me.port.ok_or("no HTTPS page")?,
    });
    let (theirs, nonce, sig) = match w.next(HELLO).await? {
        ComputerMsg::Challenge { key, nonce, sig, .. } => (key, nonce, sig),
        ComputerMsg::Refused { why } => return Err(why.into()),
        _ => return Err("no challenge".into()),
    };
    if key.is_some_and(|k| k != theirs) {
        return Err("another computer answers there".into());
    }
    if !auth::camera_proof_ok(&theirs, &signed("other", &commit, &nonce, &certificate), &sig) {
        return Err("its key did not check out: something sits between the two computers".into());
    }
    w.say(&ComputerMsg::Proof { sig: me.key.sign(&signed("dialer", &commit, &nonce, &certificate))?, nonce: mine.clone() });
    let member = key.is_some();
    match w.next(HELLO).await? {
        ComputerMsg::In => {}
        // it doesn't know this one any more
        ComputerMsg::Waiting if member => {
            computer.thrown_out();
            return Ok(());
        }
        ComputerMsg::Waiting => {
            let digits = code(&me.key.public, &theirs, &mine, &nonce);
            eprintln!("homecamd: asked to join the home. On its page, the owner lets this computer in if it shows the code {digits}");
            *me.joining.lock().expect("joining lock") = Ok(digits);
            loop {
                match w.next(HELLO).await? {
                    ComputerMsg::Waiting => {}
                    ComputerMsg::In => break,
                    ComputerMsg::Refused { why } => {
                        let _ = computer.store.lock().expect("store lock").set("out", "1");
                        return Err(why.into());
                    }
                    _ => return Err("no answer".into()),
                }
            }
        }
        ComputerMsg::Refused { why } => return Err(why.into()),
        _ => return Err("no answer".into()),
    }
    if !member {
        computer.store.lock().expect("store lock").start_over()?;
    }
    talk(computer, &auth::camera_id(&theirs), w).await;
    Ok(())
}

/// Two computers of the home, connected: until one hangs up or goes quiet.
struct Talk<'a> {
    computer: &'a Arc<ThisComputer>,
    id: &'a str,
    connection: u64,
    w: Wire,
    /// pieces to send as asked, by their own task
    fetch: mpsc::UnboundedSender<Vec<String>>,
    inbox: Inbox,
    /// of the pieces on their way here: the server has them
    sent: HashSet<String>,
    /// offered, and not acknowledged yet
    inflight: HashSet<String>,
    /// asked for, and not here any more
    gone: mpsc::UnboundedReceiver<String>,
    progress: Instant,
    /// the last change of settings told
    told: i64,
    beat_at: Instant,
    secrets_at: Option<Instant>,
}

async fn talk(computer: &Arc<ThisComputer>, id: &str, w: Wire) {
    let me = &computer.computers;
    let name = records(computer).get(id).map_or_else(|| id.to_string(), |c| c.name.clone());
    eprintln!("homecamd: connected with {name}, another computer of this home");
    let connection = me.connections.fetch_add(1, Ordering::Relaxed);
    {
        let mut live = me.live.lock().expect("live lock");
        let l = live.entry(id.to_string()).or_insert_with(|| Live { say: None, connection, heard: Instant::now(), heard_ms: now_ms(), synced: false, beat: Beat::default() });
        (l.say, l.connection, l.heard, l.synced) = (Some(w.say.clone()), connection, Instant::now(), false);
    }
    let (fetch, mut wanted) = mpsc::unbounded_channel::<Vec<String>>();
    let (lost, gone) = mpsc::unbounded_channel::<String>();
    let (a, send) = (computer.clone(), w.send.clone());
    let fetcher = tokio::spawn(async move {
        while let Some(hashes) = wanted.recv().await {
            for h in hashes {
                match sync::stream_piece(&a.store, &h, send.clone(), connection::Out::Binary).await {
                    Ok(true) => {}
                    // listed, but its file is gone: nothing to send, now or later
                    _ => {
                        let _ = lost.send(h);
                    }
                }
            }
        }
    });
    let mut t = Talk {
        computer,
        id,
        connection,
        w,
        fetch,
        inbox: Inbox::default(),
        sent: HashSet::new(),
        inflight: HashSet::new(),
        gone,
        progress: Instant::now(),
        told: 0,
        beat_at: Instant::now(),
        secrets_at: None,
    };
    t.run().await;
    fetcher.abort();
    if let Some(l) = me.live.lock().expect("live lock").get_mut(id).filter(|l| l.connection == connection) {
        l.say = None;
    }
    computer.health_changed.notify_one();
    eprintln!("homecamd: {name} hung up");
}

impl Talk<'_> {
    async fn run(&mut self) {
        let me = &self.computer.computers;
        // all settings first, then the beat that says so
        self.tell_changes();
        self.beat();
        let mut charge = me.charge.subscribe();
        let mut tick = tokio::time::interval(Duration::from_millis(500).min(me.times.beat));
        let mut heard = Instant::now();
        loop {
            tokio::select! {
                m = self.w.hear.recv() => {
                    let Some(m) = m else { return };
                    heard = Instant::now();
                    if !self.on(m).await {
                        return;
                    }
                }
                _ = tick.tick() => {
                    self.tell_changes();
                    self.offer();
                    if self.beat_at.elapsed() >= me.times.beat {
                        self.beat();
                    }
                    let current = me.live.lock().expect("live lock").get(self.id).is_some_and(|l| l.connection == self.connection);
                    // quiet for too long, taken out by the owner, or it connected again
                    if heard.elapsed() > me.times.dead || !current {
                        return;
                    }
                }
                Some(h) = self.gone.recv() => {
                    self.inflight.remove(&h);
                    let _ = self.computer.store.lock().expect("store lock").computer_has(self.id, &[h]);
                    self.offer();
                }
                Ok(()) = charge.changed() => self.beat(),
            }
        }
    }

    fn beat(&mut self) {
        let computer = self.computer;
        self.beat_at = Instant::now();
        let charge = computer.in_charge();
        let online: Vec<String> = computer.cameras.lock().expect("cameras lock").keys().cloned().collect();
        let (behind, disk, cameras) = {
            let st = computer.store.lock().expect("store lock");
            let cameras = if charge { st.cameras(&computer.home_id).unwrap_or_default() } else { vec![] };
            let cameras = cameras.into_iter().map(|c| (c.seen.max(if online.contains(&c.id) { now_ms() } else { 0 }), c.id)).map(|(seen, id)| (id, seen)).collect();
            (st.computer_lacks(self.id).unwrap_or(0), floor::disk(&st, &computer.home_id), cameras)
        };
        self.w.say(&ComputerMsg::Beat { ready: computer.computers.ready.load(Ordering::Relaxed), charge, behind, disk, urls: computer.lan_urls(), cameras });
        if charge && self.secrets_at.is_none_or(|t| t.elapsed() > Duration::from_secs(3600)) {
            self.secrets_at = Some(Instant::now());
            self.w.say(&ComputerMsg::Secrets(computer.secrets()));
        }
    }

    fn tell_changes(&mut self) {
        let r = self.computer.store.lock().expect("store lock").changes(&self.computer.home_id, self.told);
        match r {
            Ok((changes, last)) => {
                self.told = last;
                for some in changes.chunks(200) {
                    self.w.say(&ComputerMsg::State { changes: some.to_vec() });
                }
            }
            Err(e) => eprintln!("homecamd: settings for another computer: {e}"),
        }
    }

    /// Offer the next pieces it lacks (at most 40 on their way).
    fn offer(&mut self) {
        let computer = self.computer;
        if !self.inflight.is_empty() && self.progress.elapsed() > Duration::from_secs(60) {
            self.inflight.clear(); // never answered: offer again
        }
        if self.inflight.len() >= 20 {
            return;
        }
        let retention = computer.retention();
        let (next, cameras) = {
            let st = computer.store.lock().expect("store lock");
            (st.for_computer(self.id, 80).unwrap_or_default(), st.cameras(&computer.home_id).unwrap_or_default())
        };
        // video the home doesn't keep is only listed there too
        let at_home = |p: &domain::Piece| !p.kind.is_video() || cameras.iter().find(|c| c.id == p.camera).is_none_or(|c| retention.places_for(&c.settings).home);
        let (mut pieces, mut sent) = (vec![], vec![]);
        for (p, in_cloud) in next.into_iter().filter(|(p, _)| !self.inflight.contains(&p.hash)).take(40) {
            if in_cloud {
                sent.push(p.hash.clone());
            }
            pieces.push(if at_home(&p) { p } else { domain::Piece { held: true, ..p } });
        }
        if pieces.is_empty() {
            return;
        }
        self.progress = Instant::now();
        self.inflight.extend(pieces.iter().map(|p| p.hash.clone()));
        self.w.say(&ComputerMsg::Have { pieces, sent });
    }

    /// A message from the other; false ends the connection.
    async fn on(&mut self, m: connection::In) -> bool {
        let computer = self.computer;
        {
            let mut live = computer.computers.live.lock().expect("live lock");
            let Some(l) = live.get_mut(self.id).filter(|l| l.connection == self.connection) else { return false };
            (l.heard, l.heard_ms) = (Instant::now(), now_ms());
        }
        let m = match m {
            connection::In::Open { .. } => return true,
            connection::In::Binary(b) => {
                self.piece(&b);
                return true;
            }
            connection::In::Text(t) => match serde_json::from_str::<ComputerMsg>(&t) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("homecamd: another computer said something odd: {e}");
                    return true;
                }
            },
        };
        match m {
            ComputerMsg::Beat { ready, charge, behind, disk, urls, cameras } => {
                self.last_seen(cameras);
                let changed = {
                    let mut live = computer.computers.live.lock().expect("live lock");
                    live.get_mut(self.id).is_some_and(|l| {
                        let changed = l.beat.charge != charge || !l.synced;
                        l.synced = true;
                        l.beat = Beat { ready, charge, behind, disk, urls };
                        changed
                    })
                };
                if changed {
                    computer.health_changed.notify_one();
                }
            }
            ComputerMsg::State { changes } => self.settings(changes).await,
            ComputerMsg::Secrets(s) => {
                if let Err(e) = computer.keep_secrets(&s) {
                    eprintln!("homecamd: the home's name and cloud link not kept: {e}");
                }
            }
            ComputerMsg::Have { pieces, sent } => self.have(pieces, &sent),
            ComputerMsg::Want { hashes } => {
                self.progress = Instant::now();
                let _ = self.fetch.send(hashes);
            }
            ComputerMsg::Ack { hashes } => {
                self.progress = Instant::now();
                for h in &hashes {
                    self.inflight.remove(h);
                }
                let _ = computer.store.lock().expect("store lock").computer_has(self.id, &hashes);
                self.offer();
            }
            ComputerMsg::Sent { hashes } => {
                let _ = computer.store.lock().expect("store lock").mark_forwarded(&hashes);
                // still on their way here, some
                self.sent.extend(hashes.into_iter().filter(|h| self.inbox.waits_for(h)));
            }
            ComputerMsg::Refused { .. } => {
                computer.thrown_out();
                return false;
            }
            ComputerMsg::Hello { .. } | ComputerMsg::Challenge { .. } | ComputerMsg::Proof { .. } | ComputerMsg::Waiting | ComputerMsg::In => {}
        }
        true
    }

    /// So that one that takes over can say when a camera was last there. To the minute is enough.
    fn last_seen(&self, cameras: Vec<(String, Ms)>) {
        let mut st = self.computer.store.lock().expect("store lock");
        for (id, seen) in cameras {
            if let Some(c) = st.camera(&self.computer.home_id, &id).ok().flatten().filter(|c| c.seen + 60_000 < seen) {
                let _ = st.upsert_camera(&self.computer.home_id, &id, &c.name, None, Some(seen));
            }
        }
    }

    async fn settings(&self, changes: Vec<protocol::computer::Change>) {
        let computer = self.computer;
        let (mut computers, mut cameras) = (false, false);
        for c in changes {
            // a video the owner deleted there goes here too, and from the server
            let deleted = c.key.strip_prefix(&format!("k:deleted:{}/", computer.home_id)).and_then(|r| r.split_once('/')).filter(|_| c.value.is_some());
            let r = if let Some((camera, recording)) = deleted {
                let new = computer.store.lock().expect("store lock").is_newer(&c).unwrap_or(false);
                if new {
                    if let Err(e) = computer.forget(camera, recording, true).await {
                        eprintln!("homecamd: deleting {camera}/{recording}: {e}");
                    }
                    computer.store.lock().expect("store lock").changed_at(&c)
                } else {
                    Ok(())
                }
            } else {
                computer.store.lock().expect("store lock").apply(&computer.home_id, &c).map(|new| {
                    computers |= new && c.key.starts_with("k:computer:");
                    cameras |= new && c.key.starts_with("c:");
                })
            };
            if let Err(e) = r {
                eprintln!("homecamd: a setting from another computer ({}): {e}", c.key);
            }
        }
        if computers {
            computer.follow_records();
            computer.health_changed.notify_one();
        }
        if cameras {
            computer.sight_changed.notify_one();
        }
    }

    fn have(&mut self, pieces: Vec<domain::Piece>, sent: &[String]) {
        let computer = self.computer;
        // it has them all: none to send back
        let offered: Vec<String> = pieces.iter().map(|p| p.hash.clone()).collect();
        // on a full disk, old video would only push out newer
        let since = {
            let mut st = computer.store.lock().expect("store lock");
            let _ = st.computer_has(self.id, &offered);
            let full = || storage::db::disk_space(st.root()).is_ok_and(|(free, total)| free < storage::db::default_floor(total));
            if full() {
                floor::enforce_floor(&mut st);
                st.oldest_stored_video(&computer.home_id).ok().flatten()
            } else {
                None
            }
        };
        let (late, pieces): (Vec<_>, Vec<_>) = pieces.into_iter().partition(|p| p.kind.is_video() && !p.held && since.is_some_and(|t| p.t0 < t));
        let (want, mut ack) = self.inbox.have(&computer.store, pieces, |p| p.home_id == computer.home_id, |p| p.held);
        ack.extend(late.into_iter().map(|p| p.hash));
        let _ = computer.store.lock().expect("store lock").mark_forwarded(sent);
        self.sent.extend(sent.iter().filter(|h| want.contains(h)).cloned());
        if !want.is_empty() {
            self.w.say(&ComputerMsg::Want { hashes: want });
        }
        if !ack.is_empty() {
            self.w.say(&ComputerMsg::Ack { hashes: ack });
        }
    }

    fn piece(&mut self, b: &Bytes) {
        let computer = self.computer;
        let Some((h, payload)) = protocol::decode_bin(b) else { return };
        match self.inbox.frame(&computer.store, &h, payload) {
            Ok(Some(hash)) => {
                let one = [hash];
                {
                    let mut st = computer.store.lock().expect("store lock");
                    let _ = st.computer_has(self.id, &one);
                    if self.sent.remove(&one[0]) {
                        let _ = st.mark_forwarded(&one);
                    }
                }
                self.w.say(&ComputerMsg::Ack { hashes: one.into() });
                computer.forward.notify_one();
            }
            Ok(None) => {}
            Err(e) => eprintln!("homecamd: from another computer: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_one_that_is_ready_is_in_charge() {
        let one = |main: bool, joined, ready, charge| Standing { rank: (!main, joined, format!("k-{joined}")), ready, charge };
        let (now, later, patience) = (Duration::ZERO, Duration::from_secs(10), Duration::from_secs(10));
        let (main, spare) = (one(true, 1, true, true), one(false, 2, true, false));
        assert!(leads(&main, std::slice::from_ref(&spare), now, patience));
        assert!(!leads(&spare, std::slice::from_ref(&main), later, patience));
        // the main one is gone
        assert!(leads(&spare, &[], now, patience));
        assert!(!leads(&one(false, 2, false, false), &[], later, patience), "not before it is ready itself");
        // and the next in line takes over, not both
        let third = one(false, 3, true, false);
        assert!(!leads(&third, std::slice::from_ref(&spare), later, patience));
        // back, but behind: the spare goes on until it has caught up
        let (back, busy) = (one(true, 1, false, false), one(false, 2, true, true));
        assert!(leads(&busy, std::slice::from_ref(&back), later, patience));
        assert!(!leads(&back, std::slice::from_ref(&busy), later, patience));
        let caught_up = one(true, 1, true, false);
        assert!(leads(&caught_up, std::slice::from_ref(&busy), now, patience));
        assert!(!leads(&busy, std::slice::from_ref(&caught_up), now, patience));
        // both just started: the main one gets a moment, not forever
        assert!(!leads(&spare, std::slice::from_ref(&back), now, patience));
        assert!(leads(&spare, std::slice::from_ref(&back), later, patience));
    }
}
