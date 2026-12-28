//! Passkeys (WebAuthn): the server gives the options, the browser asks the person (fingerprint,
//! face, PIN), and the server checks the answer. Binary fields travel as base64url without padding.

use super::auth::{self, Refusal};
use crate::locales::{fill, w};
use crate::util::{self, get, set};
use js_sys::{Array, ArrayBuffer, Uint8Array};
use serde_json::json;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AuthenticatorAssertionResponse, AuthenticatorAttestationResponse, CredentialCreationOptions, CredentialRequestOptions, DomException, PublicKeyCredential};

/// This browser can use passkeys.
pub(super) fn supported() -> bool {
    get(&util::window(), "PublicKeyCredential").is_function()
}

/// Why a passkey ceremony didn't end well.
pub(super) enum Error {
    /// the person closed the browser's prompt, or let it time out: nothing to say
    Cancelled,
    /// adding: this device already holds a passkey for this account
    Exists,
    /// the browser refused, or its answer couldn't be read (logged)
    Browser,
    /// the server refused (logged)
    Server(Refusal),
}

impl From<Refusal> for Error {
    fn from(r: Refusal) -> Self {
        Self::Server(r)
    }
}

fn browser_error(e: JsValue) -> Error {
    match e.dyn_ref::<DomException>().map(DomException::name).as_deref() {
        // a dismissed prompt and a timed-out one look the same
        Some("NotAllowedError" | "AbortError") => Error::Cancelled,
        Some("InvalidStateError") => Error::Exists,
        _ => {
            leptos::logging::log!("passkey: {}", util::msg(e));
            Error::Browser
        }
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// base64url without padding.
fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..=chunk.len() {
            out.push(B64[((n >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    out
}

/// From base64url (padding and the standard alphabet's `+/` accepted too).
fn decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.trim_end_matches('=').bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

/// `object[field]`, a base64url string, becomes the bytes the browser wants.
fn bytes_at(object: &JsValue, field: &str) -> Result<(), Error> {
    let bytes = get(object, field).as_string().and_then(|s| decode(&s)).ok_or_else(|| {
        leptos::logging::log!("passkey options: no {field}");
        Error::Browser
    })?;
    set(object, field, Uint8Array::from(bytes.as_slice()));
    Ok(())
}

fn text_of(buffer: &ArrayBuffer) -> String {
    encode(&Uint8Array::new(buffer).to_vec())
}

/// The server's options for the browser, binary fields decoded.
async fn options(url: &str) -> Result<JsValue, Error> {
    let body = auth::request("POST", url, Some(json!({}))).await?;
    let public_key = js_sys::JSON::parse(&body).map_err(browser_error)?;
    bytes_at(&public_key, "challenge")?;
    Ok(public_key)
}

async fn credential(promise: Result<js_sys::Promise, JsValue>) -> Result<PublicKeyCredential, Error> {
    let found = JsFuture::from(promise.map_err(browser_error)?).await.map_err(browser_error)?;
    if found.is_null() || found.is_undefined() {
        return Err(Error::Cancelled);
    }
    found.dyn_into().map_err(browser_error)
}

/// Log in with a passkey the browser offers; the answer is the `/api/me` body (the cookie is set).
pub(super) async fn login() -> Result<String, Error> {
    let public_key = options("/api/login/passkey/options").await?;
    let opts = CredentialRequestOptions::new();
    set(&opts, "publicKey", public_key);
    let found = credential(util::window().navigator().credentials().get_with_options(&opts)).await?;
    let answer: AuthenticatorAssertionResponse = found.response().dyn_into().map_err(|r| browser_error(r.into()))?;
    let body = json!({
        "id": text_of(&found.raw_id()),
        "clientDataJSON": text_of(&answer.client_data_json()),
        "authenticatorData": text_of(&answer.authenticator_data()),
        "signature": text_of(&answer.signature()),
        "userHandle": answer.user_handle().as_ref().map_or_default(text_of),
    });
    Ok(auth::request("POST", "/api/login/passkey", Some(body)).await?)
}

/// Make a passkey for the account on this device, and give it to the server.
pub(super) async fn add() -> Result<(), Error> {
    let public_key = options("/api/passkeys/register/options").await?;
    bytes_at(&get(&public_key, "user"), "id")?;
    if let Ok(exclude) = get(&public_key, "excludeCredentials").dyn_into::<Array>() {
        for known in exclude.iter() {
            bytes_at(&known, "id")?;
        }
    }
    let opts = CredentialCreationOptions::new();
    set(&opts, "publicKey", public_key);
    let made = credential(util::window().navigator().credentials().create_with_options(&opts)).await?;
    let answer: AuthenticatorAttestationResponse = made.response().dyn_into().map_err(|r| browser_error(r.into()))?;
    let body = json!({
        "id": text_of(&made.raw_id()),
        "clientDataJSON": text_of(&answer.client_data_json()),
        "attestationObject": text_of(&answer.attestation_object()),
        "name": device_name(&util::window().navigator().user_agent().unwrap_or_default()),
    });
    auth::request("POST", "/api/passkeys", Some(body)).await?;
    Ok(())
}

/// A short name for a passkey made here, from the browser: "Chrome on Android".
fn device_name(ua: &str) -> String {
    // the order matters: Edge and Opera say "Chrome" too, and Chrome says "Safari"
    let browser = [
        ("Edg", "Edge"),
        ("OPR/", "Opera"),
        ("SamsungBrowser/", "Samsung Internet"),
        ("Firefox/", "Firefox"),
        ("FxiOS/", "Firefox"),
        ("CriOS/", "Chrome"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ]
    .into_iter()
    .find_map(|(mark, name)| ua.contains(mark).then_some(name));
    // and Android says "Linux"
    let system = [("Android", "Android"), ("iPhone", "iPhone"), ("iPad", "iPad"), ("Windows", "Windows"), ("Macintosh", "Mac"), ("CrOS", "ChromeOS"), ("Linux", "Linux")]
        .into_iter()
        .find_map(|(mark, name)| ua.contains(mark).then_some(name));
    match (browser, system) {
        (Some(b), Some(s)) => fill(w().auth.passkey_device_name, &[("browser", &b), ("system", &s)]),
        (Some(one), None) | (None, Some(one)) => one.into(),
        (None, None) => w().auth.passkey_default_name.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::{decode, device_name, encode};

    #[test]
    fn base64url_both_ways() {
        for (bytes, text) in [(&b""[..], ""), (b"f", "Zg"), (b"fo", "Zm8"), (b"foo", "Zm9v"), (b"foob", "Zm9vYg"), (&[0xfb, 0xff, 0xfe][..], "-__-")] {
            assert_eq!(encode(bytes), text);
            assert_eq!(decode(text).as_deref(), Some(bytes));
        }
        assert_eq!(decode("Zm8=").as_deref(), Some(&b"fo"[..]));
        assert_eq!(decode("+//+").as_deref(), Some(&[0xfb, 0xff, 0xfe][..]));
        assert_eq!(decode("Zm 8"), None);
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&all)), Some(all));
    }

    #[test]
    fn names_the_browser_and_system() {
        let android = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36";
        assert_eq!(device_name(android), "Chrome on Android");
        let mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15";
        assert_eq!(device_name(mac), "Safari on Mac");
        let edge = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36 Edg/131.0";
        assert_eq!(device_name(edge), "Edge on Windows");
        assert_eq!(device_name("curl/8"), "Passkey");
    }
}
