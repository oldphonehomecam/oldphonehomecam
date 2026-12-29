//! Why settings can't be changed now.

use crate::actions::state::computer_offline::computer_offline;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::android;
use crate::locales::w;
use leptos::prelude::*;

pub(crate) fn off_for_all(ctx: Ctx) -> Option<String> {
    if ctx.is_read_only() {
        return Some(android::or_in_app(w().settings.cant_change_plan_ended, w().settings.cant_change_paused).into());
    }
    (!ctx.connected.get()).then(|| w().settings.cant_change_not_connected.into())
}

/// Why how a home keeps its videos can't be changed now.
pub(crate) fn home_off(ctx: Ctx, home: HomeCtx) -> Option<String> {
    off_for_all(ctx).or_else(|| {
        if home.fixed_from_here(ctx) {
            Some(w().retention.home_only.into())
        } else {
            computer_offline(ctx, home).map(|_| w().settings.cant_change_home_offline.into())
        }
    })
}

/// The camera records straight to the cloud, past any home computer.
pub(crate) fn is_cloud_camera(ctx: Ctx, home: HomeCtx, id: &str) -> bool {
    home.cloud_only(ctx) || home.row(ctx).is_some_and(|m| m.movable.iter().any(|c| c == id))
}

pub(crate) fn camera_off(ctx: Ctx, home: HomeCtx, id: &str) -> Option<String> {
    if home.camera_fixed_from_here(ctx, id) || !is_cloud_camera(ctx, home, id) {
        home_off(ctx, home)
    } else {
        off_for_all(ctx)
    }
}
