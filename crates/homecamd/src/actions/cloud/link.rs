//! One link to the server, until it drops.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::{Stream, StreamExt};
use protocol::Msg;
use shared::Error;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::{self, Message};

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::cloud::connect::LinkOut;

pub(crate) struct Link<'a> {
    pub(crate) computer: &'a Arc<ThisComputer>,
    pub(crate) tx: mpsc::Sender<LinkOut>,
    /// pieces offered and not yet acknowledged
    pub(crate) inflight: HashSet<String>,
    /// the server's last sign of taking pieces
    pub(crate) progress: Instant,
    pub(crate) announced: Instant,
    /// live video relayed to the server, by camera
    pub(crate) relays: HashMap<String, JoinHandle<()>>,
}

impl Link<'_> {
    /// Messages from the server, and pieces offered as they come, until the link drops.
    pub(crate) async fn run(
        &mut self,
        mut stream: impl Stream<Item = Result<Message, tungstenite::Error>> + Unpin,
    ) -> Result<(), Error> {
        let mut tick = tokio::time::interval(Duration::from_secs(2));
        loop {
            tokio::select! {
                m = stream.next() => {
                    let Some(m) = m else { return Ok(()) };
                    let t = match m? {
                        Message::Text(t) => t,
                        Message::Close(_) => return Ok(()),
                        _ => continue,
                    };
                    match Msg::from_json(&t) {
                        Ok(msg) => self.on_message(msg).await,
                        Err(e) => eprintln!("homecamd: server sent a bad message: {e}"),
                    }
                }
                _ = tick.tick() => {}
                () = self.computer.forward.notified() => {}
            }
            if self.announced.elapsed() > Duration::from_secs(60) {
                self.announced = Instant::now();
                self.computer.announce_cameras().await; // keeps the server's online marks current
            }
            if !self.offer().await {
                return Ok(());
            }
        }
    }
}
