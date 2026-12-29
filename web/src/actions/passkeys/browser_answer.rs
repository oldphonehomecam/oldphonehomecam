//! What the browser answers about a passkey, and how it can end.

use crate::adapters::passkey::options::{Options, Thrown};
use crate::models::failure::Failure;
use crate::services::base64url::decode;

/// Why a passkey ceremony didn't end well.
pub(crate) enum PasskeyError {
    /// the person closed the browser's prompt, or let it time out: nothing to say
    Cancelled,
    /// adding: this device already holds a passkey for this account
    Exists,
    /// the browser refused, or its answer couldn't be read (logged)
    Browser,
    /// the server refused (logged)
    Server(Failure),
}

impl From<Failure> for PasskeyError {
    fn from(failure: Failure) -> Self {
        Self::Server(failure)
    }
}

pub(crate) fn browser_error(e: Thrown) -> PasskeyError {
    match e.dom_name().as_deref() {
        // a dismissed prompt and a timed-out one look the same
        Some("NotAllowedError" | "AbortError") => PasskeyError::Cancelled,
        Some("InvalidStateError") => PasskeyError::Exists,
        _ => {
            leptos::logging::log!("passkey: {:?}", e.failure());
            PasskeyError::Browser
        }
    }
}

/// `object[field]`, a base64url string, becomes the bytes the browser wants.
pub(crate) fn bytes_at(object: &Options, field: &str) -> Result<(), PasskeyError> {
    let bytes = object.text(field).and_then(|s| decode(&s)).ok_or_else(|| {
        leptos::logging::log!("passkey options: no {field}");
        PasskeyError::Browser
    })?;
    object.set_bytes(field, bytes.as_slice());
    Ok(())
}
