//! This page's camera is on: remembered for the page after this one.

use crate::adapters::page;
use leptos::prelude::*;

/// Saved while this browser's camera is on: a page that finds it set turns the camera back on.
pub(crate) const ON: &str = "hc_on";

/// This tab's camera is on, and where its page is: another page that finds it knows it was left.
pub(crate) const LEFT: &str = "hc_left_camera";

thread_local! {
    /// this page's camera is on, for the top bar: its name leads away, which would stop it
    static RUNS: ArcRwSignal<bool> = ArcRwSignal::new(false);
}

/// Is this page's camera on?
pub fn is_on() -> bool {
    RUNS.with(Clone::clone).get()
}

/// This page's camera is on, or not any more.
pub(crate) fn set_runs(on: bool) {
    RUNS.with(Clone::clone).set(on);
}

pub(crate) fn tab_storage() -> Option<web_sys::Storage> {
    page::window().session_storage().ok().flatten()
}

/// The page was left with its camera on, which stopped it: its address, once.
pub(crate) fn left_camera() -> Option<String> {
    let s = tab_storage()?;
    let url = s.get_item(LEFT).ok().flatten()?;
    let _ = s.remove_item(LEFT);
    url.starts_with("/camera").then_some(url)
}
