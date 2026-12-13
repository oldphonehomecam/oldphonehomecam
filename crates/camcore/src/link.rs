//! The link to the home's agent, as the web camera's uploader does it: a WebSocket to the
//! agent's `/ws/view`, hello and the key's proof, then offering what the outbox holds (have,
//! want, ack), live video on request, and settings from the owner. It reconnects until the
//! camera stops.

use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::{Duration, Instant};

use proto::{Msg, Piece, Role};
use tungstenite::{Message, WebSocket};

use crate::native::LiveTx;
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
pub fn run(sh: &Arc<Shared>) {
    let stopped = || sh.stop.load(Ordering::Relaxed);
    while !stopped() {
        let wait = match session(sh) {
            Ok(w) => w,
            Err(e) => {
                sh.set_link(&format!("not connected ({e}); recording into this device, retrying"));
                10
            }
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
#[expect(clippy::too_many_lines, reason = "to split (2026-12-12 refactor)")]
fn session(sh: &Arc<Shared>) -> Result<u64, String> {
    let (hp, url) = endpoint(&sh.agent, "/ws/view")?;
    let stream = tcp(&hp)?;
    let (mut ws, _) = tungstenite::client(url.as_str(), stream).map_err(|e| e.to_string())?;
    ws.get_ref().set_read_timeout(Some(Duration::from_millis(100))).ok();
    let (camera, site) = {
        let r = sh.rec();
        (r.camera.clone(), r.site.clone())
    };
    send(&mut ws, &Msg::Hello { role: Role::Camera, version: 1, site, camera: Some(camera), name: Some(sh.name.clone()), codecs: vec!["avc1".into()], key: Some(sh.key.public.clone()) })?;
    let (live_tx, live_rx) = channel::<Vec<u8>>();
    let live = LiveTx { tx: live_tx, queued: Arc::default() };
    let mut inflight: HashMap<String, Piece> = HashMap::new();
    let (mut last_offer, mut last_progress, mut welcomed) = (None::<Instant>, Instant::now(), false);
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
        if welcomed {
            let p = sh.rec().power;
            if sent_power != Some(p) {
                send(&mut ws, &Msg::Power(p))?;
                sent_power = Some(p);
            }
        }
        if welcomed && inflight.is_empty() && last_offer.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            last_offer = Some(Instant::now());
            let (ready, total) = sh.outbox.ready();
            sh.set_outbox(ready.len(), total);
            let batch: Vec<Piece> = ready.into_iter().take(40).collect();
            if !batch.is_empty() {
                inflight = batch.iter().map(|p| (p.hash.clone(), p.clone())).collect();
                last_progress = Instant::now();
                send(&mut ws, &Msg::Have { pieces: batch })?;
            }
        }
        if !inflight.is_empty() && last_progress.elapsed() > Duration::from_secs(60) {
            inflight.clear(); // the agent went quiet: offer again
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
        match m {
            Msg::Challenge { nonce } => send(&mut ws, &Msg::Proof { sig: sh.key.sign(&nonce)? })?,
            Msg::Welcome { site_name, settings, .. } => {
                welcomed = true;
                sh.set_link(&format!("connected to {site_name}"));
                if let Some(s) = settings {
                    sh.rec().settings = s;
                    let _ = std::fs::write(sh.dir.join("settings.json"), serde_json::to_vec(&s).unwrap_or_default());
                }
            }
            Msg::Want { hashes } => {
                last_progress = Instant::now();
                for h in hashes {
                    // offered now, or a kept clip someone is watching
                    let bytes = match inflight.get(&h) {
                        Some(p) => sh.outbox.read(p).ok(),
                        None => sh.outbox.kept(&h),
                    };
                    match bytes {
                        Some(bytes) => {
                            for f in proto::piece_frames(&h, &bytes) {
                                ws.send(Message::Binary(f.into())).map_err(|e| e.to_string())?;
                            }
                        }
                        None => {
                            inflight.remove(&h);
                        }
                    }
                }
            }
            Msg::Ack { hashes } => {
                last_progress = Instant::now();
                let hold = *sh.hold.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                for h in hashes {
                    if let Some(p) = inflight.remove(&h) {
                        match hold {
                            Some(_) if p.kind.is_video() => sh.outbox.keep(&p),
                            _ => sh.outbox.remove(&p),
                        }
                    }
                }
                if let Some(h) = hold {
                    sh.outbox.prune_kept(h.gb, h.days, crate::rec::Out::now_ms(&sh.rec().out));
                }
                let (ready, total) = sh.outbox.ready();
                sh.set_outbox(ready.len(), total);
            }
            Msg::Watch { on, .. } => {
                let mut r = sh.rec();
                r.out.live = on.then(|| live.clone());
                r.set_live(on);
            }
            Msg::Forget { period, .. } => {
                // the owner deleted it: what is still waiting or kept here goes
                inflight.retain(|_, p| p.period.as_deref() != Some(period.as_str()));
                sh.outbox.forget(&period);
                let (ready, total) = sh.outbox.ready();
                sh.set_outbox(ready.len(), total);
            }
            Msg::Hold { hold } => {
                *sh.hold.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = hold;
            }
            Msg::Replaced => {
                sh.rec().out.failed = "stopped: this camera was started again somewhere else".into();
                sh.stop.store(true, Ordering::Relaxed);
                return Ok(0);
            }
            Msg::Error { message } => {
                return if message.contains("approve") {
                    sh.set_link("waiting for the owner to approve this camera (on the watch page)");
                    Ok(5)
                } else {
                    sh.set_link(&format!("the agent refused: {message}"));
                    Ok(20)
                };
            }
            _ => {}
        }
    }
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
