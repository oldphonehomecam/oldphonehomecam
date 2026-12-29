//! The browser asks the person for a passkey (fingerprint, face, PIN): to log in, or to make one.

use crate::adapters::js::set;
use crate::adapters::page;
use crate::adapters::passkey::options::{Options, Thrown};
use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AuthenticatorAssertionResponse, AuthenticatorAttestationResponse, CredentialCreationOptions,
    CredentialRequestOptions, PublicKeyCredential,
};

/// A passkey's answer to log in.
pub(crate) struct Assertion {
    pub(crate) raw_id: Vec<u8>,
    pub(crate) client_data_json: Vec<u8>,
    pub(crate) authenticator_data: Vec<u8>,
    pub(crate) signature: Vec<u8>,
    pub(crate) user_handle: Option<Vec<u8>>,
}

/// A passkey just made.
pub(crate) struct NewPasskey {
    pub(crate) raw_id: Vec<u8>,
    pub(crate) client_data_json: Vec<u8>,
    pub(crate) attestation_object: Vec<u8>,
}

/// Log in with a passkey the browser offers; none if the person gave none.
pub(crate) async fn sign_in(public_key: Options) -> Result<Option<Assertion>, Thrown> {
    let opts = CredentialRequestOptions::new();
    set(&opts, "publicKey", public_key.0);
    let Some(found) = credential(page::window().navigator().credentials().get_with_options(&opts)).await? else {
        return Ok(None);
    };
    let answer: AuthenticatorAssertionResponse = found.response().dyn_into().map_err(|r| Thrown(r.into()))?;
    Ok(Some(Assertion {
        raw_id: bytes(&found.raw_id()),
        client_data_json: bytes(&answer.client_data_json()),
        authenticator_data: bytes(&answer.authenticator_data()),
        signature: bytes(&answer.signature()),
        user_handle: answer.user_handle().as_ref().map(bytes),
    }))
}

/// Make a passkey on this device; none if the person made none.
pub(crate) async fn make(public_key: Options) -> Result<Option<NewPasskey>, Thrown> {
    let opts = CredentialCreationOptions::new();
    set(&opts, "publicKey", public_key.0);
    let Some(made) = credential(page::window().navigator().credentials().create_with_options(&opts)).await? else {
        return Ok(None);
    };
    let answer: AuthenticatorAttestationResponse = made.response().dyn_into().map_err(|r| Thrown(r.into()))?;
    Ok(Some(NewPasskey {
        raw_id: bytes(&made.raw_id()),
        client_data_json: bytes(&answer.client_data_json()),
        attestation_object: bytes(&answer.attestation_object()),
    }))
}

/// What this browser says it is.
pub(crate) fn user_agent() -> String {
    page::window().navigator().user_agent().unwrap_or_default()
}

async fn credential(
    promise: Result<js_sys::Promise, wasm_bindgen::JsValue>,
) -> Result<Option<PublicKeyCredential>, Thrown> {
    let found = JsFuture::from(promise.map_err(Thrown)?).await.map_err(Thrown)?;
    if found.is_null() || found.is_undefined() {
        return Ok(None);
    }
    found.dyn_into().map(Some).map_err(Thrown)
}

fn bytes(buffer: &ArrayBuffer) -> Vec<u8> {
    Uint8Array::new(buffer).to_vec()
}
