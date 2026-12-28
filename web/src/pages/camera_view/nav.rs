//! How the camera view moves between screens.

use crate::actions::settings::gone::Gone;
use leptos::prelude::*;

/// How the camera view moves between screens; the page keeps the history (mod.rs).
#[derive(Clone, Copy)]
pub(crate) struct Nav {
    pub settings: RwSignal<bool>,
    /// what Back leads to
    pub label: Signal<String>,
    /// the camera shown now
    pub at: StoredValue<String>,
    pub back: Callback<()>,
    pub open_settings: Callback<()>,
    pub close_settings: Callback<()>,
    /// the camera was removed, or moved to another home
    pub gone: Callback<Gone>,
}
