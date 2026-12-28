//! The computers of a home: what all of them know of each, how it said it is, and how it stands among
//! the others.

use domain::{Disk, Ms};
use serde::{Deserialize, Serialize};

pub(crate) const RECORD: &str = "computer:";

/// A computer of the home, as all of them have it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub(crate) struct Computer {
    pub(crate) key: String,
    pub(crate) name: String,
    /// UTC ms
    pub(crate) joined: Ms,
    /// where it answers, `<ip>:<port>`
    pub(crate) at: String,
    /// SHA-256 of its certificate, as it says itself: the home's cameras send only to these
    #[serde(default)]
    pub(crate) certificate: String,
}

/// How a computer said it is.
#[derive(Clone, Default)]
pub(crate) struct Beat {
    pub(crate) ready: bool,
    pub(crate) charge: bool,
    pub(crate) behind: u64,
    pub(crate) disk: Disk,
    pub(crate) urls: Vec<String>,
}

/// A computer, to say who is in charge: the main one first, then by when they joined.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Standing {
    pub rank: (bool, Ms, String),
    pub ready: bool,
    pub charge: bool,
}
