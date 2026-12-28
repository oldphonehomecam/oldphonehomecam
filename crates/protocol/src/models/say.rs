//! What the owner says to a camera, and its answer.

use crate::models::reason::Reason;
use serde::{Deserialize, Serialize};

/// Play this (see [`voice`](crate::models::voice)), at `volume` percent.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Say {
    pub id: u32,
    pub sound: String,
    pub volume: u8,
}

/// `Say` `id` started to play, or why it can't.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Said {
    pub id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<Reason>,
}
