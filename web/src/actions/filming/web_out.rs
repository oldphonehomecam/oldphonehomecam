//! Where the recording's pieces go: the outbox, one after another.

use crate::actions::filming::status::Status;
use crate::adapters::link::Link;
use crate::adapters::outbox::waiting::{Entry, Outbox};
use crate::adapters::{clock, storage};
use domain::{Ms, Piece, Recording};
use futures::StreamExt;
use futures::channel::mpsc::UnboundedSender;
use leptos::prelude::*;
use recorder::Out;
use std::rc::Rc;

/// Where an open recording is remembered, to finish it if the page dies.
pub(crate) const OPEN_KEY: &str = "hc_open";

pub(crate) enum Job {
    Put(Piece, Vec<u8>),
    Remove(Entry),
}

/// The recording's device here: the outbox writer, localStorage for the open recording, the link
/// for live video.
pub(crate) struct WebOut {
    pub(crate) jobs: UnboundedSender<Job>,
    pub(crate) link: Option<Rc<Link>>,
}

impl Out for WebOut {
    fn put(&mut self, p: &Piece, bytes: &[u8]) {
        let _ = self.jobs.unbounded_send(Job::Put(p.clone(), bytes.to_vec()));
    }

    fn remove(&mut self, p: &Piece) {
        let _ = self.jobs.unbounded_send(Job::Remove(Entry {
            piece: p.clone(),
            folder: None,
        }));
    }

    fn open(&mut self, rec: Option<&Recording>) {
        storage::local_set(
            OPEN_KEY,
            &rec.and_then(|r| serde_json::to_string(r).ok()).unwrap_or_default(),
        );
    }

    fn live(&mut self, frame: Vec<u8>) {
        if let Some(l) = &self.link {
            let _ = l.send_bin_now(&frame);
        }
    }

    fn live_backlog(&self) -> usize {
        self.link.as_ref().map_or(0, |l| l.buffered() as usize)
    }

    fn now_ms(&self) -> Ms {
        clock::now_ms()
    }
}

/// Writes outbox jobs one after another.
pub(crate) async fn writer(outbox: Outbox, mut jobs: futures::channel::mpsc::UnboundedReceiver<Job>, status: Status) {
    while let Some(j) = jobs.next().await {
        match j {
            Job::Put(p, bytes) => match outbox.put(&p, &bytes).await {
                Err(e) => status.storage.set(Some(e)),
                Ok(()) if status.storage.get_untracked().is_some() => status.storage.set(None),
                Ok(()) => {}
            },
            // may be sent already, and gone
            Job::Remove(e) => {
                let _ = outbox.remove(&e).await;
            }
        }
    }
}
