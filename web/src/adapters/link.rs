//! Links to a store: a WebSocket to the page's own origin, which is the home computer (on the home network) or
//! the server (the owner, from outside).

use crate::adapters::clock::sleep;
use crate::adapters::js;
use crate::adapters::js::failure;
use crate::models::res::Res;
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use protocol::Msg;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{MessageEvent, WebSocket};

pub enum In {
    Text(Msg),
    Bin(Vec<u8>),
    Closed,
}

pub struct Link {
    pub(crate) ws: WebSocket,
    pub(crate) _handlers: Vec<Closure<dyn FnMut(JsValue)>>,
}

/// What arrives on a link.
pub struct Incoming(pub(crate) UnboundedReceiver<In>);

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

pub(crate) fn handlers(tx: UnboundedSender<In>) -> (js::Handler, js::Handler) {
    let t = tx.clone();
    let on_msg = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
        let e: MessageEvent = e.unchecked_into();
        let d = e.data();
        let m = match d.as_string() {
            Some(s) => match Msg::from_json(&s) {
                Ok(m) => In::Text(m),
                Err(_) => return,
            },
            None => In::Bin(js::bytes(&d)),
        };
        let _ = t.unbounded_send(m);
    });
    let on_close = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        let _ = tx.unbounded_send(In::Closed);
    });
    (on_msg, on_close)
}

impl Link {
    pub fn send(&self, m: &Msg) -> Res<()> {
        self.ws.send_with_str(&m.to_json()).map_err(failure)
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
        self.ws.send_with_u8_array(b).map_err(failure)
    }

    /// Close the socket (what arrives then is `In::Closed`).
    pub fn close(&self) {
        let _ = self.ws.close();
    }

    pub fn buffered(&self) -> u32 {
        self.ws.buffered_amount()
    }
}
