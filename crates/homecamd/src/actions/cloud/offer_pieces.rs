//! The pieces that go to the server.

use std::time::{Duration, Instant};

use protocol::Msg;
use shared::send_pieces;

use crate::actions::cloud::link::Link;
use crate::actions::state::this_computer::Waiter;
use crate::adapters::cloud::connect::LinkOut;

impl Link<'_> {
    /// The server wants these pieces: from the store, or pulled from the camera that holds them.
    pub(crate) async fn send_pieces(&mut self, hashes: Vec<String>) {
        self.progress = Instant::now();
        for h in hashes {
            match send_pieces::stream_piece(&self.computer.store, &h, self.tx.clone(), LinkOut::Bin).await {
                Ok(true) => {}
                // held on a camera: someone watching through the server
                Ok(false) if self.computer.pull(&h, Waiter::Server(self.tx.clone())).await.is_ok() => {}
                _ => {
                    self.inflight.remove(&h);
                }
            }
        }
    }

    /// Offer the next pieces the server lacks (at most 20 in flight); false once the link is gone.
    pub(crate) async fn offer(&mut self) -> bool {
        if !self.inflight.is_empty() && self.progress.elapsed() > Duration::from_secs(60) {
            self.inflight.clear(); // the server never answered: offer again
        }
        if self.inflight.len() >= 20 {
            return true;
        }
        let computer = self.computer;
        let retention = computer.retention();
        let (todo, cameras) = {
            let st = computer.store.lock().expect("store lock");
            (
                st.unforwarded(200).unwrap_or_default(),
                st.cameras(&computer.home_id).unwrap_or_default(),
            )
        };
        // video not kept on the server goes there as an entry only (held): watching it from
        // outside pulls it from here through the server, which keeps nothing
        let in_cloud = |p: &domain::Piece| {
            !p.kind.is_video()
                || cameras
                    .iter()
                    .find(|c| c.id == p.camera)
                    .is_none_or(|c| retention.places_for(&c.settings).cloud)
        };
        let pieces: Vec<_> = todo
            .into_iter()
            .filter(|p| !self.inflight.contains(&p.hash))
            .take(40)
            .map(|p| {
                if in_cloud(&p) {
                    p
                } else {
                    domain::Piece { held: true, ..p }
                }
            })
            .collect();
        if pieces.is_empty() {
            return true;
        }
        self.progress = Instant::now();
        self.inflight.extend(pieces.iter().map(|p| p.hash.clone()));
        self.tx
            .send(LinkOut::Text(Msg::Have { pieces }.to_json()))
            .await
            .is_ok()
    }
}
