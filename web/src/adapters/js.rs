//! JavaScript values: their fields, calls and promises.

use crate::models::failure::Failure;
use crate::models::res::Res;
use js_sys::{Promise, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// A JS event callback kept alive by its owner.
pub type Handler = Closure<dyn FnMut(JsValue)>;

/// What a JS exception means.
#[allow(
    clippy::needless_pass_by_value,
    reason = "used as map_err(failure), which passes the error by value"
)]
pub fn failure(e: JsValue) -> Failure {
    match get(&e, "name").as_string().as_deref() {
        Some("AbortError") => Failure::Cancelled,
        Some("QuotaExceededError") => Failure::NoRoom,
        _ => Failure::Browser(
            get(&e, "message")
                .as_string()
                .or_else(|| e.as_string())
                .unwrap_or_else(|| format!("{e:?}")),
        ),
    }
}

/// Await a promise (of any declared type) and cast its value.
pub async fn wait<T: JsCast>(p: impl JsCast) -> Res<T> {
    wait_any(p)
        .await?
        .dyn_into::<T>()
        .map_err(|v| Failure::Browser(format!("unexpected value {v:?}")))
}

pub async fn wait_any(p: impl JsCast) -> Res<JsValue> {
    JsFuture::from(p.unchecked_into::<Promise>()).await.map_err(failure)
}

pub fn get(o: &JsValue, key: &str) -> JsValue {
    Reflect::get(o, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

pub fn set(o: &JsValue, key: &str, v: impl Into<JsValue>) {
    let _ = Reflect::set(o, &JsValue::from_str(key), &v.into());
}

pub fn bytes(buf: &JsValue) -> Vec<u8> {
    js_sys::Uint8Array::new(buf).to_vec()
}

/// Call `o.name(arg)` if `o` has such a method; false if it hasn't, or it threw.
pub fn call(o: &JsValue, name: &str, arg: &JsValue) -> bool {
    get(o, name)
        .dyn_into::<js_sys::Function>()
        .is_ok_and(|f| f.call1(o, arg).is_ok())
}

/// Run `f` on the page's own task queue (the browser's microtasks).
pub fn spawn(f: impl Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(f);
}
