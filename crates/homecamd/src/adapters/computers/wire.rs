//! A connection between two computers, whichever library its socket came from.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use protocol::computer::ComputerMsg;
use shared::Error;
use tokio::sync::mpsc;

use crate::adapters::http::connection::{In, Out};

// ----- one connection

/// The two sides of a connection, whichever library it came from. `say` goes before `send`: what
/// is said never waits for pieces, so two computers sending each other a lot can't lock up.
pub(crate) struct Wire {
    pub(crate) hear: mpsc::Receiver<In>,
    pub(crate) say: mpsc::UnboundedSender<Out>,
    pub(crate) send: mpsc::Sender<Out>,
}

impl Wire {
    pub(crate) fn say(&self, m: &ComputerMsg) {
        let _ = self.say.send(Out::Text(m.to_json()));
    }

    /// The next message, within `t`.
    pub(crate) async fn next(&mut self, t: Duration) -> Result<ComputerMsg, Error> {
        match tokio::time::timeout(t, self.hear.recv()).await {
            Ok(Some(In::Text(t))) => Ok(serde_json::from_str(&t)?),
            Ok(Some(_)) => Err("it said something else than expected".into()),
            Ok(None) => Err("it hung up".into()),
            Err(_) => Err("it doesn't answer".into()),
        }
    }
}

/// The wire of a socket: `out` and `inn` turn its messages into ours.
pub(crate) fn wire<S, M, E>(sock: S, out: fn(Out) -> M, bye: M, inn: fn(M) -> Option<In>) -> Wire
where
    S: futures_util::Stream<Item = Result<M, E>> + futures_util::Sink<M> + Send + Unpin + 'static,
    M: Send + 'static,
    E: Send,
{
    let (mut sink, mut stream) = sock.split();
    let (say, mut said) = mpsc::unbounded_channel::<Out>();
    let (send, mut sent) = mpsc::channel::<Out>(16);
    let (heard, hear) = mpsc::channel(256);
    tokio::spawn(async move {
        loop {
            let m = tokio::select! {
                biased;
                m = said.recv() => m,
                Some(m) = sent.recv() => Some(m),
            };
            let Some(m) = m else { break };
            if sink.send(out(m)).await.is_err() {
                return;
            }
        }
        let _ = sink.send(bye).await;
        let _ = sink.close().await;
    });
    tokio::spawn(async move {
        while let Some(Ok(m)) = stream.next().await {
            let Some(m) = inn(m) else { continue };
            if heard.send(m).await.is_err() {
                break;
            }
        }
    });
    Wire { hear, say, send }
}

pub(crate) const HELLO: Duration = Duration::from_secs(10);
