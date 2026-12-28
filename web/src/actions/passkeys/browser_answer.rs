//! What the browser answers about a passkey, and how it can end.

use crate::adapters::js::{get, set};
use crate::adapters::{js, page};
use crate::models::failure::Failure;
use crate::services::base64url::{decode, encode};
use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{DomException, PublicKeyCredential};

/// This browser can use passkeys.
pub(crate) fn can_use_passkeys() -> bool {
    get(&page::window(), "PublicKeyCredential").is_function()
}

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

pub(crate) fn browser_error(e: JsValue) -> PasskeyError {
    match e.dyn_ref::<DomException>().map(DomException::name).as_deref() {
        // a dismissed prompt and a timed-out one look the same
        Some("NotAllowedError" | "AbortError") => PasskeyError::Cancelled,
        Some("InvalidStateError") => PasskeyError::Exists,
        _ => {
            leptos::logging::log!("passkey: {:?}", js::failure(e));
            PasskeyError::Browser
        }
    }
}

/// `object[field]`, a base64url string, becomes the bytes the browser wants.
pub(crate) fn bytes_at(object: &JsValue, field: &str) -> Result<(), PasskeyError> {
    let bytes = get(object, field).as_string().and_then(|s| decode(&s)).ok_or_else(|| {
        leptos::logging::log!("passkey options: no {field}");
        PasskeyError::Browser
    })?;
    set(object, field, Uint8Array::from(bytes.as_slice()));
    Ok(())
}

pub(crate) fn text_of(buffer: &ArrayBuffer) -> String {
    encode(&Uint8Array::new(buffer).to_vec())
}

pub(crate) async fn credential(promise: Result<js_sys::Promise, JsValue>) -> Result<PublicKeyCredential, PasskeyError> {
    let found = JsFuture::from(promise.map_err(browser_error)?)
        .await
        .map_err(browser_error)?;
    if found.is_null() || found.is_undefined() {
        return Err(PasskeyError::Cancelled);
    }
    found.dyn_into().map_err(browser_error)
}
