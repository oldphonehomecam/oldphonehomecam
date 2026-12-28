//! A day's list of videos, by hour, and how reading it went.

use domain::Recording;

/// The day's list, as read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Load {
    Loading,
    /// no camera's list came: why
    Failed(String),
    /// not connected, and nothing kept from before
    Lost,
    Ready,
}

/// A video of the day: its record, its hour, its time ("15:02"; "15:02:10" when the camera made two
/// in that minute).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Vid {
    pub p: Recording,
    pub hour: usize,
    pub time: String,
}

/// An hour of the list, or the whole of a day with few videos (no hour).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Group {
    pub(crate) hour: Option<usize>,
    pub(crate) shown: Vec<Vid>,
    pub(crate) more: usize,
}
