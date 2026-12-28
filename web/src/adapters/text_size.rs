//! How large the person's text is.

use crate::adapters::page::window;
use leptos::prelude::*;

/// Large text is measured, not assumed: a phone's text size may enlarge the letters and leave every
/// length as it is. The page then has fewer columns (`data-text` on the root, styles/).
pub(crate) fn measure_text() {
    let Some(doc) = window().document() else { return };
    let (Some(root), Some(body)) = (doc.document_element(), doc.body()) else {
        return;
    };
    let Ok(line) = doc.create_element("i") else { return };
    line.set_text_content(Some("Ag"));
    let _ = line.set_attribute(
        "style",
        "position:absolute;visibility:hidden;font:16px/1.5 sans-serif;white-space:nowrap",
    );
    let _ = line.set_attribute("aria-hidden", "true");
    let _ = body.append_child(&line);
    let look = move || {
        // 24 px at its normal size; the page's own `rem` grows with the browser's setting
        let rem = window()
            .get_computed_style(&root)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("font-size").ok())
            .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
            .unwrap_or(16.0)
            / 16.0;
        let by = (line.get_bounding_client_rect().height() / 24.0).max(rem);
        let size = match by {
            b if b >= 1.8 => "huge",
            b if b >= 1.3 => "large",
            _ => "normal",
        };
        let _ = root.set_attribute("data-text", size);
    };
    look();
    let again = look.clone();
    std::mem::forget(window_event_listener(leptos::ev::resize, move |_| again()));
    std::mem::forget(window_event_listener_untyped("visibilitychange", move |_| look()));
}
