//! The Android app around this page, when there is one.

use crate::adapters::address::{param, path};
use crate::adapters::js::{call, get};
use crate::adapters::page::window;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// True when running inside the Android app's embedded `WebPanel`.
pub fn is_android_embedded() -> bool {
    let bridge = get(&window().into(), "AndroidHomecam");
    let has_bridge = !bridge.is_undefined() && !bridge.is_null();
    let has_param = param("embedded").as_deref() == Some("android");
    if has_bridge || has_param {
        if let Ok(Some(ss)) = window().session_storage() {
            let _ = ss.set_item("hc_embedded", "android");
        }
        return true;
    }
    window()
        .session_storage()
        .ok()
        .flatten()
        .and_then(|ss| ss.get_item("hc_embedded").ok().flatten())
        .as_deref()
        == Some("android")
}

/// Notify the Android app shell that the SPA navigated to `path` so the native bottom bar stays synced.
pub fn android_route_changed(path: &str) {
    let bridge = get(&window().into(), "AndroidHomecam");
    if !bridge.is_undefined() && !bridge.is_null() {
        let _ = call(&bridge, "onRouteChanged", &JsValue::from_str(path));
    }
}

/// `on_done`, after telling the Android app that someone logged in here: a login stays on its page,
/// and the app registers the phone for alerts when it hears of a page.
pub fn tell_app_first(on_done: Callback<()>) -> Callback<()> {
    Callback::new(move |()| {
        android_route_changed(&path());
        on_done.run(());
    })
}

/// The Android app's chosen per-app language tags (empty when following the phone), or `None` outside the app.
pub fn android_app_language() -> Option<String> {
    let bridge = get(&window().into(), "AndroidHomecam");
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let f = get(&bridge, "appLanguage").dyn_into::<js_sys::Function>().ok()?;
    f.call0(&bridge).ok()?.as_string()
}

/// The phone's system language tags from the Android app, or `None` outside the app.
pub fn android_system_language() -> Option<String> {
    let bridge = get(&window().into(), "AndroidHomecam");
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let f = get(&bridge, "systemLanguage").dyn_into::<js_sys::Function>().ok()?;
    f.call0(&bridge).ok()?.as_string()
}

/// Ask the Android app shell to switch its per-app locale (`None` = follow the phone).
pub fn android_set_language(code: Option<&str>) -> bool {
    let bridge = get(&window().into(), "AndroidHomecam");
    if bridge.is_undefined() || bridge.is_null() {
        return false;
    }
    let Ok(f) = get(&bridge, "setLanguage").dyn_into::<js_sys::Function>() else {
        return false;
    };
    f.call1(&bridge, &JsValue::from_str(code.unwrap_or("")))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// This page is inside the Android app. Google Play lets an app sell only through Play, and not
/// point to another way to pay: there, nothing speaks of buying, renewing or upgrading a plan.
pub fn in_app() -> bool {
    let bridge = get(&window().into(), "AndroidHomecam");
    !bridge.is_undefined() && !bridge.is_null()
}

/// Settings: in the Android app by the address its own tab opens, so that tab lights up.
pub fn settings_url() -> &'static str {
    or_in_app("/settings", "/account")
}

/// What to say in a browser, and what in the Android app ([`in_app`]).
pub fn or_in_app(browser: &'static str, app: &'static str) -> &'static str {
    if in_app() { app } else { browser }
}

/// The Android app's own share sheet: its web view has none.
pub(crate) fn app_share() -> Option<(JsValue, js_sys::Function)> {
    if !in_app() {
        return None;
    }
    let bridge = get(&window().into(), "AndroidHomecam");
    let f = get(&bridge, "shareBase64").dyn_into::<js_sys::Function>().ok()?;
    Some((bridge, f))
}
