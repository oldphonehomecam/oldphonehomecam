//! The home computer isn't there, seen from outside.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use leptos::prelude::*;

/// The home computer isn't there, seen from outside: since when, and how many of the home's cameras
/// record straight to the cloud and still work. None while it answers, or in a home without one.
pub(crate) fn computer_offline(ctx: Ctx, home: HomeCtx) -> Option<(i64, usize)> {
    if ctx.lan.get() || !ctx.connected.get() || home.is_cloud_only(ctx) {
        return None;
    }
    // a home made on the web says so only in the list of homes
    let gone = home.meta(ctx).is_some_and(|m| m.has_computer && !m.computer_connected);
    (gone || home.offline()).then(|| {
        (
            home.health.with(|h| h.as_ref().map_or(0, |h| h.at)),
            home.meta(ctx).map_or(0, |m| m.direct_cameras_online),
        )
    })
}
