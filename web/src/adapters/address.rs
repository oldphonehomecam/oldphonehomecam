//! The page's address and its history.

use crate::adapters::page::window;
use crate::models::want::Want;
use wasm_bindgen::JsValue;

/// This address in place of the page's own, without a new history entry.
pub(crate) fn replace_url(url: &str) {
    let _ = window()
        .history()
        .and_then(|h| h.replace_state_with_url(&JsValue::NULL, "", Some(url)));
}

pub(crate) fn push_url(url: &str) {
    let _ = window()
        .history()
        .and_then(|h| h.push_state_with_url(&JsValue::NULL, "", Some(url)));
}

/// Back one history entry.
pub(crate) fn history_back() {
    let _ = window().history().and_then(|h| h.back());
}

/// Back (or forward) this many history entries.
pub(crate) fn history_go(delta: i32) {
    let _ = window().history().and_then(|h| h.go_with_delta(delta));
}

/// The whole address of the page.
pub(crate) fn here() -> String {
    window().location().href().unwrap_or_default()
}

/// The address's path, like `/settings`.
pub(crate) fn path() -> String {
    window().location().pathname().unwrap_or_default()
}

/// Go to this address: a new page, in the history.
pub(crate) fn go(url: &str) {
    let _ = window().location().assign(url);
}

/// This page at another origin (`url`: e.g. another of the home's computers), in place of this one.
pub(crate) fn same_page_at(url: &str) {
    let l = window().location();
    let rest = format!(
        "{}{}{}",
        l.pathname().unwrap_or_default(),
        l.search().unwrap_or_default(),
        l.hash().unwrap_or_default()
    );
    let _ = l.replace(&format!("{}{rest}", url.trim_end_matches('/')));
}

/// Text made safe for one part of an address (`encodeURIComponent`).
pub(crate) fn uri_part(text: &str) -> String {
    js_sys::encode_uri_component(text).into()
}

/// The address's `#…` part.
pub(crate) fn hash() -> String {
    window().location().hash().unwrap_or_default()
}

/// Current `/watch` path + query (without `#...`), used when returning from `<CameraView>`.
pub(crate) fn watch_base_url() -> String {
    let search = window().location().search().unwrap_or_default();
    if search.is_empty() {
        "/watch".into()
    } else {
        format!("/watch{search}")
    }
}

/// What the address asks for: `#camera=<id>[&day=YYYY-MM-DD][&video=<id>][&all][&settings]`.
pub(crate) fn address() -> Option<Want> {
    let hash = hash();
    let mut w = Want::default();
    for part in hash.trim_start_matches('#').split('&') {
        match part.split_once('=') {
            Some(("camera", v)) => w.camera = v.to_string(),
            Some(("day", v)) => w.day = Some(v.to_string()),
            Some(("video", v)) if !v.is_empty() => w.video = Some(v.to_string()),
            None if part == "settings" => w.settings = true,
            None if part == "all" => w.all = true,
            _ => {}
        }
    }
    (!w.camera.is_empty()).then_some(w)
}

/// The query parameter `name` of the page URL.
pub fn param(name: &str) -> Option<String> {
    let search = window().location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search)
        .ok()?
        .get(name)
        .filter(|v| !v.is_empty())
}
