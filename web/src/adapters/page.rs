//! The page itself: focus, what is in view, what the person's device asks for.

use crate::adapters::js::{call, get, set};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// Focus what `sel` finds on the page, without scrolling; false if nothing matched.
pub(crate) fn focus(sel: &str) -> bool {
    let found = window()
        .document()
        .and_then(|d| d.query_selector(sel).ok().flatten())
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
    let Some(e) = found else { return false };
    let o = web_sys::FocusOptions::new();
    o.set_prevent_scroll(true);
    let _ = e.focus_with_options(&o);
    true
}

/// What finds a camera's card (the button that opens it).
pub(crate) fn card_sel(id: &str) -> String {
    format!("button.tile[data-camera=\"{id}\"]")
}

/// The page matches this media query.
pub(crate) fn mq(q: &str) -> bool {
    window().match_media(q).ok().flatten().is_some_and(|m| m.matches())
}

/// The person asked for less motion.
pub(crate) fn calm() -> bool {
    mq("(prefers-reduced-motion: reduce)")
}

/// The page is in view (not a hidden tab or a locked phone).
pub(crate) fn visible() -> bool {
    window()
        .document()
        .is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Visible)
}

/// [`focus`], once the page has drawn its latest change.
pub(crate) fn focus_soon(sel: impl Into<String>) {
    let sel = sel.into();
    request_animation_frame(move || {
        focus(&sel);
    });
}

pub fn window() -> web_sys::Window {
    web_sys::window().expect("a window")
}

/// Copy text to the clipboard if supported by the browser.
pub fn copy_text(text: &str) {
    let video = get(&window().navigator(), "clipboard");
    if !video.is_undefined() {
        call(&video, "writeText", &JsValue::from_str(text));
    }
}

/// Can this page use the camera? Browsers allow it only on HTTPS (and on this machine).
pub fn secure_page() -> bool {
    get(&window().into(), "isSecureContext").as_bool().unwrap_or(true)
}

pub fn set_title(t: &str) {
    if let Some(d) = window().document() {
        d.set_title(t);
    }
}

/// The page is hidden (a hidden tab, a locked phone).
pub(crate) fn hidden() -> bool {
    window().document().is_some_and(|d| d.hidden())
}

/// Something on the page matches `sel`.
pub(crate) fn on_page(sel: &str) -> bool {
    window()
        .document()
        .and_then(|d| d.query_selector(sel).ok().flatten())
        .is_some()
}

/// Load the page again; whether the browser took it.
pub(crate) fn reload() -> bool {
    window().location().reload().is_ok()
}

/// Before the page goes, ask the person whether to stay, whenever `ask` says so.
pub(crate) fn before_leaving(ask: impl Fn() -> bool + 'static) -> WindowListenerHandle {
    window_event_listener_untyped("beforeunload", move |e| {
        if ask() {
            e.prevent_default();
            set(&e.into(), "returnValue", JsValue::from_str(""));
        }
    })
}
