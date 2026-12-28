//! Sends what waits in the outbox.

use crate::actions::filming::status::Status;
use crate::adapters::clock;
use crate::adapters::clock::mono;
use crate::adapters::link::Link;
use crate::adapters::outbox::waiting::{Entry, Outbox};
use leptos::prelude::*;
use recorder::upload::Upload;

/// Offer the home computer what waits in the outbox.
pub(crate) async fn offer(outbox: &Outbox, link: &Link, up: &mut Upload<Entry>, status: Status) {
    match outbox.ready().await {
        Ok((ready, total)) => {
            status.outbox.set((ready.len(), total));
            if let Some(have) = up.offer(ready, mono()) {
                let _ = link.send(&have);
            }
        }
        Err(e) => status.storage.set(Some(e)),
    }
}

/// What waits in the outbox, for the page.
pub(crate) async fn count(outbox: &Outbox, status: Status) {
    if let Ok((ready, total)) = outbox.ready().await {
        status.outbox.set((ready.len(), total));
    }
}

/// Send what the home computer wants: offered now, or a kept video someone is watching.
pub(crate) async fn send_wanted(
    outbox: &Outbox,
    link: &Link,
    up: &mut Upload<Entry>,
    wanted: Vec<(String, Option<Entry>)>,
) {
    for (h, offered) in wanted {
        let bytes = match offered {
            Some(e) => outbox.read(&e).await.ok(),
            None => outbox.kept(&h).await,
        };
        let Some(bytes) = bytes else {
            up.lost(&h);
            continue;
        };
        for f in protocol::piece_frames(&h, &bytes) {
            if link.send_bin(&f).await.is_err() {
                break;
            }
        }
    }
}

/// The home computer has these: drop each, or keep its video on the camera, within the home's limits.
pub(crate) async fn sent(
    outbox: &Outbox,
    status: Status,
    pieces: Vec<(Entry, bool)>,
    prune: Option<domain::CameraRetention>,
) {
    for (e, keep) in pieces {
        let _ = if keep {
            outbox.keep(&e).await
        } else {
            outbox.remove(&e).await
        };
        status.outbox.update(|o| {
            o.0 = o.0.saturating_sub(1);
            o.1 = o.1.saturating_sub(e.piece.size);
        });
    }
    if let Some(h) = prune {
        let _ = outbox.prune_kept(h.gb, h.days, clock::now_ms()).await;
    }
}
