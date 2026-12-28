//! Requests, matched to their replies and pieces.

use crate::adapters::store::client::Client;
use crate::models::failure::Failure;
use crate::models::res::Res;
use futures::channel::oneshot;
use protocol::{Msg, Reason};

impl Client {
    pub(crate) fn binary(&self, b: &[u8]) {
        let Some((h, payload)) = protocol::decode_bin(b) else {
            return;
        };
        if let Some(rest) = h.id.strip_prefix("live/") {
            if let Some(f) = self.live.borrow_mut().get_mut(rest) {
                f(&h, payload);
            }
            return;
        }
        let done = self.asm.borrow_mut().push(&h, payload);
        if let Ok(Some((hash, bytes))) = done {
            if domain::hash(&bytes) != hash {
                return; // damaged: the waiter times out
            }
            for tx in self.pieces.borrow_mut().remove(&hash).unwrap_or_default() {
                let _ = tx.send(bytes.clone());
            }
        }
    }

    pub(crate) fn id(&self) -> u32 {
        let id = self.next.get();
        self.next.set(id + 1);
        id
    }

    /// Send a request; its reply comes on what this returns.
    pub(crate) fn ask(&self, m: impl FnOnce(u32) -> Msg) -> Res<oneshot::Receiver<Msg>> {
        if self.closed.get() {
            return Err(Failure::Unreachable);
        }
        let id = self.id();
        let (tx, rx) = oneshot::channel();
        self.replies.borrow_mut().insert(id, tx);
        self.link.send(&m(id))?;
        Ok(rx)
    }

    pub(crate) async fn answer(rx: oneshot::Receiver<Msg>) -> Res<serde_json::Value> {
        match rx.await {
            Ok(Msg::Reply { ok: true, data, .. }) => Ok(data),
            Ok(Msg::Reply { error, .. }) => Err(Failure::Refused(error.unwrap_or(Reason::Unknown))),
            _ => Err(Failure::Unreachable),
        }
    }

    pub(crate) async fn request(&self, m: impl FnOnce(u32) -> Msg) -> Res<serde_json::Value> {
        Self::answer(self.ask(m)?).await
    }
}
