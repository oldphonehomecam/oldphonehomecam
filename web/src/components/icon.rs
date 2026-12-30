//! The pages' icons: one line weight, 24 × 24, in the color of the words beside them. Each stands
//! with words, or in a control whose name says it.

use leptos::prelude::*;

pub(crate) fn outline(d: &'static str) -> impl IntoView {
    view! { <svg class="i" viewBox="0 0 24 24" aria-hidden="true"><path d=d></path></svg> }
}

pub(crate) fn filled(d: &'static str) -> impl IntoView {
    view! { <svg class="i fill" viewBox="0 0 24 24" aria-hidden="true"><path d=d></path></svg> }
}

pub(crate) fn back() -> impl IntoView {
    outline("M15 5l-7 7 7 7")
}

pub(crate) fn next() -> impl IntoView {
    outline("M9 5l7 7-7 7")
}

pub(crate) fn down() -> impl IntoView {
    outline("M5 9l7 7 7-7")
}

pub(crate) fn external() -> impl IntoView {
    outline("M14 5h5v5M19 5l-9 9M10 7H6v11h11v-4")
}

pub(crate) fn log_out() -> impl IntoView {
    outline("M10 5H6v14h4M15 8l4 4-4 4M19 12H9")
}

pub(crate) fn close() -> impl IntoView {
    outline("M6 6l12 12M18 6L6 18")
}

pub(crate) fn plus() -> impl IntoView {
    outline("M12 5v14M5 12h14")
}

pub(crate) fn settings() -> impl IntoView {
    outline("M4 7h9M17 7h3M4 17h3M11 17h9M15 7m-2 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0M9 17m-2 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0")
}

pub(crate) fn calendar() -> impl IntoView {
    outline("M4 6h16v14H4zM4 10h16M8 3v4M16 3v4")
}

/// Trouble: a crossed circle, never a dot.
pub(crate) fn offline() -> impl IntoView {
    outline("M12 3.5a8.5 8.5 0 1 0 0 17a8.5 8.5 0 1 0 0-17M6 18L18 6")
}

/// Something to do.
pub(crate) fn todo() -> impl IntoView {
    outline("M12 4.5L21 19.5H3zM12 10v4.5M12 17v.2")
}

pub(crate) fn fine() -> impl IntoView {
    outline("M5 12.5l4.5 4.5L19 7.5")
}

/// Not known: an empty ring.
pub(crate) fn unknown() -> impl IntoView {
    outline("M12 4.5a7.5 7.5 0 1 0 0 15a7.5 7.5 0 1 0 0-15")
}

pub(crate) fn play() -> impl IntoView {
    filled("M8 5l11 7-11 7z")
}

pub(crate) fn save() -> impl IntoView {
    outline("M12 4v11M7 10.5l5 5 5-5M5 20h14")
}

pub(crate) fn share() -> impl IntoView {
    outline("M12 15V4M7.5 8L12 3.5 16.5 8M6 12v8h12v-8")
}

pub(crate) fn full_screen() -> impl IntoView {
    outline("M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5")
}
