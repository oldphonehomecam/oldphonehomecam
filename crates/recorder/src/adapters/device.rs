//! The recording's device on Android and Linux.

use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use domain::{Ms, Piece, Recording};

use crate::adapters::files::outbox::Outbox;
use crate::models::link_state::Stopped;
use crate::models::out::Out;

/// Live frames waiting for the link, and how many bytes they are.
#[derive(Clone)]
pub(crate) struct LiveTx {
    pub tx: Sender<Vec<u8>>,
    pub queued: Arc<AtomicUsize>,
}

/// The recording's device on Android and Linux: the outbox in files, the open recording in a file,
/// live frames to the link's thread.
pub(crate) struct NativeOut {
    pub(crate) outbox: Arc<Outbox>,
    pub(crate) open_file: PathBuf,
    pub live: Option<LiveTx>,
    /// why it stopped by itself, or stops now
    pub failed: Option<Stopped>,
}

impl Out for NativeOut {
    fn put(&mut self, p: &Piece, bytes: &[u8]) {
        if let Err(e) = self.outbox.put(p, bytes) {
            self.failed = Some(Stopped::Storage { detail: e });
        }
    }

    fn remove(&mut self, p: &Piece) {
        self.outbox.remove(p);
    }

    fn open(&mut self, rec: Option<&Recording>) {
        let _ = match rec {
            Some(r) => std::fs::write(&self.open_file, serde_json::to_vec(r).unwrap_or_default()),
            None => std::fs::remove_file(&self.open_file),
        };
    }

    fn live(&mut self, frame: Vec<u8>) {
        if let Some(l) = &self.live {
            l.queued.fetch_add(frame.len(), Ordering::Relaxed);
            let _ = l.tx.send(frame);
        }
    }

    fn live_backlog(&self) -> usize {
        self.live.as_ref().map_or(0, |l| l.queued.load(Ordering::Relaxed))
    }

    fn now_ms(&self) -> Ms {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as Ms)
    }
}
