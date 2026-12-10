//! This device's camera key: a P-256 key pair made once, its private half not extractable,
//! kept in IndexedDB. A camera's id is derived from its public key, and the agent checks a
//! signature on every connection, so no other device can take a camera's place.

use js_sys::{Object, Promise, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CryptoKey, IdbDatabase, IdbOpenDbRequest, IdbRequest, IdbTransactionMode};

use crate::util::{self, msg, wait_any, Res};

pub struct DeviceKey {
    /// `k-` and the first 24 hex digits of the public key's SHA-256 (as the agent computes it)
    pub id: String,
    /// the raw public key, hex
    pub public: String,
    private: CryptoKey,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A promise for an IndexedDB request's result.
fn done(r: &IdbRequest) -> Promise {
    let r = r.clone();
    Promise::new(&mut |resolve, reject| {
        let r2 = r.clone();
        let ok = Closure::once_into_js(move |_: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &r2.result().unwrap_or(JsValue::UNDEFINED));
        });
        let err = Closure::once_into_js(move |_: JsValue| {
            let _ = reject.call1(&JsValue::NULL, &"IndexedDB request failed".into());
        });
        r.set_onsuccess(Some(ok.unchecked_ref()));
        r.set_onerror(Some(err.unchecked_ref()));
    })
}

async fn db() -> Res<IdbDatabase> {
    let idb = util::window().indexed_db().map_err(msg)?.ok_or("this browser has no IndexedDB")?;
    let open: IdbOpenDbRequest = idb.open_with_u32("homecam", 1).map_err(msg)?;
    let up = Closure::once_into_js(move |e: JsValue| {
        let req: IdbOpenDbRequest = util::get(&e, "target").unchecked_into();
        if let Ok(r) = req.result() {
            let _ = r.unchecked_into::<IdbDatabase>().create_object_store("keys");
        }
    });
    open.set_onupgradeneeded(Some(up.unchecked_ref()));
    Ok(wait_any(done(&open)).await?.unchecked_into())
}

fn algo() -> Object {
    let a = Object::new();
    util::set(&a, "name", "ECDSA");
    util::set(&a, "namedCurve", "P-256");
    util::set(&a, "hash", "SHA-256");
    a
}

/// This device's key, made on first use.
pub async fn device_key() -> Res<DeviceKey> {
    let subtle = util::window().crypto().map_err(msg)?.subtle();
    let db = db().await?;
    let store = |mode| db.transaction_with_str_and_mode("keys", mode).and_then(|t| t.object_store("keys")).map_err(msg);
    let mut pair = wait_any(done(&store(IdbTransactionMode::Readonly)?.get(&"camera".into()).map_err(msg)?)).await?;
    if pair.is_undefined() || pair.is_null() {
        let usages = js_sys::Array::of2(&"sign".into(), &"verify".into());
        pair = wait_any(subtle.generate_key_with_object(&algo(), false, &usages).map_err(msg)?).await?;
        wait_any(done(&store(IdbTransactionMode::Readwrite)?.put_with_key(&pair, &"camera".into()).map_err(msg)?)).await?;
    }
    let public: CryptoKey = util::get(&pair, "publicKey").unchecked_into();
    let private: CryptoKey = util::get(&pair, "privateKey").unchecked_into();
    let raw = Uint8Array::new(&wait_any(subtle.export_key("raw", &public).map_err(msg)?).await?).to_vec();
    let id = format!("k-{}", &proto::hash(&raw)[..24]);
    Ok(DeviceKey { id, public: hex(&raw), private })
}

impl DeviceKey {
    /// Sign the agent's challenge: `homecam-camera:` + nonce, ECDSA P-256 SHA-256, r||s, hex.
    pub async fn sign(&self, nonce: &str) -> Res<String> {
        let subtle = util::window().crypto().map_err(msg)?.subtle();
        let mut data = format!("homecam-camera:{nonce}").into_bytes();
        let sig = wait_any(subtle.sign_with_object_and_u8_array(&algo(), &self.private, &mut data).map_err(msg)?).await?;
        Ok(hex(&Uint8Array::new(&sig).to_vec()))
    }
}
