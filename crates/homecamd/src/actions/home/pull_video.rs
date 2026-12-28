//! Videos kept on their camera, fetched while someone watches.

use bytes::Bytes;
use protocol::{Msg, Reason};
use shared::send_pieces;

use crate::actions::state::online::Waiter;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::cloud::connect::LinkOut;
use crate::adapters::http::connection::Out;

impl ThisComputer {
    /// Someone wants a video held on its camera: ask the camera, and pass its frames to them.
    pub(crate) async fn pull(&self, hash: &str, who: Waiter) -> Result<(), Reason> {
        let piece = self.store().pieces().get(hash).map_err(Reason::failed)?;
        let Some(p) = piece.filter(|p| p.held) else {
            return Err(Reason::VideoGone);
        };
        let tx = self.online.sender(&p.camera);
        let Some(tx) = tx else {
            return Err(Reason::VideoOnCamera);
        };
        self.online
            .pulls
            .lock()
            .expect("pulls lock")
            .entry(hash.to_string())
            .or_default()
            .push(who);
        tx.send(Out::Text(
            Msg::Want {
                hashes: vec![hash.to_string()],
            }
            .to_json(),
        ))
        .await
        .map_err(|_| Reason::VideoOnCamera)
    }

    /// A frame from a camera: true if it was a pulled video's (passed on, not stored).
    pub(crate) async fn pulled_frame(&self, h: &protocol::Bin, len: usize, frame: &Bytes) -> bool {
        let Some(waiters) = send_pieces::pull_waiters(&self.online.pulls, h, len) else {
            return false;
        };
        for w in waiters {
            match w {
                Waiter::Viewer(tx) => {
                    let _ = tx.send(Out::Binary(frame.clone())).await;
                }
                Waiter::Server(tx) => {
                    let _ = tx.send(LinkOut::Bin(frame.clone())).await;
                }
            }
        }
        true
    }
}
