//! Where the page is scrolled to.

use crate::adapters::page::{calm, window};

/// How far down the page is scrolled, px.
pub(crate) fn scroll_y() -> f64 {
    window().scroll_y().unwrap_or(0.0)
}

pub(crate) fn scroll_to(y: f64) {
    window().scroll_to_with_x_and_y(0.0, y);
}

/// Scroll to what has this id, else what `sel` finds, at the top: smoothly, unless the person asked
/// for less motion.
pub(crate) fn scroll_into_view(id: &str, sel: &str) {
    let doc = window().document();
    let found = doc
        .as_ref()
        .and_then(|d| d.get_element_by_id(id).or_else(|| d.query_selector(sel).ok().flatten()));
    if let Some(el) = found {
        let o = web_sys::ScrollIntoViewOptions::new();
        o.set_block(web_sys::ScrollLogicalPosition::Start);
        o.set_behavior(if calm() {
            web_sys::ScrollBehavior::Auto
        } else {
            web_sys::ScrollBehavior::Smooth
        });
        el.scroll_into_view_with_scroll_into_view_options(&o);
    }
}
