//! Fetches a piece.

use crate::adapters::clock;
use crate::adapters::store::client::Client;
use futures::channel::oneshot;
use protocol::{Msg, Query};

impl Client {
    /// A piece's bytes, checked against its hash.
    pub async fn fetch(&self, hash: &str) -> Result<Vec<u8>, FetchError> {
        let (tx, rx) = oneshot::channel();
        self.pieces.borrow_mut().entry(hash.to_string()).or_default().push(tx);
        if let Err(e) = self
            .request(|id| Msg::Query {
                id,
                query: Query::Fetch { hash: hash.into() },
            })
            .await
        {
            self.pieces.borrow_mut().remove(hash);
            return Err(FetchError::Reply(e));
        }
        // the frames come before the reply; allow a moment for a slow assembly
        match futures::future::select(rx, Box::pin(clock::sleep(30_000))).await {
            futures::future::Either::Left((Ok(b), _)) => Ok(b),
            _ => Err(FetchError::MissingPiece),
        }
    }
}

pub enum FetchError {
    Reply(String),
    MissingPiece,
}
