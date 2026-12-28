//! The window to add a camera.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::adding::look_out::cameras_in;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::layer::Layer;
use crate::locales::{fill, w};
use leptos::prelude::*;
use std::collections::HashSet;
use wasm_bindgen::JsCast;

/// The window to add a camera: what came in while it's open, and the question before what was typed is
/// lost.
#[derive(Clone, Copy)]
pub(crate) struct AddWindow {
    pub(crate) home: HomeCtx,
    pub(crate) dialog: NodeRef<leptos::html::Dialog>,
    pub(crate) wifi: RwSignal<bool>,
    pub(crate) before: StoredValue<HashSet<String>>,
    /// the camera that came in meanwhile: (id, name)
    pub(crate) added: RwSignal<Option<(String, String)>>,
    pub(crate) asking: RwSignal<bool>,
    pub(crate) leaving: StoredValue<Option<Leaving>>,
    pub(crate) guard: Layer,
    pub(crate) on_close: Callback<Option<String>>,
}

/// The window goes, with the camera it added.
#[derive(Clone)]
pub(crate) struct Leaving {
    pub(crate) added: Option<String>,
}

impl AddWindow {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx, on_close: Callback<Option<String>>, wifi_first: bool) -> Self {
        let dialog = NodeRef::<leptos::html::Dialog>::new();
        let wifi = RwSignal::new(wifi_first);
        let before = StoredValue::new(untrack(|| cameras_in(home)));
        let added = RwSignal::new(None::<(String, String)>);
        Effect::new(move |_| {
            let new = home.info.with(|s| {
                before.with_value(|b| {
                    s.cameras
                        .iter()
                        .find(|c| !c.pending && !b.contains(&c.id))
                        .map(|c| (c.id.clone(), c.name.clone()))
                })
            });
            // a Wi-Fi camera has an end of its own
            if let Some((id, name)) = new.filter(|_| !wifi.get_untracked() && added.with_untracked(Option::is_none)) {
                ctx.frame.say(fill(w().pair.is_in, &[("name", &name)]), false);
                added.set(Some((id, name)));
                // what the cloud asks about it comes with the homes, read beside this list
                ctx.refresh();
            }
        });
        // what was typed is asked about before it goes: a step of its own in the history, so Back asks too
        let asking = RwSignal::new(false);
        let a = Self {
            home,
            dialog,
            wifi,
            before,
            added,
            asking,
            leaving: StoredValue::new(None),
            guard: Layer::new(),
            on_close,
        };
        let _ = a.guard.on_close(move || match a.leaving.get_value() {
            Some(Leaving { added }) => on_close.run(added),
            None if a.typed() => {
                // Back on the question means no
                asking.update(|a| *a = !*a);
                a.guard.open();
            }
            None => on_close.run(None),
        });
        a
    }

    /// Something is typed in it.
    pub(crate) fn typed(self) -> bool {
        let Some(d) = self.dialog.get_untracked() else {
            return false;
        };
        let Ok(all) = d.query_selector_all("input:not([type=checkbox])") else {
            return false;
        };
        (0..all.length())
            .filter_map(|i| all.item(i))
            .filter_map(|n| n.dyn_into::<web_sys::HtmlInputElement>().ok())
            .any(|i| !i.value().trim().is_empty())
    }

    pub(crate) fn leave(self, id: Option<String>) {
        if self.guard.is_open_now() {
            self.leaving.set_value(Some(Leaving { added: id }));
            self.guard.close();
        } else {
            self.on_close.run(id);
        }
    }

    pub(crate) fn close(self) {
        if self.guard.is_open_now() && self.typed() {
            self.guard.close();
        } else {
            self.leave(None);
        }
    }

    /// From the start: the cameras there are now aren't new.
    pub(crate) fn look_again(self) {
        self.before.set_value(untrack(|| cameras_in(self.home)));
    }
}
