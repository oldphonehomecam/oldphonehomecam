//! What the camera page can say about this device.

use crate::models::filming::{NoCamera, Why};

/// What the preview shows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Preview {
    Opening,
    Showing,
    No(NoCamera),
}

/// Why the camera is off, said in the band.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum OffNote {
    /// the person stopped it
    Stopped,
    /// it stopped by itself
    Failed(Why),
    /// the cloud doesn't take it: it was removed (`was`), or never in
    NotIn { was: bool },
}

/// What the camera does, for the band.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Does {
    On,
    Recording,
    Nothing,
}

/// Why there is no home to record for yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Lacks {
    Searching,
    Login,
    /// several, and none is known to be here
    Pick,
    /// the address names a home of somebody else
    Foreign,
    NoHome,
    /// at home, but the home computer names no home
    NotFound,
    /// nobody answers: the strip says so
    Down,
}
