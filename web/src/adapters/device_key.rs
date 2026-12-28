//! This device's camera key: a P-256 key pair made once, its private half not extractable, kept in `IndexedDB`.
//! A camera's id is derived from its public key, and the home computer checks a signature on every connection,
//! so no other device can take a camera's place.

use crate::adapters::js::{failure, wait_any};
use crate::adapters::key_database::{db, done};
use crate::adapters::{js, page};
use crate::models::res::Res;
use domain::hex;
use js_sys::{Object, Uint8Array};
use wasm_bindgen::JsCast;
use web_sys::{CryptoKey, IdbTransactionMode};

pub struct DeviceKey {
    /// `k-` and the first 24 hex digits of the public key's SHA-256 (as the home computer computes it)
    pub id: String,
    /// the raw public key, hex
    pub public: String,
    pub(crate) private: CryptoKey,
}

pub(crate) fn algo() -> Object {
    let a = Object::new();
    js::set(&a, "name", "ECDSA");
    js::set(&a, "namedCurve", "P-256");
    js::set(&a, "hash", "SHA-256");
    a
}

/// This device's key, made on first use.
pub async fn device_key() -> Res<DeviceKey> {
    let subtle = page::window().crypto().map_err(failure)?.subtle();
    let db = db().await?;
    let store = |mode| {
        db.transaction_with_str_and_mode("keys", mode)
            .and_then(|t| t.object_store("keys"))
            .map_err(failure)
    };
    let mut pair = wait_any(done(
        &store(IdbTransactionMode::Readonly)?
            .get(&"camera".into())
            .map_err(failure)?,
    ))
    .await?;
    if pair.is_undefined() || pair.is_null() {
        let usages = js_sys::Array::of2(&"sign".into(), &"verify".into());
        pair = wait_any(
            subtle
                .generate_key_with_object(&algo(), false, &usages)
                .map_err(failure)?,
        )
        .await?;
        wait_any(done(
            &store(IdbTransactionMode::Readwrite)?
                .put_with_key(&pair, &"camera".into())
                .map_err(failure)?,
        ))
        .await?;
    }
    let public: CryptoKey = js::get(&pair, "publicKey").unchecked_into();
    let private: CryptoKey = js::get(&pair, "privateKey").unchecked_into();
    let raw = Uint8Array::new(&wait_any(subtle.export_key("raw", &public).map_err(failure)?).await?).to_vec();
    let id = format!("k-{}", &domain::hash(&raw)[..24]);
    Ok(DeviceKey {
        id,
        public: hex(&raw),
        private,
    })
}

impl DeviceKey {
    /// Sign the home computer's challenge: `homecam-camera:` + nonce, ECDSA P-256 SHA-256, r||s, hex.
    pub async fn sign(&self, nonce: &str) -> Res<String> {
        let subtle = page::window().crypto().map_err(failure)?.subtle();
        let data = format!("homecam-camera:{nonce}").into_bytes();
        let sig = wait_any(
            subtle
                .sign_with_object_and_u8_array(&algo(), &self.private, &data)
                .map_err(failure)?,
        )
        .await?;
        Ok(hex(&Uint8Array::new(&sig).to_vec()))
    }
}
