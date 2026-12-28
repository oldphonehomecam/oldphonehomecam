//! How a camera stands with its home, and why it stopped by itself: for its screen, as JSON.

use std::fmt::{Display, Formatter, Result};

use protocol::Reason;
use serde::Serialize;

#[derive(Serialize, Clone, PartialEq, Eq, Debug, Default)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum LinkState {
    #[default]
    Connecting,
    /// the home can't be reached: it records into the device and tries again
    Away {
        detail: String,
    },
    /// the owner hasn't let it in yet
    Waiting,
    Refused {
        reason: Reason,
    },
    /// it sends to this home
    Connected {
        home: String,
    },
}

/// For the terminal of a camera without a screen.
impl Display for LinkState {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Connecting => f.write_str("connecting"),
            Self::Away { detail } => write!(f, "not connected ({detail}); recording into this device, retrying"),
            Self::Waiting => f.write_str("waiting for the owner to approve this camera (on the watch page)"),
            Self::Refused { reason } => write!(f, "the home computer refused: {reason}"),
            Self::Connected { home } => write!(f, "connected to {home}"),
        }
    }
}

#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Stopped {
    /// this camera was started again elsewhere
    Replaced,
    /// the owner removed it
    Removed,
    /// the device couldn't keep a piece
    Storage { detail: String },
    /// the video encoder gave nothing usable
    Encoder,
}
