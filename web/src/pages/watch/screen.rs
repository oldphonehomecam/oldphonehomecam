//! The camera screens over the page, and what the camera view calls to move between them.

use crate::actions::settings::gone::Gone;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::address::address;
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
