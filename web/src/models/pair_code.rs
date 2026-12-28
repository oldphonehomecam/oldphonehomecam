//! The code an old phone reads to join a home.

use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct QrPair {
    #[serde(default)]
    pub(crate) expires_at: u64,
    pub(crate) qr_size: usize,
    pub(crate) qr_rows: Vec<String>,
}

/// The code for the old phone.
#[derive(Clone, Debug)]
pub(crate) enum Code {
    Loading,
    Ready(QrPair),
    /// this account can't add cameras
    Forbidden,
    Failed(String),
}
