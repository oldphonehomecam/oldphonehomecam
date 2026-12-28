//! Passkeys (WebAuthn): the server gives the options, the browser asks the person (fingerprint, face, PIN), and
//! the server checks the answer. Binary fields travel as base64url without padding.

use crate::actions::passkeys::browser_answer::{PasskeyError, browser_error, bytes_at, credential, text_of};
use crate::actions::passkeys::device_name::device_name;
use crate::adapters::js::{get, set};
use crate::adapters::page;
use crate::adapters::server_request::request;
use js_sys::Array;
use serde_json::json;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    AuthenticatorAssertionResponse, AuthenticatorAttestationResponse, CredentialCreationOptions,
    CredentialRequestOptions,
};

/// The server's options for the browser, binary fields decoded.
pub(crate) async fn options(url: &str) -> Result<JsValue, PasskeyError> {
    let body = request("POST", url, Some(json!({}))).await?;
    let public_key = js_sys::JSON::parse(&body).map_err(browser_error)?;
    bytes_at(&public_key, "challenge")?;
    Ok(public_key)
}

/// Log in with a passkey the browser offers; the answer is the `/api/me` body (the cookie is set).
pub(crate) async fn passkey_login() -> Result<String, PasskeyError> {
    let public_key = options("/api/login/passkey/options").await?;
    let opts = CredentialRequestOptions::new();
    set(&opts, "publicKey", public_key);
    let found = credential(page::window().navigator().credentials().get_with_options(&opts)).await?;
    let answer: AuthenticatorAssertionResponse = found.response().dyn_into().map_err(|r| browser_error(r.into()))?;
    let body = json!({
        "id": text_of(&found.raw_id()),
        "clientDataJSON": text_of(&answer.client_data_json()),
        "authenticatorData": text_of(&answer.authenticator_data()),
        "signature": text_of(&answer.signature()),
        "userHandle": answer.user_handle().as_ref().map_or_default(text_of),
    });
    Ok(request("POST", "/api/login/passkey", Some(body)).await?)
}

/// Make a passkey for the account on this device, and give it to the server.
pub(crate) async fn add_passkey() -> Result<(), PasskeyError> {
    let public_key = options("/api/passkeys/register/options").await?;
    bytes_at(&get(&public_key, "user"), "id")?;
    if let Ok(exclude) = get(&public_key, "excludeCredentials").dyn_into::<Array>() {
        for known in exclude.iter() {
            bytes_at(&known, "id")?;
        }
    }
    let opts = CredentialCreationOptions::new();
    set(&opts, "publicKey", public_key);
    let made = credential(page::window().navigator().credentials().create_with_options(&opts)).await?;
    let answer: AuthenticatorAttestationResponse = made.response().dyn_into().map_err(|r| browser_error(r.into()))?;
    let body = json!({
        "id": text_of(&made.raw_id()),
        "clientDataJSON": text_of(&answer.client_data_json()),
        "attestationObject": text_of(&answer.attestation_object()),
        "name": device_name(&page::window().navigator().user_agent().unwrap_or_default()),
    });
    request("POST", "/api/passkeys", Some(body)).await?;
    Ok(())
}
