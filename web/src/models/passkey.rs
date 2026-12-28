//! A passkey of the account.

/// A passkey of the account, as `GET /api/passkeys` lists it (times in unix seconds).
#[derive(Clone, serde::Deserialize)]
pub(crate) struct Passkey {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) created_at: i64,
    pub(crate) last_used_at: Option<i64>,
}
