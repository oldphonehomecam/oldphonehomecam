//! Pieces on their way to the home computer, and what stays on the camera.

use domain::Piece;
use tungstenite::{Message, WebSocket};

use crate::actions::shared::Shared;
use crate::adapters::socket::stream::Stream;
use crate::models::out::Out;
use crate::services::upload::Upload;

/// Send what the home computer wants: offered now, or a kept video someone is watching.
pub(super) fn send_wanted(
    sh: &Shared,
    ws: &mut WebSocket<Stream>,
    up: &mut Upload<Piece>,
    wanted: Vec<(String, Option<Piece>)>,
) -> Result<(), String> {
    for (h, offered) in wanted {
        let bytes = match offered {
            Some(p) => sh.outbox.read(&p).ok(),
            None => sh.outbox.kept(&h),
        };
        let Some(bytes) = bytes else {
            up.lost(&h);
            continue;
        };
        for f in protocol::piece_frames(&h, &bytes) {
            ws.send(Message::Binary(f.into())).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// The home computer has these: drop each, or keep its video on the camera, within the home's limits.
pub(super) fn sent(sh: &Shared, pieces: Vec<(Piece, bool)>, prune: Option<domain::CameraRetention>) {
    for (p, keep) in pieces {
        if keep {
            sh.outbox.keep(&p);
        } else {
            sh.outbox.remove(&p);
        }
    }
    if let Some(h) = prune {
        sh.outbox.prune_kept(h.gb, h.days, Out::now_ms(&sh.rec().out));
    }
    sh.outbox_ready();
}
