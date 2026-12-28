//! Another computer of this home calls, or one that asks to join.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::ws::{Message as WsMsg, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use protocol::computer::{code, signed, ComputerMsg, VERSION};
use shared::{camera_key, token, Error};
use tokio::sync::watch;

use crate::actions::computers::records::records;
use crate::actions::computers::state::Pending;
use crate::actions::computers::talk::connection::talk;
use crate::actions::home::this_computer::ThisComputer;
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
        return (StatusCode::FORBIDDEN, "the home's computers are on its network").into_response();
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

pub(crate) async fn answered(computer: &Arc<ThisComputer>, mut w: Wire, ip: IpAddr) -> Result<(), Error> {
    let me = &computer.computers;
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
    let nonce = token::token();
    w.say(&ComputerMsg::Challenge {
        key: me.key.public.clone(),
        name: me.name.clone(),
        sig: me.key.sign(&signed("other", &commit, &nonce, &me.certificate))?,
        nonce: nonce.clone(),
    });
    let ComputerMsg::Proof { nonce: theirs, sig } = w.next(HELLO).await? else {
        return Err("no proof".into());
    };
    if domain::hash(theirs.as_bytes()) != commit
        || !camera_key::camera_proof_ok(&key, &signed("dialer", &commit, &nonce, &me.certificate), &sig)
    {
        return refuse(&w, "its key did not check out");
    }
    let id = camera_key::camera_id(&key);
    if !records(computer).contains_key(&id) {
        if !computer.in_charge() {
            return refuse(&w, "this isn't the computer in charge: ask that one");
        }
        let name: String = if name.trim().is_empty() {
            "Computer".into()
        } else {
            name.trim().chars().take(60).collect()
        };
        w.say(&ComputerMsg::Waiting);
        let (yes, mut answer) = watch::channel(None);
        eprintln!("homecamd: {name} at {ip} asks to join this home as a computer: the owner decides");
        me.pending.lock().expect("pending lock").insert(
            id.clone(),
            Pending {
                name: name.clone(),
                code: code(&key, &me.key.public, &theirs, &nonce),
                yes,
            },
        );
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
