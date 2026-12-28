//! The camera screens over the page, and how they follow the address.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::settings::gone::Gone;
use crate::adapters::address::{address, replace_url, watch_base_url};
use crate::locales::{fill, w};
use crate::models::want::Want;
use crate::pages::camera_view::nav::Nav;
use leptos::prelude::*;

/// The camera screens over the first page (or a day's): a camera's view, and its settings in front of
/// it. Each has its address and history entry: Back goes back a screen, and a reload or a link opens
/// the same one.
#[derive(Clone, Copy)]
pub(crate) struct Screen {
    pub(crate) ctx: Ctx,
    /// what was opened: its home, and what of it (the view goes on by itself from there)
    pub(crate) open: RwSignal<Option<(HomeCtx, Want)>>,
    /// the camera it shows now
    pub(crate) at: StoredValue<String>,
    pub(crate) settings: RwSignal<bool>,
    /// history entries this page pushed: (the camera's, its settings')
    pub(crate) pushed: StoredValue<(bool, bool)>,
    /// the page's scroll, and what was tapped on it
    pub(crate) came_from: StoredValue<(f64, String)>,
    /// what the address asked for, until its home shows (Home opens it)
    pub(crate) wanted: RwSignal<Option<Want>>,
    /// the arrival note: (tone, line 1, line 2)
    pub(crate) notice: RwSignal<Option<(&'static str, String, String)>>,
}

impl Screen {
    pub(crate) fn new(ctx: Ctx, need_login: RwSignal<bool>) -> Self {
        let s = Self {
            ctx,
            open: RwSignal::new(None),
            at: StoredValue::new(String::new()),
            settings: RwSignal::new(false),
            pushed: StoredValue::new((false, false)),
            came_from: StoredValue::new((0.0, String::new())),
            wanted: RwSignal::new(address()),
            notice: RwSignal::new(None),
        };
        s.follow_history();
        s.say_if_missing();
        s.follow_login(need_login);
        s
    }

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
                Some((name, true)) => fill(w().watch.is_waiting_for_you_to, &[("name", &name)]),
                None => w().watch.that_camera_isnt_in_this.into(),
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

    /// What the camera view calls to move between screens. `label`: what Back leads to.
    pub(crate) fn nav(self, label: Signal<String>) -> Nav {
        Nav {
            settings: self.settings,
            label,
            at: self.at,
            back: Callback::new(move |()| self.back()),
            open_settings: Callback::new(move |()| self.open_settings()),
            close_settings: Callback::new(move |()| self.close_settings()),
            gone: Callback::new(move |g: Gone| self.gone(&g)),
        }
    }
}
