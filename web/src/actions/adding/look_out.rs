//! Looks out for the new camera, and says where this device can be one.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::camera_address::camera_href;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::adapters::android;
use crate::adapters::interval::Interval;
use crate::adapters::page::visible;
use crate::models::found::Found;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::HashSet;

/// The cameras that are in: not those that wait.
pub(crate) fn cameras_in(home: HomeCtx) -> HashSet<String> {
    home.info
        .with(|s| s.cameras.iter().filter(|c| !c.pending).map(|c| c.id.clone()).collect())
}

/// While the steps are seen, read the list often: the camera shows up at once.
pub(crate) fn look_out(ctx: Ctx) {
    let turns = StoredValue::new(0u32);
    let timer = Interval::new(3_000, move || {
        if !visible() {
            return;
        }
        turns.update_value(|n| *n += 1);
        // a page left open for long asks less often
        if turns.get_value() < 200 || turns.get_value().is_multiple_of(5) {
            ctx.refresh();
        }
    });
    let timer = StoredValue::new_local(Some(timer));
    on_cleanup(move || timer.set_value(None));
}

/// Where this browser can be a camera of the home; none where it can't. At home the home computer says
/// its secure address.
pub(crate) fn this_device(ctx: Ctx, home_id: &str) -> RwSignal<Option<String>> {
    let href = RwSignal::new(None);
    if android::in_app() {
        return href;
    }
    if !ctx.lan.get_untracked() {
        href.set(Some(format!("/camera?home_id={home_id}")));
        return href;
    }
    spawn_local(async move {
        let found: Vec<Found> = crate::adapters::discover::discover().await.unwrap_or_default();
        href.try_set(found.first().and_then(camera_href));
    });
    href
}
