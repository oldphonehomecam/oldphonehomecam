//! What the camera view follows while it's open.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::adapters::page::focus_soon;
use crate::locales::w;
use crate::models::stage::{Mode, note};
use crate::pages::camera_view::blocked::save_data;
use crate::pages::camera_view::follow_camera::{follow_camera, follow_connection, follow_settings};
use crate::pages::camera_view::nav::Nav;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

/// What the view follows while open: the camera, the connection, the day's list, and the settings
/// screen in front of it. `live`: it was opened to watch live.
pub(crate) fn follow(v: V, nav: Nav, live: bool) {
    let ctx = v.ctx;
    // the list, for what waits for it
    Effect::new(move |_| v.list_came());
    // a finished day's own film
    Effect::new(move |_| {
        ctx.connects.track();
        if v.d.is_today() || v.all.get() {
            v.sum.set(None);
            v.sum_of.set_value(None);
        } else {
            v.read_summary();
        }
    });
    live_on_open(v, live);
    follow_connection(v, nav);
    follow_camera(v);
    // the owner's controls go: an open question closes
    Effect::new(move |_| {
        if !ctx.owner.get() && v.confirm.is_open_now() {
            v.confirm.close();
        }
    });
    follow_settings(v, nav);
}

/// Live on open, when it can: the page may be opening, with what it saw last time.
pub(crate) fn live_on_open(v: V, live: bool) {
    let ctx = v.ctx;
    Effect::new(move |done: Option<bool>| {
        if done == Some(true) || v.video.get().is_none() {
            return done.unwrap_or(false);
        }
        if done.is_none() {
            focus_soon("#camera-title");
        }
        if !live {
            return true;
        }
        if !ctx.fresh.get() {
            return false;
        }
        if untrack(|| v.mode.get() != Mode::Idle) {
            // a video was picked meanwhile
        } else if v.can_live(true) {
            v.start_live();
        } else if save_data() && v.can_live(false) {
            v.note.set(Some(note(
                w().view.pick_a_video_below_or_2,
                w().view.live_doesnt_start_by_itself,
                false,
            )));
        }
        true
    });
}
