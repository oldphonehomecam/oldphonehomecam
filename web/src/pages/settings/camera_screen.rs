//! The camera whose settings show over the list.

use crate::adapters::address::{address, history_go, push_url, replace_url};
use crate::adapters::page;
use crate::adapters::page::focus_soon;
use leptos::prelude::*;

/// The page's address without the camera it shows.
pub(crate) fn base_url() -> String {
    let l = page::window().location();
    format!("{}{}", l.pathname().unwrap_or_default(), l.search().unwrap_or_default())
}

/// The camera whose settings show over the list, with its own address and history entry.
#[derive(Clone, Copy)]
pub(crate) struct CameraScreen {
    pub(crate) open: RwSignal<Option<String>>,
    /// opened from the list (Back returns to it), not by a link
    pub(crate) pushed: StoredValue<bool>,
    pub(crate) scroll: StoredValue<f64>,
}

impl CameraScreen {
    pub(crate) fn new() -> Self {
        let s = Self {
            open: RwSignal::new(address().map(|a| a.camera)),
            pushed: StoredValue::new(false),
            scroll: StoredValue::new(0.0),
        };
        let popped = window_event_listener(leptos::ev::popstate, move |_| match address() {
            Some(crate::models::want::Want { camera: id, .. }) => {
                s.pushed.set_value(true);
                s.open.set(Some(id));
            }
            None => s.shut(),
        });
        on_cleanup(move || popped.remove());
        s
    }

    pub(crate) fn show(self, id: &str) {
        self.scroll.set_value(page::window().scroll_y().unwrap_or(0.0));
        push_url(&format!("{}#camera={id}", base_url()));
        self.pushed.set_value(true);
        self.open.set(Some(id.to_string()));
    }

    /// The list again, where it was.
    pub(crate) fn shut(self) {
        let Some(id) = self.open.get_untracked() else { return };
        self.pushed.set_value(false);
        self.open.set(None);
        let y = self.scroll.get_value();
        request_animation_frame(move || {
            page::window().scroll_to_with_x_and_y(0.0, y);
            focus_soon(format!("[data-camera=\"{id}\"]"));
        });
    }

    pub(crate) fn back(self) {
        if self.pushed.get_value() {
            history_go(-1);
        } else {
            replace_url(&base_url());
            self.shut();
        }
    }
}
