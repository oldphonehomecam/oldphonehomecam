//! Links to a store: a WebSocket to the page's own origin, which is the home computer (on the
//! home network) or the server (the owner, from outside).

use crate::locales::w;

use std::cell::RefCell;

use domain::Ms;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use futures::future::{LocalBoxFuture, Shared};
use futures::{FutureExt, StreamExt};
use protocol::Msg;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{BinaryType, MessageEvent, WebSocket};

use crate::util::{self, Res, msg, sleep};

pub enum In {
    Text(Msg),
    Bin(Vec<u8>),
    Closed,
}

pub struct Link {
    ws: WebSocket,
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
        self.ws.set_onmessage(None);
        self.ws.set_onclose(None);
        let _ = self.ws.close();
    }
}

/// The server's WebSocket URL for `path`.
pub fn ws_url(path: &str) -> String {
    let origin = util::window().location().origin().unwrap_or_default();
    format!("{}{path}", origin.replacen("http", "ws", 1))
}

fn handlers(tx: UnboundedSender<In>) -> (util::Handler, util::Handler) {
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
    /// Connect a camera: on a LAN home computer page, uses `/ws/view`; on the cloud server, connects
    /// directly to `/ws/camera?home_id=<home_id>`.
    /// When the home computer behind this page doesn't take it, another one of the home may be in
    /// charge.
    pub async fn camera(home_id: &str) -> Res<(Self, Incoming)> {
        let others = util::others();
        let at_home = served_by_computer().await;
        let path = if at_home || !others.is_empty() { "/ws/view".to_string() } else { format!("/ws/camera?home_id={home_id}") };
        let mut r = Self::ws(&ws_url(&path)).await;
        for u in others.iter().filter_map(|u| u.strip_prefix("http")) {
            if r.is_ok() {
                break;
            }
            r = Self::ws(&format!("ws{u}{path}")).await;
        }
        if at_home && r.is_ok() {
            learn_others().await;
        }
        r
    }

    /// Connect to the server's viewer socket (needs the owner's login cookie), or, on a page
    /// the home computer serves, to the home computer.
    pub async fn server() -> Res<(Self, Incoming)> {
        Self::ws(&ws_url("/ws/view")).await
    }

    async fn ws(url: &str) -> Res<(Self, Incoming)> {
        let ws = WebSocket::new(url).map_err(msg)?;
        ws.set_binary_type(BinaryType::Arraybuffer);
        let (tx, rx) = unbounded();
        let (on_msg, on_close) = handlers(tx);
        ws.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        for _ in 0..1000 {
            match ws.ready_state() {
                WebSocket::OPEN => return Ok((Self { ws, _handlers: vec![on_msg, on_close] }, Incoming(rx))),
                WebSocket::CONNECTING => sleep(10).await,
                _ => break,
            }
        }
        Err(w().errors.net_the_server_refused_the_connection.into())
    }

    pub fn send(&self, m: &Msg) -> Res<()> {
        self.ws.send_with_str(&m.to_json()).map_err(msg)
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
        self.ws.send_with_u8_array(b).map_err(msg)
    }

    /// Close the socket (what arrives then is `In::Closed`).
    pub fn close(&self) {
        let _ = self.ws.close();
    }

    pub fn buffered(&self) -> u32 {
        self.ws.buffered_amount()
    }
}

/// Ask this home computer about the others, for when it's off.
async fn learn_others() {
    let Ok(t) = util::fetch_text("/api/computers", None).await else { return };
    let v: serde_json::Value = serde_json::from_str(&t).unwrap_or_default();
    let urls: Vec<String> = serde_json::from_value(v["urls"].clone()).unwrap_or_default();
    util::keep_others(urls.iter());
}

/// `/api/me` answers for this long: the parts of a page that opens ask once between them
const ME_MS: Ms = 5_000;

type Me = Shared<LocalBoxFuture<'static, Res<serde_json::Value>>>;

thread_local! {
    static ME: RefCell<Option<(Ms, Me)>> = const { RefCell::new(None) };
}

/// What whoever serves this page says of this browser (`/api/me`).
pub async fn me() -> Res<serde_json::Value> {
    let now = util::now_ms();
    let asked = ME.with_borrow_mut(|m| match m {
        Some((at, f)) if now - *at < ME_MS => f.clone(),
        _ => {
            let f = async {
                let t = util::fetch_text("/api/me", None).await?;
                serde_json::from_str(&t).map_err(|e| e.to_string())
            }
            .boxed_local()
            .shared();
            *m = Some((now, f.clone()));
            f
        }
    });
    let r = asked.await;
    if r.is_err() {
        forget_me();
    }
    r
}

/// Something changed (a login, a log-out, a new home): the next [`me`] asks again.
pub fn forget_me() {
    ME.set(None);
}

/// Is this page served by a home computer (on the LAN, without the server)?
pub async fn served_by_computer() -> bool {
    me().await.is_ok_and(|me| me["lan"].as_bool() == Some(true))
}
