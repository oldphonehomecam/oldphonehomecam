//! The "Add a camera" page over the first one.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::layer::Layer;
use crate::adapters::address::replace_url;
use crate::adapters::page::{card_sel, focus_soon};
use crate::adapters::{address, page};
use crate::components::add_camera::window::AddCameraModal;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The "Add a camera" page over the first one: for which home, and what opened it.
#[derive(Clone, Copy)]
pub(crate) struct Adding {
    /// (`home_id`, `home_name`, `opener_selector`)
    pub(crate) of: RwSignal<Option<(String, String, String)>>,
    pub(crate) layer: Layer,
    /// the camera that was added
    pub(crate) after: StoredValue<Option<String>>,
}

impl Adding {
    pub(crate) fn new() -> Self {
        Self {
            of: RwSignal::new(None),
            layer: Layer::new(),
            after: StoredValue::new(None),
        }
    }

    /// Closed, focus goes to the new camera's card, or to what opened it.
    pub(crate) fn focus_after(self) {
        let Self { of, after, .. } = self;
        self.layer.on_close(move || {
            let opener = of.with_untracked(|m| m.as_ref().map(|x| x.2.clone()));
            of.set(None);
            if let Some(sel) = after.get_value().map(|id| card_sel(&id)).or(opener) {
                focus_soon(sel);
            }
            after.set_value(None);
        });
    }

    pub(crate) fn open(self, (home_id, home_name, opener): (String, String, String)) {
        self.of.set(Some((home_id, home_name, opener)));
        self.layer.open();
    }

    /// A home just made: its first camera.
    pub(crate) fn to_new_home(self, ctx: Ctx) -> Callback<(String, String)> {
        Callback::new(move |(id, name): (String, String)| {
            spawn_local(async move {
                ctx.reload().await;
                self.open((id, name, "#page-title".into()));
            });
        })
    }

    /// "+ Add a camera" in Settings leads here: /watch?home=…#add
    pub(crate) fn open_from_address(self, ctx: Ctx) {
        Effect::new(move |done: Option<bool>| {
            if done == Some(true) || !ctx.loaded.get() || !ctx.owner.get() {
                return done.unwrap_or(false);
            }
            let l = page::window().location();
            if l.hash().unwrap_or_default() != "#add" {
                return true;
            }
            let want = address::param("home_id");
            let found = ctx.homes.with_untracked(|v| {
                v.iter()
                    .find(|s| want.as_deref().is_none_or(|w| s.id == w))
                    .map(|s| (s.id.clone(), s.name.clone()))
            });
            replace_url(&format!(
                "{}{}",
                l.pathname().unwrap_or_default(),
                l.search().unwrap_or_default()
            ));
            if let Some((id, name)) = found {
                self.open((id, name, "#page-title".into()));
            }
            true
        });
    }

    pub(crate) fn page(self) -> impl IntoView {
        let close = Callback::new(move |added: Option<String>| {
            self.after.set_value(added);
            self.layer.close();
        });
        move || {
            self.of.get().map(|(home_id, home_name, _)| {
                view! {
                    <AddCameraModal home_id=home_id home_name=home_name on_close=close />
                }
            })
        }
    }
}
