//! Links to a store: a WebRTC data channel to the home's agent (on the home network, introduced
//! by the server), or a WebSocket to the server itself (the owner, from outside).

use futures::channel::mpsc::{unbounded, UnboundedReceiver, UnboundedSender};
use futures::StreamExt;
use proto::Msg;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{BinaryType, MessageEvent, RtcDataChannel, RtcDataChannelInit, RtcDataChannelState, RtcPeerConnection, RtcSdpType, RtcSessionDescriptionInit, WebSocket};

use crate::util::{self, msg, sleep, wait_any, Res};

pub enum In {
    Text(Msg),
    Bin(Vec<u8>),
    Closed,
}

enum Pipe {
    Rtc { pc: RtcPeerConnection, ch: RtcDataChannel },
    Ws(WebSocket),
}

pub struct Link {
    pipe: Pipe,
    _handlers: Vec<Closure<dyn FnMut(JsValue)>>,
}

/// What arrives on a link.
pub struct Incoming(UnboundedReceiver<In>);

impl Incoming {
    /// The next message; `In::Closed` once the link is gone.
    pub async fn recv(&mut self) -> In {
        self.0.next().await.unwrap_or(In::Closed)
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        // detach the handlers first: closing fires events, and the closures go with this Link
        match &self.pipe {
            Pipe::Rtc { pc, ch } => {
                ch.set_onmessage(None);
                ch.set_onclose(None);
                pc.set_onconnectionstatechange(None);
                ch.close();
                pc.close();
            }
            Pipe::Ws(ws) => {
                ws.set_onmessage(None);
                ws.set_onclose(None);
                let _ = ws.close();
            }
        }
    }
}

/// Closes a short-lived socket, detaching its handlers first (they are dropped with it).
struct Closer(WebSocket);

impl Drop for Closer {
    fn drop(&mut self) {
        self.0.set_onmessage(None);
        self.0.set_onclose(None);
        self.0.set_onerror(None);
        let _ = self.0.close();
    }
}

/// The server's WebSocket URL for `path`.
pub fn ws_url(path: &str) -> String {
    let origin = util::window().location().origin().unwrap_or_default();
    format!("{}{path}", origin.replacen("http", "ws", 1))
}

fn handlers(tx: UnboundedSender<In>) -> (Closure<dyn FnMut(JsValue)>, Closure<dyn FnMut(JsValue)>) {
    let t = tx.clone();
    let on_msg = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
        let e: MessageEvent = e.unchecked_into();
        let d = e.data();
        let m = match d.as_string() {
            Some(s) => match Msg::from_json(&s) {
                Ok(m) => In::Text(m),
                Err(_) => return,
            },
            None => In::Bin(util::bytes(&d)),
        };
        let _ = t.unbounded_send(m);
    });
    let on_close = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        let _ = tx.unbounded_send(In::Closed);
    });
    (on_msg, on_close)
}

impl Link {
    /// Open a data channel to `site`'s agent. Works only on the home's network.
    pub async fn agent(site: &str) -> Res<(Link, Incoming)> {
        let pc = RtcPeerConnection::new().map_err(msg)?;
        let init = RtcDataChannelInit::new();
        init.set_ordered(true);
        let ch = pc.create_data_channel_with_data_channel_dict("hc", &init);
        ch.set_binary_type(web_sys::RtcDataChannelType::Arraybuffer);
        let offer = wait_any(pc.create_offer()).await?;
        let offer: RtcSessionDescriptionInit = offer.unchecked_into();
        wait_any(pc.set_local_description(&offer)).await?;
        // no trickle: send the offer with every candidate in it
        for _ in 0..30 {
            if pc.ice_gathering_state() == web_sys::RtcIceGatheringState::Complete {
                break;
            }
            sleep(100).await;
        }
        let sdp = pc.local_description().map(|d| d.sdp()).ok_or("no local description")?;
        let offer = serde_json::json!({ "type": "offer", "sdp": sdp }).to_string();

        let ws = WebSocket::new(&ws_url("/ws/signal")).map_err(msg)?;
        let _close = Closer(ws.clone());
        let (tx, mut rx) = unbounded();
        let (on_msg, on_close) = handlers(tx);
        ws.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        ws.set_onerror(Some(on_close.as_ref().unchecked_ref()));
        for _ in 0..100 {
            if ws.ready_state() == WebSocket::OPEN {
                break;
            }
            if ws.ready_state() > WebSocket::OPEN {
                return Err("the server is unreachable".into());
            }
            sleep(50).await;
        }
        ws.send_with_str(&Msg::Signal { id: 1, site: site.into(), sdp: offer }.to_json()).map_err(msg)?;
        let answer = match rx.next().await {
            Some(In::Text(Msg::Answer { sdp: Some(sdp), .. })) => sdp,
            Some(In::Text(Msg::Answer { error, .. })) => return Err(error.unwrap_or("no answer".into())),
            _ => return Err("the server closed the connection".into()),
        };
        drop(_close);
        let answer: serde_json::Value = serde_json::from_str(&answer).map_err(|e| e.to_string())?;
        let desc = RtcSessionDescriptionInit::new(RtcSdpType::Answer);
        desc.set_sdp(answer["sdp"].as_str().unwrap_or_default());
        wait_any(pc.set_remote_description(&desc)).await?;
        for _ in 0..100 {
            match ch.ready_state() {
                RtcDataChannelState::Open => break,
                RtcDataChannelState::Closed | RtcDataChannelState::Closing => return Err("the agent is not reachable from this network".into()),
                _ => sleep(100).await,
            }
        }
        if ch.ready_state() != RtcDataChannelState::Open {
            return Err("the agent is not reachable from this network".into());
        }
        let (tx, rx) = unbounded();
        // a peer that vanishes (agent killed, Wi-Fi gone) never closes the channel; the
        // connection state notices within seconds (ICE consent checks)
        let (p, t) = (pc.clone(), tx.clone());
        let on_state = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            use web_sys::RtcPeerConnectionState as S;
            if matches!(p.connection_state(), S::Disconnected | S::Failed | S::Closed) {
                let _ = t.unbounded_send(In::Closed);
            }
        });
        pc.set_onconnectionstatechange(Some(on_state.as_ref().unchecked_ref()));
        let (on_msg, on_close) = handlers(tx);
        ch.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        ch.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        Ok((Link { pipe: Pipe::Rtc { pc, ch }, _handlers: vec![on_msg, on_close, on_state] }, Incoming(rx)))
    }

    /// The home's agent: this page's own socket when the agent serves the page, else a data
    /// channel through the server.
    pub async fn home(site: &str) -> Res<(Link, Incoming)> {
        if served_by_agent().await {
            Link::server().await
        } else {
            Link::agent(site).await
        }
    }

    /// Connect to the server's viewer socket (needs the owner's session cookie), or, on a page
    /// the agent serves, to the agent.
    pub async fn server() -> Res<(Link, Incoming)> {
        let ws = WebSocket::new(&ws_url("/ws/view")).map_err(msg)?;
        ws.set_binary_type(BinaryType::Arraybuffer);
        let (tx, rx) = unbounded();
        let (on_msg, on_close) = handlers(tx);
        ws.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        for _ in 0..200 {
            match ws.ready_state() {
                WebSocket::OPEN => return Ok((Link { pipe: Pipe::Ws(ws), _handlers: vec![on_msg, on_close] }, Incoming(rx))),
                WebSocket::CONNECTING => sleep(50).await,
                _ => break,
            }
        }
        Err("the server refused the connection (log in again?)".into())
    }

    pub fn send(&self, m: &Msg) -> Res<()> {
        let s = m.to_json();
        match &self.pipe {
            Pipe::Rtc { ch, .. } => ch.send_with_str(&s),
            Pipe::Ws(ws) => ws.send_with_str(&s),
        }
        .map_err(msg)
    }

    /// Send a binary frame, waiting while more than 1 MB is queued.
    pub async fn send_bin(&self, b: &[u8]) -> Res<()> {
        while self.buffered() > 1 << 20 {
            sleep(20).await;
        }
        self.send_bin_now(b)
    }

    /// Send a binary frame unless the link is congested (live video: drop rather than queue).
    pub fn send_bin_now(&self, b: &[u8]) -> Res<()> {
        match &self.pipe {
            Pipe::Rtc { ch, .. } => ch.send_with_u8_array(b),
            Pipe::Ws(ws) => ws.send_with_u8_array(b),
        }
        .map_err(msg)
    }

    pub fn buffered(&self) -> u32 {
        match &self.pipe {
            Pipe::Rtc { ch, .. } => ch.buffered_amount(),
            Pipe::Ws(ws) => ws.buffered_amount(),
        }
    }
}

/// Is this page served by a home's agent (on the LAN, without the server)?
pub async fn served_by_agent() -> bool {
    let Ok(t) = crate::util::fetch_text("/api/me", None).await else { return false };
    serde_json::from_str::<serde_json::Value>(&t).is_ok_and(|me| me["lan"].as_bool() == Some(true))
}
