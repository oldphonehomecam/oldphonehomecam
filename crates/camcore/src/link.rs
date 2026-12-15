//! The native camera's link to the home's agent: a WebSocket to the agent's `/ws/view`, hello and
//! the key's proof, then the exchange every camera follows ([`crate::uplink`]): offering what the
//! outbox holds, live video on request, settings from the owner. It reconnects until the camera
//! stops.

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::{Duration, Instant};

use proto::{Msg, Piece, Role};
use tungstenite::{Message, WebSocket};

use crate::native::LiveTx;
use crate::uplink::{Step, Uplink};
use crate::Shared;

/// `http://host:port` (or `host:port`) to (host:port, ws URL of `path`).
fn endpoint(agent: &str, path: &str) -> Result<(String, String), String> {
    let hp = agent.trim().trim_start_matches("http://").trim_start_matches("ws://").trim_end_matches('/');
    if hp.is_empty() || hp.contains('/') || agent.starts_with("https") {
        return Err("the home's address looks like http://192.168.1.10:8766".into());
    }
    let hp = if hp.contains(':') { hp.to_string() } else { format!("{hp}:80") };
    Ok((hp.clone(), format!("ws://{hp}{path}")))
}

fn tcp(hp: &str) -> Result<TcpStream, String> {
    let addr = hp.to_socket_addrs().map_err(|e| format!("{hp}: {e}"))?.next().ok_or_else(|| format!("{hp}: no address"))?;
    let s = TcpStream::connect_timeout(&addr, Duration::from_secs(5)).map_err(|e| format!("{hp}: {e}"))?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok();
    s.set_write_timeout(Some(Duration::from_secs(20))).ok();
    Ok(s)
}

/// The home an agent serves: (site id, name).
pub fn discover(agent: &str) -> Result<(String, String), String> {
    let (hp, _) = endpoint(agent, "")?;
    let mut s = tcp(&hp)?;
    write!(s, "POST /api/discover HTTP/1.1\r\nHost: {hp}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}").map_err(|e| e.to_string())?;
    let mut resp = vec![];
    s.read_to_end(&mut resp).map_err(|e| e.to_string())?;
    let resp = String::from_utf8_lossy(&resp);
    let (head, body) = resp.split_once("\r\n\r\n").ok_or("no answer from the agent")?;
    if !head.starts_with("HTTP/1.1 200") {
        return Err(format!("the agent answered {}", head.lines().next().unwrap_or("")));
    }
    let list: serde_json::Value = serde_json::from_str(body.trim()).map_err(|_| "this address is not a homecam agent")?;
    let first = &list[0];
    match (first["id"].as_str(), first["name"].as_str()) {
        (Some(id), Some(name)) => Ok((id.into(), name.into())),
        _ => Err("this address is not a homecam agent".into()),
    }
}

fn send(ws: &mut WebSocket<TcpStream>, m: &Msg) -> Result<(), String> {
    ws.send(Message::Text(m.to_json().into())).map_err(|e| e.to_string())
}

/// Runs until the camera stops.
/// `sh.agent` may hold several addresses (space-separated, e.g. the agent's addresses the server
/// gave): each failed try moves to the next. The device may change them while it runs (the home
/// found at a new address).
pub fn run(sh: &Arc<Shared>) {
    let stopped = || sh.stop.load(Ordering::Relaxed);
    let mut i = 0;
    while !stopped() {
        let agent = sh.agent.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let addrs: Vec<&str> = agent.split_whitespace().filter(|a| endpoint(a, "").is_ok()).collect();
        let wait = match addrs.get(i % addrs.len().max(1)) {
            None => {
                sh.set_link("no address for the home's agent");
                10
            }
            Some(addr) => match session(sh, addr) {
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
fn session(sh: &Arc<Shared>, agent: &str) -> Result<u64, String> {
    let (hp, url) = endpoint(agent, "/ws/view")?;
    let stream = tcp(&hp)?;
    let (mut ws, _) = tungstenite::client(url.as_str(), stream).map_err(|e| e.to_string())?;
    ws.get_ref().set_read_timeout(Some(Duration::from_millis(100))).ok();
    let (camera, site) = {
        let r = sh.rec();
        (r.camera.clone(), r.site.clone())
    };
    let fresh = sh.fresh.swap(false, Ordering::Relaxed);
    send(&mut ws, &Msg::Hello { role: Role::Camera, version: 2, site, camera: Some(camera), name: Some(sh.name.clone()), codecs: vec!["avc1".into()], key: Some(sh.key.public.clone()), fresh })?;
    let (live_tx, live_rx) = channel::<Vec<u8>>();
    let live = LiveTx { tx: live_tx, queued: Arc::default() };
    let t0 = Instant::now();
    let now = || t0.elapsed().as_secs_f64();
    let mut up = Uplink::<Piece>::new(now());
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
            Step::Welcome { site_name, settings, .. } => {
                sh.set_link(&format!("connected to {site_name}"));
                if let Some(s) = settings {
                    sh.rec().settings = s;
                    let _ = std::fs::write(sh.dir.join("settings.json"), serde_json::to_vec(&s).unwrap_or_default());
                }
            }
            Step::Send(wanted) => send_wanted(sh, &mut ws, &mut up, wanted)?,
            Step::Done { pieces, prune } => sent(sh, pieces, prune),
            Step::Live(on) => {
                let mut r = sh.rec();
                r.out.live = on.then(|| live.clone());
                r.set_live(on);
            }
            Step::Forget(period) => {
                sh.outbox.forget(&period);
                sh.outbox_ready();
            }
            Step::Replaced => {
                sh.rec().out.failed = "stopped: this camera was started again somewhere else".into();
                sh.stop.store(true, Ordering::Relaxed);
                return Ok(0);
            }
            Step::Removed => {
                sh.rec().out.failed = "stopped: the owner removed this camera".into();
                sh.stop.store(true, Ordering::Relaxed);
                return Ok(0);
            }
            Step::Refused { status, wait_s, .. } => {
                sh.set_link(&status);
                return Ok(wait_s);
            }
            Step::Nothing => {}
        }
    }
}

/// Send what the agent wants: offered now, or a kept clip someone is watching.
fn send_wanted(sh: &Shared, ws: &mut WebSocket<TcpStream>, up: &mut Uplink<Piece>, wanted: Vec<(String, Option<Piece>)>) -> Result<(), String> {
    for (h, offered) in wanted {
        let bytes = match offered {
            Some(p) => sh.outbox.read(&p).ok(),
            None => sh.outbox.kept(&h),
        };
        let Some(bytes) = bytes else {
            up.lost(&h);
            continue;
        };
        for f in proto::piece_frames(&h, &bytes) {
            ws.send(Message::Binary(f.into())).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// The agent has these: drop each, or keep its video on the camera, within the home's limits.
fn sent(sh: &Shared, pieces: Vec<(Piece, bool)>, prune: Option<proto::Hold>) {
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
        assert_eq!(endpoint("http://10.0.2.2:3095/", "/ws/view").unwrap().1, "ws://10.0.2.2:3095/ws/view");
        assert_eq!(endpoint("192.168.1.4", "").unwrap().0, "192.168.1.4:80");
        assert!(endpoint("https://x", "").is_err());
    }
}
