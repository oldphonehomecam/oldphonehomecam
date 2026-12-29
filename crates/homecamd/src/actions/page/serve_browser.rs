//! One browser's connection, a camera's or a viewer's: what it says, answered until it goes away, is refused,
//! or this computer is no longer in charge.

use std::collections::HashMap;
use std::sync::Arc;

use shared::receive_pieces::Inbox;

use crate::actions::page::connection::Conn;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::{Connection, In};
use crate::adapters::network::same_network;

/// One browser connection (camera or viewer), until the browser goes away or is refused.
pub(crate) async fn serve_browser(computer: Arc<ThisComputer>, mut s: Connection) {
    let Some(In::Open { caller }) = s.rx.recv().await else {
        return;
    };
    let lan = caller.ip().is_loopback() || same_network(computer.lan_ip(), caller.ip());
    let mut c = Conn {
        computer,
        tx: s.tx,
        caller,
        lan,
        role: None,
        device: String::new(),
        owner: false,
        challenge: None,
        inbox: Inbox::default(),
        watching: HashMap::new(),
    };
    let mut charge = c.computer.computers.charge.subscribe();
    loop {
        let m = tokio::select! {
            m = s.rx.recv() => m,
            _ = charge.wait_for(|c| !*c) => None,
        };
        let Some(m) = m else { break };
        let go_on = match m {
            In::Open { .. } => true,
            In::Text(t) => c.text(&t).await,
            In::Binary(b) => {
                c.binary(b).await;
                true
            }
        };
        if !go_on {
            break;
        }
    }
    c.close().await;
}
