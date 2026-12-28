//! What the address asks for, and the login, as they change.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::connection::start_stop::Connection;
use crate::actions::state::ctx::Ctx;
use crate::adapters::page::set_title;
use crate::locales::w;
use crate::pages::settings::camera_screen::CameraScreen;
use leptos::prelude::*;

pub(crate) type News = RwSignal<Option<(&'static str, String, String)>>;

/// A camera's settings asked for by the address: its home shows them; gone, the page says so.
pub(crate) fn follow_wanted_camera(ctx: Ctx, screen: CameraScreen, news: News) {
    Effect::new(move |_| {
        let Some(id) = screen.open.get() else { return };
        let there = ctx
            .homes
            .with(|v| v.iter().flat_map(|s| &s.cameras).any(|c| c.id == id && !c.pending));
        if !there && ctx.fresh.get() {
            screen.back();
            if news.with_untracked(Option::is_none) {
                news.set(Some((
                    "info",
                    w().settings_page.that_camera_isnt_here_any.into(),
                    String::new(),
                )));
            }
        }
    });
}

/// The frame knows whether this browser is logged in; the tab's title says Settings.
pub(crate) fn follow_login_state(conn: Connection, screen: CameraScreen) {
    let ctx = conn.ctx;
    Effect::new(move |_| {
        let out = conn.need_login.get();
        if out || ctx.loaded.get() || conn.free_gate.get() {
            ctx.frame.cloud_signed_in.set(!out && !ctx.lan.get() && ctx.owner.get());
        }
        if !out && screen.open.with(Option::is_none) {
            set_title(w().page.title_settings);
        }
    });
}
