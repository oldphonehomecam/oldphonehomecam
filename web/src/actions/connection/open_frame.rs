//! The frame, and what goes on across pages.

use crate::actions::connection::watching::Watching;
use crate::actions::frame::Frame;
use crate::adapters::android::is_android_embedded;
use crate::adapters::js::set;
use crate::adapters::me::me;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;

/// The frame every page shares, provided to them, with what goes on across pages: the connection, and
/// the question before unsaved changes are lost.
pub(crate) fn open_frame() -> Frame {
    let frame = Frame::new(is_android_embedded());
    provide_context(frame);
    // here, not in a page: going to Settings and back keeps the connection and what it brought
    provide_context(Watching::new(frame));
    let unload = window_event_listener_untyped("beforeunload", move |e| {
        if frame.is_dirty() {
            e.prevent_default();
            set(&e.into(), "returnValue", JsValue::from_str(""));
        }
    });
    on_cleanup(move || unload.remove());
    spawn_local(async move {
        if let Ok(m) = me().await {
            let is_lan = m["lan"].as_bool() == Some(true);
            let signed = !crate::services::account_answers::must_change(&m)
                && (m["owner"].as_bool() == Some(true) || m["authenticated"].as_bool() == Some(true));
            frame.lan.set(is_lan);
            frame.cloud_signed_in.set(!is_lan && signed);
        }
    });
    frame
}
