//! Why settings can't be changed now.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::computer_offline::computer_offline;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::adapters::android;
use crate::locales::w;
use leptos::prelude::*;

pub(crate) fn off_for_all(ctx: Ctx) -> Option<String> {
    if ctx.is_read_only() {
        return Some(
            android::or_in_app(
                w().settings.your_plan_ended_so_settings,
                w().settings.this_account_is_paused_so,
            )
            .into(),
        );
    }
    (!ctx.connected.get()).then(|| w().settings.not_connected_right_now_you.into())
}

/// Why how a home keeps its videos can't be changed now.
pub(crate) fn home_off(ctx: Ctx, home: HomeCtx) -> Option<String> {
    off_for_all(ctx).or_else(|| {
        if home.fixed_from_here(ctx) {
            Some(w().retention.home_only.into())
        } else {
            computer_offline(ctx, home).map(|_| w().settings.the_home_computer_is_offline_2.into())
        }
    })
}

/// The camera records straight to the cloud, past any home computer.
pub(crate) fn is_cloud_camera(ctx: Ctx, home: HomeCtx, id: &str) -> bool {
    home.is_cloud_only(ctx) || home.meta(ctx).is_some_and(|m| m.movable.iter().any(|c| c == id))
}

pub(crate) fn camera_off(ctx: Ctx, home: HomeCtx, id: &str) -> Option<String> {
    if home.camera_fixed_from_here(ctx, id) || !is_cloud_camera(ctx, home, id) {
        home_off(ctx, home)
    } else {
        off_for_all(ctx)
    }
}
