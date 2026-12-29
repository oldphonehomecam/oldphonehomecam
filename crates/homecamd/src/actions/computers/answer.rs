//! Another computer of this home calls, or one that asks to join.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::ws::{Message as WsMsg, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::response::{IntoResponse, Response};
use protocol::computer::{code, ComputerMsg, NotIn, VERSION};
use protocol::Reason;
use shared::{camera_key, Error, Refusal};

use crate::actions::computers::ask_owner::{ask_owner, shown_name};
use crate::actions::computers::prove::{challenge, refuse};
use crate::actions::computers::records::records;
use crate::actions::computers::talk::connection::talk;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::computers::wire::{wire, Wire, HELLO};
use crate::adapters::http::connection::{In, Out};
use crate::adapters::network::same_network;

/// `/ws/computer`: another computer of this home, or one that asks to join.
pub(crate) async fn answer(
    State(computer): State<Arc<ThisComputer>>,
    ConnectInfo(caller): ConnectInfo<SocketAddr>,
    ws: WebSocketUpgrade,
) -> Response {
    if computer.computers.port.is_none() || !(caller.ip().is_loopback() || same_network(computer.lan_ip(), caller.ip()))
    {
        return Refusal(Reason::NotAtHome).into_response();
    }
    ws.on_upgrade(move |sock: WebSocket| async move {
        let w = wire(
            sock,
            |m| match m {
                Out::Text(t) => WsMsg::Text(t.into()),
                Out::Binary(b) => WsMsg::Binary(b),
            },
            WsMsg::Close(None),
            |m| match m {
                WsMsg::Text(t) => Some(In::Text(t.to_string())),
                WsMsg::Binary(b) => Some(In::Binary(b)),
                _ => None,
            },
        );
        if let Err(e) = answered(&computer, w, caller.ip()).await {
            eprintln!("homecamd: another computer at {}: {e}", caller.ip());
        }
    })
}

/// Talks with a computer that called: it proves who it is, joins if it isn't of this home yet and the
/// owner lets it in, and then the two keep each other's copy.
pub(crate) async fn answered(computer: &Arc<ThisComputer>, mut w: Wire, ip: IpAddr) -> Result<(), Error> {
    let ComputerMsg::Hello {
        version,
        home_id,
        key,
        name,
        commit,
        port,
    } = w.next(HELLO).await?
    else {
        return Err("no hello".into());
    };
    if version != VERSION {
        return refuse(&w, NotIn::OtherVersion);
    }
    if home_id != computer.home_id {
        return refuse(&w, NotIn::OtherHome);
    }
    let (nonce, theirs) = challenge(computer, &mut w, &key, &commit).await?;
    let id = camera_key::camera_id(&key);
    if !records(computer).contains_key(&id) {
        if !computer.in_charge() {
            return refuse(&w, NotIn::AskTheOneInCharge);
        }
        let name = shown_name(&name);
        eprintln!("homecamd: {name} at {ip} asks to join this home as a computer: the owner decides");
        let digits = code(&key, &computer.computers.key.public, &theirs, &nonce);
        match ask_owner(computer, &mut w, &id, &name, digits).await {
            Some(true) => computer.let_in(&id, &key, &name, SocketAddr::new(ip, port))?,
            Some(false) => return refuse(&w, NotIn::OwnerSaidNo),
            None => return Ok(()),
        }
    }
    w.say(&ComputerMsg::In);
    talk(computer, &id, w).await;
    Ok(())
}
