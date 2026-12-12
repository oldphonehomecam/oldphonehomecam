//! Live video fan-out: one camera's frames (binary frames, see `proto::Bin`) to any number of
//! watchers. The latest init segment is kept so a new watcher can start at the next keyframe.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tokio::sync::broadcast;

pub struct Live {
    tx: broadcast::Sender<Arc<Vec<u8>>>,
    init: Mutex<Option<Arc<Vec<u8>>>>,
    watchers: AtomicUsize,
}

impl Default for Live {
    fn default() -> Self {
        Live { tx: broadcast::channel(256).0, init: Mutex::new(None), watchers: AtomicUsize::new(0) }
    }
}

impl Live {
    /// A frame from the camera (already encoded as a binary frame).
    pub fn publish(&self, frame: Vec<u8>) {
        let is_init = proto::decode_bin(&frame).is_some_and(|(h, _)| h.init);
        let frame = Arc::new(frame);
        if is_init {
            *self.init.lock().expect("live lock") = Some(frame.clone());
        }
        let _ = self.tx.send(frame);
    }

    /// Start watching; returns true for the first watcher (the camera must start streaming).
    pub fn watch(&self) -> (Watcher, bool) {
        let first = self.watchers.fetch_add(1, Ordering::SeqCst) == 0;
        (Watcher { rx: self.tx.subscribe(), init: self.init.lock().expect("live lock").clone(), synced: false }, first)
    }

    /// Stop watching; returns true when nobody watches any more (the camera may stop).
    pub fn unwatch(&self) -> bool {
        let last = self.watchers.fetch_sub(1, Ordering::SeqCst) == 1;
        if last {
            // the camera stops; its next stream starts with a fresh init segment
            *self.init.lock().expect("live lock") = None;
        }
        last
    }
}

pub struct Watcher {
    rx: broadcast::Receiver<Arc<Vec<u8>>>,
    init: Option<Arc<Vec<u8>>>,
    synced: bool,
}

impl Watcher {
    /// The next frame to send to this watcher: the init segment first, then frames from a
    /// keyframe on. A watcher that falls behind skips to the next keyframe. `None`: camera gone.
    pub async fn next(&mut self) -> Option<Arc<Vec<u8>>> {
        if let Some(i) = self.init.take() {
            return Some(i);
        }
        loop {
            match self.rx.recv().await {
                Ok(f) => {
                    let Some((h, _)) = proto::decode_bin(&f) else { continue };
                    if h.init {
                        self.synced = false;
                        return Some(f);
                    }
                    if h.key {
                        self.synced = true;
                    }
                    if self.synced {
                        return Some(f);
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => self.synced = false,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    }
}
