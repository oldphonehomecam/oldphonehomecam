//! What the camera and its link share.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};

use domain::Piece;

use crate::adapters::device::NativeOut;
use crate::adapters::files::key::DeviceKey;
use crate::adapters::files::outbox::Outbox;
use crate::adapters::speaker::Heard;
use crate::models::link_state::LinkState;
use crate::services::recording::state::Rec;

/// What the camera and its link share.
pub(crate) struct Shared {
    pub(crate) rec: Mutex<Rec<NativeOut>>,
    pub(crate) outbox: Arc<Outbox>,
    pub(crate) key: DeviceKey,
    pub(crate) computer: Mutex<String>,
    pub(crate) name: String,
    pub(crate) dir: PathBuf,
    pub(crate) stop: AtomicBool,
    /// no connection has said hello yet since a person started the camera
    pub(super) fresh: AtomicBool,
    /// how it stands with the home, and the outbox (pieces, bytes)
    pub(super) link: Mutex<(LinkState, usize, u64)>,
    /// what it sends its home is encrypted (or never leaves this machine)
    pub(super) encrypted: AtomicBool,
    /// what the owner says, on its way to the speaker
    pub(crate) voice: Heard,
}

impl Shared {
    pub(crate) fn rec(&self) -> MutexGuard<'_, Rec<NativeOut>> {
        self.rec.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn set_link(&self, state: LinkState) {
        self.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner).0 = state;
    }

    /// The outbox's ready pieces, counted for the status line.
    pub(super) fn outbox_ready(&self) -> Vec<Piece> {
        let (ready, total) = self.outbox.ready();
        let mut l = self.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        (l.1, l.2) = (ready.len(), total);
        ready
    }
}
