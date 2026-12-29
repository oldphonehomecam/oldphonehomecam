//! The browser's languages, and the page's.

use crate::adapters::page::window;

/// The languages the browser asks for, the first most (BCP 47 tags).
pub(crate) fn browser_languages() -> Vec<String> {
    window()
        .navigator()
        .languages()
        .iter()
        .filter_map(|tag| tag.as_string())
        .collect()
}

/// The page's `lang`.
pub(crate) fn set_page_language(code: &str) {
    if let Some(root) = window().document().and_then(|doc| doc.document_element()) {
        let _ = root.set_attribute("lang", code);
    }
}
