//! Copy text to the clipboard, with a safe fallback on non-HTTPS home Wi-Fi pages.

use crate::adapters::js::{call, get};
use crate::adapters::page::{secure_page, window};
use wasm_bindgen::JsValue;

/// Copy `text` when the browser clipboard API is available; returns whether automatic copy ran.
pub(crate) fn try_copy_text(text: &str) -> bool {
    let board = get(&window().navigator(), "clipboard");
    if secure_page() && !board.is_undefined() && !board.is_null() {
        let _ = call(&board, "writeText", &JsValue::from_str(text));
        return true;
    }
    false
}
