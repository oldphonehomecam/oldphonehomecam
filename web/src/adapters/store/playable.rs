//! What this browser can play.

use crate::adapters::{js, page};
use wasm_bindgen::JsCast;

/// Codec families this browser can play (MSE).
pub fn playable() -> Vec<String> {
    let w = page::window();
    let ms = ["ManagedMediaSource", "MediaSource"]
        .iter()
        .map(|n| js::get(&w, n))
        .find(|c| !c.is_undefined());
    let Some(ms) = ms else { return vec![] };
    let check = js_sys::Reflect::get(&ms, &"isTypeSupported".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    let Some(check) = check else { return vec![] };
    [
        ("avc1", "avc1.640028"),
        ("vp09", "vp09.00.40.08"),
        ("av01", "av01.0.08M.08"),
    ]
    .iter()
    .filter(|(_, c)| {
        check
            .call1(&ms, &format!("video/mp4; codecs=\"{c}\"").into())
            .is_ok_and(|v| v.is_truthy())
    })
    .map(|(f, _)| f.to_string())
    .collect()
}
