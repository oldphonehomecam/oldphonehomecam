//! What a home's computers say to each other (docs/ARCHITECTURE.md, Several home computers), over
//! `/ws/computer` on the home computer's HTTPS port. The one that joined later connects to the earlier ones.
//! Pieces go both ways with the same exchange as everywhere (`Have`, `Want`, binary frames, `Ack`).

use serde::{Deserialize, Serialize};

use domain::{Disk, Ms, Piece};

pub use crate::models::not_in::NotIn;

/// The version of these messages. Computers of different ones don't talk: update both.
pub const VERSION: u32 = 3;

/// A setting, as it is since `at` (none: deleted). `key` is `k:` and its name in the store, or
/// `c:<home_id>/<camera>` with the camera's name and settings.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Change {
    pub key: String,
    pub at: Ms,
    pub value: Option<String>,
}

/// What only the computers of a home may know, kept in files and never in the pages.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
pub struct Secrets {
    /// the server this home is linked to, and its token
    pub cloud: Option<(String, String)>,
    /// the home's name and its certificate: files under the store, by relative path
    pub files: Vec<(String, String)>,
}

/// Not into any log.
impl std::fmt::Debug for Secrets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Secrets")
            .field("cloud", &self.cloud.is_some())
            .field("files", &self.files.len())
            .finish()
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "p", rename_all = "snake_case")]
pub enum ComputerMsg {
    /// the one that connects: who it is, and the hash of a number it says later ([`ComputerMsg::Proof`]):
    /// with it neither side, nor one in between, can pick the code that both show
    Hello {
        version: u32,
        home_id: String,
        key: String,
        name: String,
        commit: String,
        /// of its HTTPS page
        port: u16,
    },
    /// the other: who it is, its own number, and its signature of what was said and of its
    /// certificate (one in between would have another)
    Challenge {
        key: String,
        name: String,
        nonce: String,
        sig: String,
    },
    /// the number, and the first one's signature
    Proof {
        nonce: String,
        sig: String,
    },
    /// not one of the home's computers yet: the owner approves it by the code both show
    Waiting,
    /// and why not
    Refused {
        why: NotIn,
    },
    /// in: from here on both say the same
    In,
    /// every few seconds: how it is
    Beat {
        /// it has all it needs to be in charge
        ready: bool,
        /// it is in charge
        charge: bool,
        /// pieces it still has to send the other
        behind: u64,
        disk: Disk,
        /// its pages on the home network
        urls: Vec<String>,
        /// when each camera was last there, as the one in charge knows
        cameras: Vec<(String, Ms)>,
    },
    /// settings that changed; the first after `In` has them all
    State {
        changes: Vec<Change>,
    },
    /// from the one in charge
    Secrets(Secrets),
    /// pieces the other lacks; `sent`: those the server has already
    Have {
        pieces: Vec<Piece>,
        sent: Vec<String>,
    },
    Want {
        hashes: Vec<String>,
    },
    Ack {
        hashes: Vec<String>,
    },
    /// the server has these now
    Sent {
        hashes: Vec<String>,
    },
}

impl ComputerMsg {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("messages serialize")
    }
}

/// What the dialer signs, and what the other does: never the same words.
pub fn signed(who: &str, commit: &str, nonce: &str, certificate: &str) -> String {
    format!("computer:{who}:{commit}:{nonce}:{certificate}")
}

/// The 4 digits both computers show while the owner decides.
pub fn code(dialer_key: &str, other_key: &str, dialer_nonce: &str, other_nonce: &str) -> String {
    let h = domain::hash(format!("{dialer_key}|{other_key}|{dialer_nonce}|{other_nonce}").as_bytes());
    format!("{:04}", u32::from_str_radix(&h[..8], 16).expect("hex") % 10_000)
}
