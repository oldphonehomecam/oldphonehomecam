//! Opens a link: a camera's, or a viewer's.

use crate::adapters::clock::sleep;
use crate::adapters::js::msg;
use crate::adapters::link::{Incoming, Link, handlers};
use crate::adapters::me::served_by_computer;
use crate::adapters::other_computers::{learn_others, others};
use crate::adapters::page;
use crate::adapters::texts::texts;
use crate::models::res::Res;
use futures::channel::mpsc::unbounded;
use wasm_bindgen::JsCast;
use web_sys::{BinaryType, WebSocket};

/// The server's WebSocket URL for `path`.
pub fn ws_url(path: &str) -> String {
    let origin = page::window().location().origin().unwrap_or_default();
    format!("{}{path}", origin.replacen("http", "ws", 1))
}

impl Link {
    /// Connect a camera: on a LAN home computer page, uses `/ws/view`; on the cloud server, connects
    /// directly to `/ws/camera?home_id=<home_id>`.
    /// When the home computer behind this page doesn't take it, another one of the home may be in
    /// charge.
    pub async fn camera(home_id: &str) -> Res<(Self, Incoming)> {
        let others = others();
        let at_home = served_by_computer().await;
        let path = if at_home || !others.is_empty() {
            "/ws/view".to_string()
        } else {
            format!("/ws/camera?home_id={home_id}")
        };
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

    pub(crate) async fn ws(url: &str) -> Res<(Self, Incoming)> {
        let ws = WebSocket::new(url).map_err(msg)?;
        ws.set_binary_type(BinaryType::Arraybuffer);
        let (tx, rx) = unbounded();
        let (on_msg, on_close) = handlers(tx);
        ws.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        for _ in 0..1000 {
            match ws.ready_state() {
                WebSocket::OPEN => {
                    return Ok((
                        Self {
                            ws,
                            _handlers: vec![on_msg, on_close],
                        },
                        Incoming(rx),
                    ));
                }
                WebSocket::CONNECTING => sleep(10).await,
                _ => break,
            }
        }
        Err((texts().connection_refused)().into())
    }
}
