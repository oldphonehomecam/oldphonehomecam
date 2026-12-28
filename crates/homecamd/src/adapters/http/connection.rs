//! One browser connection (camera or viewer) on the home computer's own `/ws/view` socket: its messages
//! come in on [`Connection::rx`] and go out on [`Connection::tx`]. The first message is always [`In::Open`]
//! with the browser's address: the home computer uses it to decide whether the connection is on its own
//! network.

use std::net::SocketAddr;

use bytes::Bytes;
use tokio::sync::mpsc;

pub enum In {
    Open { caller: SocketAddr },
    Text(String),
    Binary(Bytes),
}

pub enum Out {
    Text(String),
    Binary(Bytes),
}

pub struct Connection {
    pub rx: mpsc::Receiver<In>,
    pub tx: mpsc::Sender<Out>,
}
