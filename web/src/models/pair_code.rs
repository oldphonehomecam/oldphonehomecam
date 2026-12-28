//! The code an old phone reads to join a home.

use protocol::answers::PairingCode;

/// The code for the old phone.
#[derive(Clone, Debug)]
pub(crate) enum Code {
    Loading,
    Ready(PairingCode),
    /// this account can't add cameras
    Forbidden,
    Failed(String),
}
