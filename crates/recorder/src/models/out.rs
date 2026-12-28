//! What a recording needs from its device, and the pictures it asks of it.

use domain::{Ms, Piece, Recording};

/// What the recording needs from its device.
pub trait Out {
    /// Keep a piece until the home computer has it.
    fn put(&mut self, p: &Piece, bytes: &[u8]);
    /// Drop a piece (a chunk past its video's end; it may be sent already).
    fn remove(&mut self, p: &Piece);
    /// Remember the open recording (`None`: none), to finish it after a crash ([`Rec::recover`](crate::Rec::recover)).
    fn open(&mut self, rec: Option<&Recording>);
    /// A live frame for viewers.
    fn live(&mut self, frame: Vec<u8>);
    /// Bytes of live video still waiting to go out.
    fn live_backlog(&self) -> usize;
    /// UTC now, ms.
    fn now_ms(&self) -> Ms;
}

/// A JPEG the recording wants of the frame it was just given: the peak of a recording (best
/// quality) or a still between recordings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    pub id: u64,
    pub still: bool,
}
