//! How the camera screens follow the address: Back and forward, the camera it names, a login.

use crate::adapters::address::{address, replace_url, watch_base_url};
use crate::locales::{fill, w};
use crate::pages::watch::screen::Screen;
use leptos::prelude::*;

impl Screen {
    /// Back and forward: the screens follow the address.
    pub(crate) fn follow_history(self) {
        let (s, ctx) = (self, self.ctx);
        let popped = window_event_listener(leptos::ev::popstate, move |_| match address() {
            None if s.open.with_untracked(Option::is_some) => s.close(),
            None => {}
            Some(w) if s.open.with_untracked(Option::is_some) && s.at.with_value(|at| *at == w.camera) => {
                s.pushed.update_value(|p| p.1 = w.settings);
                s.settings.set(w.settings && ctx.owner.get_untracked());
            }
            Some(w) => {
                s.pushed.set_value((true, w.settings));
                s.wanted.set(Some(w));
            }
        });
        on_cleanup(move || popped.remove());
    }

    /// The camera the address names: its home opens it once it's in; one that waits is shown, and one
    /// that isn't there any more is said so.
    pub(crate) fn say_if_missing(self) {
        let (s, ctx) = (self, self.ctx);
        Effect::new(move |_| {
            let Some(id) = s.wanted.with(|w| w.as_ref().map(|w| w.camera.clone())) else {
                return;
            };
            if !ctx.loaded.get() {
                return;
            }
            let found = ctx.homes.with(|v| {
                v.iter()
                    .flat_map(|h| &h.cameras)
                    .find(|c| c.id == id)
                    .map(|c| (c.name.clone(), c.pending))
            });
            let note = match found {
                // the list kept from last time may lack it: the new one says
                None if !ctx.fresh.get() => return,
                Some((_, false)) => return,
                Some((name, true)) => fill(w().watch.waits_for_you, &[("name", &name)]),
                None => w().watch.camera_gone.into(),
            };
            s.wanted.set(None);
            replace_url(&watch_base_url());
            s.notice.set(Some(("info", note, String::new())));
        });
    }

    pub(crate) fn follow_login(self, need_login: RwSignal<bool>) {
        let (s, ctx) = (self, self.ctx);
        // logged out from outside: the login replaces every screen, and after it the address
        // (kept) opens the same camera, day and settings again
        Effect::new(move |_| {
            if need_login.get() && s.open.with_untracked(Option::is_some) {
                s.open.set(None);
                s.settings.set(false);
                s.pushed.set_value((false, false));
                s.wanted.set(address());
            }
        });
        // the owner's login gone: the settings screen closes
        Effect::new(move |_| {
            if !ctx.owner.get() && s.settings.get_untracked() {
                s.close_settings();
            }
        });
    }
}
