//! Passkeys (WebAuthn): the server gives the options, the browser asks the person (fingerprint, face, PIN), and
//! the server checks the answer. Binary fields travel as base64url without padding.

use crate::actions::passkeys::browser_answer::{PasskeyError, browser_error, bytes_at};
use crate::actions::passkeys::device_name::device_name;
use crate::adapters::http;
use crate::adapters::passkey::ceremony::{make, sign_in, user_agent};
use crate::adapters::passkey::options::Options;
use crate::services::base64url::encode;
use protocol::answers::Me;
use serde_json::json;

/// The server's options for the browser, binary fields decoded.
pub(crate) async fn options(url: &str) -> Result<Options, PasskeyError> {
    let body = http::ask("POST", url, Some(json!({}))).await?;
    let public_key = Options::parse(&body).map_err(browser_error)?;
    bytes_at(&public_key, "challenge")?;
    Ok(public_key)
}

/// Log in with a passkey the browser offers (the cookie is set).
pub(crate) async fn passkey_login() -> Result<Me, PasskeyError> {
    let public_key = options("/api/login/passkey/options").await?;
    let found = sign_in(public_key)
        .await
        .map_err(browser_error)?
        .ok_or(PasskeyError::Cancelled)?;
    let body = json!({
        "id": encode(&found.raw_id),
        "clientDataJSON": encode(&found.client_data_json),
        "authenticatorData": encode(&found.authenticator_data),
        "signature": encode(&found.signature),
        "userHandle": found.user_handle.as_deref().map_or_default(encode),
    });
    Ok(http::read("POST", "/api/login/passkey", Some(body)).await?)
}

/// Make a passkey for the account on this device, and give it to the server.
pub(crate) async fn add_passkey() -> Result<(), PasskeyError> {
    let public_key = options("/api/passkeys/register/options").await?;
    bytes_at(&public_key.part("user"), "id")?;
    for known in public_key.list("excludeCredentials") {
        bytes_at(&known, "id")?;
    }
    let made = make(public_key)
        .await
        .map_err(browser_error)?
        .ok_or(PasskeyError::Cancelled)?;
    let body = json!({
        "id": encode(&made.raw_id),
        "clientDataJSON": encode(&made.client_data_json),
        "attestationObject": encode(&made.attestation_object),
        "name": device_name(&user_agent()),
    });
    http::ask("POST", "/api/passkeys", Some(body)).await?;
    Ok(())
}
