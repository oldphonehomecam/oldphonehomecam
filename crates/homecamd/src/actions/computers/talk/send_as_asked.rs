//! The pieces the other computer asked for, sent one after the other.

use std::sync::Arc;

use shared::send_pieces;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;

/// Whom to tell which pieces it asked for, and who says which of them are gone here. The task runs until
/// it's stopped.
pub(crate) fn send_as_asked(
    computer: &Arc<ThisComputer>,
    send: mpsc::Sender<Out>,
) -> (
    mpsc::UnboundedSender<Vec<String>>,
    mpsc::UnboundedReceiver<String>,
    JoinHandle<()>,
) {
    let (fetch, mut wanted) = mpsc::unbounded_channel::<Vec<String>>();
    let (lost, gone) = mpsc::unbounded_channel::<String>();
    let a = computer.clone();
    let fetcher = tokio::spawn(async move {
        while let Some(hashes) = wanted.recv().await {
            for h in hashes {
                match send_pieces::stream_piece(&a.store, &h, send.clone(), Out::Binary).await {
                    Ok(true) => {}
                    // listed, but its file is gone: nothing to send, now or later
                    _ => {
                        let _ = lost.send(h);
                    }
                }
            }
        }
    });
    (fetch, gone, fetcher)
}
