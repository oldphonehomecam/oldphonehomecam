//! The native camera's link to the home computer: a WebSocket to the home computer's `/ws/view`, hello and
//! the key's proof, then the exchange every camera follows ([`crate::upload`]): offering what the
//! outbox holds, live video on request, settings from the owner. It reconnects until the camera
//! stops.

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::{Duration, Instant};

use domain::Piece;
use protocol::{Msg, Role};
use tungstenite::{Message, WebSocket};

use crate::native::LiveTx;
use crate::trust::{provider, Known, Pinned};
use crate::upload::{Step, Upload};
use crate::voice::Voice;
use crate::Shared;

/// An address of the home computer (`http://host:port` or `https://<name>:port`), or a direct
/// cloud server camera endpoint (`https://api.oldphonehomecam.com/ws/camera?home_id=<id>`).
struct Endpoint {
    /// host:port to connect to
    hp: String,
    /// authority for the WebSocket URL / HTTP `Host` header (omits default `:443` / `:80`)
    authority: String,
    /// the name the certificate must carry, for `https` / `wss`
    tls: Option<String>,
    /// WebSocket path (defaults to `/ws/view` for LAN home computers, or `/ws/camera?home_id=...` for cloud)
    path: String,
}

impl Endpoint {
    fn host(&self) -> &str {
        self.hp.rsplit_once(':').map_or(&self.hp, |(h, _)| h)
    }

    fn url(&self, path: &str) -> String {
        format!("{}://{}{path}", if self.tls.is_some() { "wss" } else { "ws" }, self.authority)
    }
}

fn endpoint(computer: &str) -> Result<Endpoint, String> {
    let a = computer.trim();
    let (secure, rest) = if let Some(r) = a.strip_prefix("https://").or_else(|| a.strip_prefix("wss://")) {
        (true, r)
    } else if let Some(r) = a.strip_prefix("http://").or_else(|| a.strip_prefix("ws://")) {
        (false, r)
    } else {
        (false, a)
    };
    let (host_port, raw_path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let path = match raw_path.trim_end_matches('/') {
        "" => "/ws/view".to_string(),
        p if p.starts_with("/ws/") => p.to_string(),
        _ => return Err("the home's address looks like http://192.168.1.10:8766".into()),
    };
    if host_port.is_empty() || host_port.contains("://") {
        return Err("the home's address looks like http://192.168.1.10:8766".into());
    }
    let hp = if host_port.contains(':') { host_port.to_string() } else { format!("{host_port}:{}", if secure { 443 } else { 80 }) };
    let authority = host_port.to_string();
    let tls = secure.then(|| hp.rsplit_once(':').map_or(hp.as_str(), |(h, _)| h).to_string());
    Ok(Endpoint { hp, authority, tls, path })
}

/// A connection to the home computer: plain on the home's network, or TLS to its secure name.
pub(crate) enum Stream {
    Plain(TcpStream),
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Stream {
    fn tcp(&self) -> &TcpStream {
        match self {
            Self::Plain(s) => s,
            Self::Tls(s) => &s.sock,
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.read(buf),
            Self::Tls(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.write(buf),
            Self::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Plain(s) => s.flush(),
            Self::Tls(s) => s.flush(),
        }
    }
}

/// The TLS settings, made once: the public roots (Let's Encrypt signs the homes' names).
fn tls_config() -> Arc<rustls::ClientConfig> {
    static CONFIG: std::sync::OnceLock<Arc<rustls::ClientConfig>> = std::sync::OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
            let config = rustls::ClientConfig::builder_with_provider(provider())
                .with_safe_default_protocol_versions()
                .expect("ring supports the default TLS versions")
                .with_root_certificates(roots)
                .with_no_client_auth();
            Arc::new(config)
        })
        .clone()
}

/// `home`: it must be one of these computers; else its certificate must carry its name.
fn connect(e: &Endpoint, home: Option<&Arc<Pinned>>) -> Result<Stream, String> {
    let hp = &e.hp;
    let addr = hp.to_socket_addrs().map_err(|err| format!("{hp}: {err}"))?.next().ok_or_else(|| format!("{hp}: no address"))?;
    let s = TcpStream::connect_timeout(&addr, Duration::from_secs(5)).map_err(|err| format!("{hp}: {err}"))?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok();
    s.set_write_timeout(Some(Duration::from_secs(20))).ok();
    let Some(name) = &e.tls else { return Ok(Stream::Plain(s)) };
    let server = rustls::pki_types::ServerName::try_from(name.clone()).map_err(|err| format!("{name}: {err}"))?;
    let conn = rustls::ClientConnection::new(home.map_or_else(tls_config, Pinned::config), server).map_err(|err| format!("{name}: {err}"))?;
    let mut tls = rustls::StreamOwned::new(conn, s);
    // the handshake now, so a wrong certificate fails here, clearly
    while tls.conn.is_handshaking() {
        tls.conn.complete_io(&mut tls.sock).map_err(|err| format!("{name}: {err}"))?;
    }
    Ok(Stream::Tls(Box::new(tls)))
}

/// The home a home computer serves.
pub struct Found {
    pub home_id: String,
    pub name: String,
    /// its secure address by name (`https://<name>:port`, a real certificate), when it has one
    pub secure: Option<String>,
}

/// Is it plain HTTP over a network? (To this same machine there is nothing to listen in on.)
fn in_the_open(e: &Endpoint) -> bool {
    let host = e.host();
    let here = host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
    e.tls.is_none() && e.path == "/ws/view" && !here
}

/// The port of the secure page of the computer at `computer`, if it has one.
fn secure_port(computer: &str) -> Result<Option<u16>, String> {
    let list = ask(computer, "POST /api/discover", "{}")?;
    Ok(list[0]["secure_ip"].as_str().and_then(|u| u.rsplit_once(':')?.1.parse().ok()))
}

/// Connect to one of the home's addresses: with encryption wherever the home can. Also what this
/// camera remembers of the home once it's let in, when that's new.
fn reach(sh: &Shared, computer: &str, home_id: &str) -> Result<(Endpoint, Stream, Option<Known>), String> {
    let e = endpoint(computer)?;
    if !in_the_open(&e) {
        let s = connect(&e, None)?;
        return Ok((e, s, None));
    }
    let host = e.host().to_string();
    let to = |port: u16| Endpoint { hp: format!("{host}:{port}"), authority: format!("{host}:{port}"), tls: Some(host.clone()), path: e.path.clone() };
    if let Some(known) = Known::load(&sh.dir, home_id) {
        let home = Pinned::new(known.certificates.clone());
        let first = connect(&to(known.port), Some(&home));
        // it may serve it on another port now
        let moved = || secure_port(computer).ok().flatten().filter(|p| *p != known.port);
        let (port, stream) = match first {
            Ok(s) => (known.port, s),
            Err(why) => match moved() {
                Some(p) => (p, connect(&to(p), Some(&home))?),
                None => return Err(why),
            },
        };
        return Ok((to(port), stream, (port != known.port).then_some(Known { port, ..known })));
    }
    // not let in yet: the computer there may be too old to have a secure page
    let any = Pinned::new(vec![]);
    if let Some((port, s)) = secure_port(computer)?.and_then(|p| Some((p, connect(&to(p), Some(&any)).ok()?))) {
        let seen = any.seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        return Ok((to(port), s, Some(Known { certificates: vec![seen], port })));
    }
    let s = connect(&e, None)?;
    Ok((e, s, None))
}

/// The home a home computer serves.
pub fn discover(computer: &str) -> Result<Found, String> {
    let list = ask(computer, "POST /api/discover", "{}")?;
    let first = &list[0];
    // by name only: by address it is self-signed, which the camera refuses
    let secure = first["secure"].as_str().filter(|u| endpoint(u).is_ok_and(|e| e.tls.as_deref().is_some_and(|h| h.parse::<std::net::IpAddr>().is_err())));
    match (first["id"].as_str(), first["name"].as_str()) {
        (Some(id), Some(name)) => Ok(Found { home_id: id.into(), name: name.into(), secure: secure.map(Into::into) }),
        _ => Err("this address isn't a home computer's".into()),
    }
}

/// The plain pages of the home's computers that home computer knows of, the one in charge first; none
/// while the home has one computer.
pub fn computers(computer: &str) -> Result<Vec<String>, String> {
    let v = ask(computer, "GET /api/computers", "")?;
    Ok(v["urls"].as_array().map_or_default(|a| a.iter().filter_map(|u| u.as_str()).filter(|u| u.starts_with("http://")).map(String::from).collect()))
}

/// Ask a home computer (`what`: the method and path), and its JSON answer.
fn ask(computer: &str, what: &str, body: &str) -> Result<serde_json::Value, String> {
    let e = endpoint(computer)?;
    let mut s = connect(&e, None)?;
    let (hp, len) = (&e.hp, body.len());
    write!(s, "{what} HTTP/1.1\r\nHost: {hp}\r\nContent-Type: application/json\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}").map_err(|e| e.to_string())?;
    let mut resp = vec![];
    // a TLS server may close without close_notify; what was read is the answer
    if let Err(err) = s.read_to_end(&mut resp) {
        if resp.is_empty() || err.kind() != ErrorKind::UnexpectedEof {
            return Err(err.to_string());
        }
    }
    let resp = String::from_utf8_lossy(&resp);
    let (head, body) = resp.split_once("\r\n\r\n").ok_or("no answer from the home computer")?;
    if !head.starts_with("HTTP/1.1 200") {
        return Err(format!("the home computer answered {}", head.lines().next().unwrap_or("")));
    }
    serde_json::from_str(body.trim()).map_err(|_| "this address isn't a home computer's".to_string())
}

fn send(ws: &mut WebSocket<Stream>, m: &Msg) -> Result<(), String> {
    ws.send(Message::Text(m.to_json().into())).map_err(|e| e.to_string())
}

/// Runs until the camera stops.
/// `sh.computer` may hold several addresses (space-separated, e.g. the home computer's addresses the server
/// gave): each failed try moves to the next. The device may change them while it runs (the home
/// found at a new address).
pub fn run(sh: &Arc<Shared>) {
    let stopped = || sh.stop.load(Ordering::Relaxed);
    let mut i = 0;
    while !stopped() {
        let computer = sh.computer.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let addrs: Vec<&str> = computer.split_whitespace().filter(|a| endpoint(a).is_ok()).collect();
        let wait = match addrs.get(i % addrs.len().max(1)) {
            None => {
                sh.set_link("no address for the home computer");
                10
            }
            Some(addr) => match connection(sh, addr) {
                Ok(w) => w,
                Err(e) => {
                    i += 1;
                    sh.set_link(&format!("not connected ({e}); recording into this device, retrying"));
                    10
                }
            },
        };
        {
            let mut r = sh.rec();
            r.out.live = None;
            r.set_live(false);
        }
        for _ in 0..wait * 10 {
            if stopped() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    sh.set_link("");
}

/// One connection: Ok(seconds to wait before the next).
fn connection(sh: &Arc<Shared>, computer: &str) -> Result<u64, String> {
    let (camera, home_id) = {
        let r = sh.rec();
        (r.camera.clone(), r.home_id.clone())
    };
    let (e, stream, mut news) = reach(sh, computer, &home_id)?;
    let encrypted = e.tls.is_some();
    let (mut ws, _) = tungstenite::client(e.url(&e.path).as_str(), stream).map_err(|e| e.to_string())?;
    ws.get_ref().tcp().set_read_timeout(Some(Duration::from_millis(100))).ok();
    let fresh = sh.fresh.swap(false, Ordering::Relaxed);
    send(
        &mut ws,
        &Msg::Hello {
            role: Role::Camera,
            version: protocol::VERSION,
            home_id: home_id.clone(),
            camera: Some(camera),
            name: Some(sh.name.clone()),
            codecs: vec!["avc1".into()],
            key: Some(sh.key.public.clone()),
            fresh,
            talks: sh.voice.talks,
        },
    )?;
    let (live_tx, live_rx) = channel::<Vec<u8>>();
    let live = LiveTx { tx: live_tx, queued: Arc::default() };
    let t0 = Instant::now();
    let now = || t0.elapsed().as_secs_f64();
    let mut up = Upload::<Piece>::new(now());
    let mut sent_power = None;
    loop {
        if sh.stop.load(Ordering::Relaxed) {
            let _ = ws.close(None);
            return Ok(0);
        }
        // live frames first: someone is watching now
        while let Ok(f) = live_rx.try_recv() {
            live.queued.fetch_sub(f.len(), Ordering::Relaxed);
            ws.send(Message::Binary(f.into())).map_err(|e| e.to_string())?;
        }
        for said in sh.voice.answers() {
            send(&mut ws, &said)?;
        }
        if up.welcomed() {
            let p = sh.rec().power;
            if sent_power != Some(p) {
                send(&mut ws, &Msg::Power(p))?;
                sent_power = Some(p);
            }
        }
        if up.due(now()) {
            if let Some(have) = up.offer(sh.outbox_ready(), now()) {
                send(&mut ws, &have)?;
            }
        }
        let m = match ws.read() {
            Ok(Message::Text(t)) => match Msg::from_json(&t) {
                Ok(m) => m,
                Err(_) => continue,
            },
            Ok(Message::Close(_)) => return Ok(2),
            Ok(_) => continue,
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => continue,
            Err(e) => return Err(e.to_string()),
        };
        match up.on_message(m, now()) {
            Step::Prove(nonce) => send(&mut ws, &Msg::Proof { sig: sh.key.sign(&nonce)? })?,
            Step::Welcome { home_name, settings, .. } => {
                sh.set_link(&format!("connected to {home_name}"));
                sh.encrypted.store(encrypted, Ordering::Relaxed);
                // the owner let it in: this computer is its home
                if let Some(k) = news.take() {
                    k.save(&sh.dir, &home_id).map_err(|e| format!("can't remember the home: {e}"))?;
                }
                if let Some(s) = settings {
                    sh.rec().settings = s;
                    let _ = std::fs::write(sh.dir.join("settings.json"), serde_json::to_vec(&s).unwrap_or_default());
                }
            }
            // only the home itself says which its others are
            Step::Home(certificates) => Known::learn(&sh.dir, &home_id, certificates),
            Step::Send(wanted) => send_wanted(sh, &mut ws, &mut up, wanted)?,
            Step::Done { pieces, prune } => sent(sh, pieces, prune),
            Step::Live(on) => {
                let mut r = sh.rec();
                r.out.live = on.then(|| live.clone());
                r.set_live(on);
            }
            Step::Say { id, volume, pcm } => sh.voice.hear(id, Voice { volume, pcm }),
            Step::Forget(recording) => {
                sh.outbox.forget(&recording);
                sh.outbox_ready();
            }
            Step::Replaced => return Ok(end(sh, "stopped: this camera was started again somewhere else")),
            Step::Removed => return Ok(end(sh, "stopped: the owner removed this camera")),
            Step::Refused { status, wait_s, .. } => {
                sh.set_link(&status);
                return Ok(wait_s);
            }
            Step::Nothing => {}
        }
    }
}

/// The camera stops by itself: why, for its screen.
fn end(sh: &Shared, why: &str) -> u64 {
    sh.rec().out.failed = why.into();
    sh.stop.store(true, Ordering::Relaxed);
    0
}

/// Send what the home computer wants: offered now, or a kept video someone is watching.
fn send_wanted(sh: &Shared, ws: &mut WebSocket<Stream>, up: &mut Upload<Piece>, wanted: Vec<(String, Option<Piece>)>) -> Result<(), String> {
    for (h, offered) in wanted {
        let bytes = match offered {
            Some(p) => sh.outbox.read(&p).ok(),
            None => sh.outbox.kept(&h),
        };
        let Some(bytes) = bytes else {
            up.lost(&h);
            continue;
        };
        for f in protocol::piece_frames(&h, &bytes) {
            ws.send(Message::Binary(f.into())).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// The home computer has these: drop each, or keep its video on the camera, within the home's limits.
fn sent(sh: &Shared, pieces: Vec<(Piece, bool)>, prune: Option<domain::CameraRetention>) {
    for (p, keep) in pieces {
        if keep {
            sh.outbox.keep(&p);
        } else {
            sh.outbox.remove(&p);
        }
    }
    if let Some(h) = prune {
        sh.outbox.prune_kept(h.gb, h.days, crate::rec::Out::now_ms(&sh.rec().out));
    }
    sh.outbox_ready();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(endpoint("http://10.0.2.2:3095/").unwrap().url("/ws/view"), "ws://10.0.2.2:3095/ws/view");
        assert_eq!(endpoint("192.168.1.4").unwrap().hp, "192.168.1.4:80");
        let named = endpoint("https://192-168-1-4.k7f3ab9q.home.example.com:8767").unwrap();
        assert_eq!(named.url("/ws/view"), "wss://192-168-1-4.k7f3ab9q.home.example.com:8767/ws/view");
        assert_eq!(named.tls.as_deref(), Some("192-168-1-4.k7f3ab9q.home.example.com"));
        assert_eq!(endpoint("https://x.example.com").unwrap().hp, "x.example.com:443");
        let cloud = endpoint("https://api.oldphonehomecam.com/ws/camera?home_id=home").unwrap();
        assert_eq!(cloud.hp, "api.oldphonehomecam.com:443");
        assert_eq!(cloud.url(&cloud.path), "wss://api.oldphonehomecam.com/ws/camera?home_id=home");
        assert_eq!(cloud.tls.as_deref(), Some("api.oldphonehomecam.com"));
        assert!(endpoint("https://x/y").is_err());
        assert!(endpoint("").is_err());
    }

    #[test]
    fn only_a_home_elsewhere_on_the_network_needs_encryption() {
        let open = |a: &str| in_the_open(&endpoint(a).unwrap());
        assert!(open("http://192.168.1.10:8766") && open("http://nas.local:8766"));
        assert!(!open("http://127.0.0.1:8766") && !open("http://localhost:8766") && !open("https://192-168-1-4.x.example.com:8767"));
        assert!(!open("https://api.oldphonehomecam.com/ws/camera?home_id=home"));
    }

    /// Against a real home's secure name: `HOME_SECURE=https://… cargo test -p recorder -- --ignored`
    #[test]
    #[ignore = "needs a home with a secure name"]
    fn discovers_over_tls() {
        let url = std::env::var("HOME_SECURE").expect("HOME_SECURE");
        let found = discover(&url).unwrap();
        assert!(!found.home_id.is_empty() && !found.name.is_empty());
        assert_eq!(found.secure.as_deref(), Some(url.as_str()));
    }
}
