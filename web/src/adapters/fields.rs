//! The page's fields: what is typed in them, and where the focus is.

use crate::adapters::page::window;
use wasm_bindgen::JsCast;

/// Something is typed in a field (not a checkbox) inside `within`.
pub(crate) fn typed_in(within: &web_sys::Element) -> bool {
    let Ok(all) = within.query_selector_all("input:not([type=checkbox])") else {
        return false;
    };
    (0..all.length())
        .filter_map(|i| all.item(i))
        .filter_map(|n| n.dyn_into::<web_sys::HtmlInputElement>().ok())
        .any(|i| !i.value().trim().is_empty())
}

/// The focus is on nothing (the page's body), or on what has this id.
pub(crate) fn focus_gone_or_on(id: &str) -> bool {
    window()
        .document()
        .and_then(|d| d.active_element())
        .is_none_or(|a| a.tag_name() == "BODY" || a.id() == id)
}
