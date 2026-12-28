//! What the cloud answers about an account.

use serde::{Deserialize, Serialize};

/// `PUT /api/me/clock`, both ways.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Clock {
    pub hour12: bool,
}

/// The account's other logins that a change ended (each counts, not each device).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct LoginsEnded {
    pub logged_out: usize,
}

/// `DELETE /api/me`.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct AccountDeleted {
    /// it had a subscription, which the person still has to cancel
    pub subscribed: bool,
}

/// `GET /api/passkeys` (times in unix seconds).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Passkey {
    pub id: String,
    pub name: String,
    pub created_at: u64,
    pub last_used_at: Option<u64>,
}
