//! The time zones this browser knows.

use crate::adapters::{js, page};
use wasm_bindgen::JsCast;

/// The time zones this browser knows, and `now` if it isn't one of them.
pub(crate) fn zones(now: &str) -> Vec<String> {
    let intl = js::get(&page::window().into(), "Intl");
    let known = js::get(&intl, "supportedValuesOf")
        .dyn_into::<js_sys::Function>()
        .ok()
        .and_then(|f| f.call1(&intl, &"timeZone".into()).ok());
    let mut v: Vec<String> =
        known.map_or_default(|a| js_sys::Array::from(&a).iter().filter_map(|z| z.as_string()).collect());
    if !v.iter().any(|z| z == now) {
        v.insert(0, now.to_string());
    }
    v
}
