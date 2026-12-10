//! A WebRTC peer for one browser (camera or viewer), answering its offer, with one data channel.
//!
//! The browser opens the channel; we get its messages on [`Session::rx`] and send with
//! [`Session::tx`]. The first message is always [`In::Open`] with the address the browser's
//! packets come from: the agent uses it to decide whether the session is on its own network.

use std::collections::VecDeque;
use std::net::{IpAddr, SocketAddr};
use std::time::Instant;

use str0m::change::SdpOffer;
use str0m::channel::ChannelId;
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, Input, Output, Rtc, RtcConfig};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

pub enum In {
    Open { peer: SocketAddr },
    Text(String),
    Binary(Vec<u8>),
}

pub enum Out {
    Text(String),
    Binary(Vec<u8>),
}

pub struct Session {
    pub rx: mpsc::Receiver<In>,
    pub tx: mpsc::Sender<Out>,
}

/// Accept a browser's offer (JSON `{"type":"offer","sdp":...}`); returns the answer (JSON) and
/// the session, whose I/O runs on its own task until the browser goes away.
pub async fn answer(offer_json: &str, local_ip: IpAddr) -> Result<(String, Session), String> {
    let offer: SdpOffer = serde_json::from_str(offer_json).map_err(|e| format!("bad offer: {e}"))?;
    let sock = UdpSocket::bind((local_ip, 0)).await.map_err(|e| e.to_string())?;
    let local = sock.local_addr().map_err(|e| e.to_string())?;
    let mut rtc = RtcConfig::new().build(Instant::now());
    rtc.add_local_candidate(Candidate::host(local, "udp").map_err(|e| e.to_string())?).ok_or("candidate refused")?;
    let answer = rtc.sdp_api().accept_offer(offer).map_err(|e| format!("offer refused: {e}"))?;
    let (in_tx, rx) = mpsc::channel(256);
    let (tx, out_rx) = mpsc::channel(256);
    tokio::spawn(run(rtc, sock, in_tx, out_rx));
    Ok((serde_json::to_string(&answer).map_err(|e| e.to_string())?, Session { rx, tx }))
}

async fn run(mut rtc: Rtc, sock: UdpSocket, in_tx: mpsc::Sender<In>, mut out_rx: mpsc::Receiver<Out>) {
    let local = sock.local_addr().expect("bound");
    let mut buf = vec![0u8; 2048];
    let (mut cid, mut last_peer, mut pending): (Option<ChannelId>, Option<SocketAddr>, VecDeque<Out>) = (None, None, VecDeque::new());
    let opened = Instant::now();
    loop {
        // drain everything str0m wants to do, up to its next timeout
        let deadline = loop {
            match rtc.poll_output() {
                Ok(Output::Timeout(t)) => break t,
                Ok(Output::Transmit(t)) => {
                    let _ = sock.send_to(&t.contents, t.destination).await;
                }
                Ok(Output::Event(e)) => match e {
                    Event::ChannelOpen(id, _) => {
                        cid = Some(id);
                        if let Some(mut ch) = rtc.channel(id) {
                            ch.set_buffered_amount_low_threshold(256 << 10);
                        }
                        let peer = last_peer.unwrap_or(local);
                        if in_tx.send(In::Open { peer }).await.is_err() {
                            return;
                        }
                    }
                    Event::ChannelData(d) => {
                        let m = if d.binary { In::Binary(d.data) } else { In::Text(String::from_utf8_lossy(&d.data).into_owned()) };
                        if in_tx.send(m).await.is_err() {
                            return;
                        }
                    }
                    Event::ChannelClose(_) | Event::IceConnectionStateChange(IceConnectionState::Disconnected) => return,
                    _ => {}
                },
                Err(e) => {
                    eprintln!("homecamd: webrtc session ended: {e}");
                    return;
                }
            }
        };
        // nobody connected within a minute: give up
        if cid.is_none() && opened.elapsed().as_secs() > 60 {
            return;
        }
        // send what we can; the rest waits for room in the SCTP buffers
        if let Some(mut ch) = cid.and_then(|id| rtc.channel(id)) {
            while let Some(m) = pending.front() {
                let ok = match m {
                    Out::Text(s) => ch.write(false, s.as_bytes()),
                    Out::Binary(b) => ch.write(true, b),
                };
                match ok {
                    Ok(true) => {
                        pending.pop_front();
                    }
                    Ok(false) => break,
                    Err(_) => return,
                }
            }
        }
        let room = pending.len() < 64;
        let wait = deadline.saturating_duration_since(Instant::now());
        tokio::select! {
            r = sock.recv_from(&mut buf) => {
                let Ok((n, source)) = r else { return };
                last_peer = Some(source);
                let Ok(contents) = buf[..n].try_into() else { continue };
                if rtc.handle_input(Input::Receive(Instant::now(), Receive { proto: Protocol::Udp, source, destination: local, contents })).is_err() {
                    return;
                }
            }
            m = out_rx.recv(), if room => match m {
                Some(m) => pending.push_back(m),
                None => return, // the agent dropped the session
            },
            _ = tokio::time::sleep(wait) => {
                if rtc.handle_input(Input::Timeout(Instant::now())).is_err() {
                    return;
                }
            }
        }
    }
}

/// The local address used to reach the LAN (the one other devices see).
pub fn lan_ip() -> Option<IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?; // TEST-NET; nothing is sent
    s.local_addr().ok().map(|a| a.ip())
}

/// Is `peer` on the same network as `local`? Uses the interface's real netmask.
pub fn same_network(local: IpAddr, peer: IpAddr) -> bool {
    if local == peer {
        return true;
    }
    let Some(mask) = netmask(local) else { return false };
    match (local, peer, mask) {
        (IpAddr::V4(l), IpAddr::V4(p), IpAddr::V4(m)) => u32::from(l) & u32::from(m) == u32::from(p) & u32::from(m),
        (IpAddr::V6(l), IpAddr::V6(p), IpAddr::V6(m)) => u128::from(l) & u128::from(m) == u128::from(p) & u128::from(m),
        _ => false,
    }
}

fn netmask(ip: IpAddr) -> Option<IpAddr> {
    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut ifap) != 0 {
            return None;
        }
        let mut found = None;
        let mut cur = ifap;
        while !cur.is_null() {
            let ifa = &*cur;
            if let (Some(a), Some(m)) = (sockaddr_ip(ifa.ifa_addr), sockaddr_ip(ifa.ifa_netmask)) {
                if a == ip {
                    found = Some(m);
                    break;
                }
            }
            cur = ifa.ifa_next;
        }
        libc::freeifaddrs(ifap);
        found
    }
}

unsafe fn sockaddr_ip(sa: *const libc::sockaddr) -> Option<IpAddr> {
    if sa.is_null() {
        return None;
    }
    // SAFETY: the family says which sockaddr type the pointer refers to
    unsafe {
        match (*sa).sa_family as i32 {
            libc::AF_INET => {
                let s = &*(sa as *const libc::sockaddr_in);
                Some(IpAddr::from(u32::from_be(s.sin_addr.s_addr).to_be_bytes()))
            }
            libc::AF_INET6 => {
                let s = &*(sa as *const libc::sockaddr_in6);
                Some(IpAddr::from(s.sin6_addr.s6_addr))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_network() {
        let Some(ip) = lan_ip() else { return };
        assert!(same_network(ip, ip));
        assert!(!same_network(ip, "8.8.8.8".parse().unwrap()));
        if let IpAddr::V4(v4) = ip {
            let o = v4.octets();
            let neighbour = IpAddr::from([o[0], o[1], o[2], if o[3] == 1 { 2 } else { 1 }]);
            assert!(same_network(ip, neighbour), "a /24 neighbour of {ip}");
        }
    }
}
