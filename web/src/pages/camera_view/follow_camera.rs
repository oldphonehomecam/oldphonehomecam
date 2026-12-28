//! The connection, the camera and its settings change under the view: what plays follows.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::adapters::page::focus_soon;
use crate::locales::{fill, w};
use crate::models::stage::Mode;
use crate::pages::camera_view::nav::Nav;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

/// The connection: back, what paused resumes.
pub(crate) fn follow_connection(v: V, nav: Nav) {
    let ctx = v.ctx;
    Effect::new(move |prev: Option<bool>| {
        let on = ctx.connected.get();
        untrack(|| {
            if on && prev == Some(false) {
                let lost = v.note.with(|n| n.as_ref().is_some_and(|n| n.connection_lost));
                match v.mode.get() {
                    Mode::Past(p) if lost => v.play(p, true),
                    _ if lost => v.note.set(None),
                    _ => {}
                }
                if v.resume.get_value() && !nav.settings.get() && v.can_live(false) {
                    v.resume.set_value(false);
                    v.start_live();
                }
            }
        });
        on
    });
}

/// The camera goes offline, comes back, or is removed while it's looked at.
pub(crate) fn follow_camera(v: V) {
    let ctx = v.ctx;
    Effect::new(move |prev: Option<(String, Option<bool>)>| {
        let id = v.id.get();
        let on = v.camera.with(|c| c.as_ref().map(|c| c.online));
        // kept from last time, it says nothing about now
        if !ctx.fresh.get() {
            return prev.unwrap_or((id, on));
        }
        let was = prev.filter(|p| p.0 == id).and_then(|p| p.1);
        untrack(|| {
            let idle = v.mode.get() == Mode::Idle && v.d.is_today();
            match (was, on) {
                (_, None) => v.stop_live(false),
                (Some(false), Some(true)) if idle && v.can_live(true) => {
                    ctx.frame.say(fill(w().view.is_back, &[("name", &v.name.get())]), false);
                    v.start_live();
                }
                (Some(true), Some(false)) => {
                    ctx.frame
                        .say(fill(w().view.went_offline, &[("name", &v.name.get())]), false);
                    if idle {
                        v.note.set(None);
                    }
                }
                _ => {}
            }
        });
        (id, on)
    });
}

/// The settings screen: live pauses under it, and resumes after.
pub(crate) fn follow_settings(v: V, nav: Nav) {
    Effect::new(move |prev: Option<bool>| {
        let open = nav.settings.get();
        untrack(|| {
            if open && v.mode.get() == Mode::Live {
                v.stop_live(false);
                v.resume.set_value(true);
            } else if !open && prev == Some(true) {
                focus_soon("#cv-settings");
                if v.resume.get_value() && v.can_live(false) {
                    v.resume.set_value(false);
                    v.start_live();
                }
            }
        });
        open
    });
}
