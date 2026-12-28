//! What a home's parts ask of it: in the cloud only, offline, changed from here or not.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use leptos::prelude::*;
use protocol::answers::{HomeMode, HomeRow};

impl HomeCtx {
    pub(crate) fn tz(self) -> String {
        self.info.with(|s| s.tz.clone())
    }

    pub(crate) fn row(self, ctx: Ctx) -> Option<HomeRow> {
        let id = self.info.with(|s| s.id.clone());
        ctx.home_rows.with(|m| m.get(&id).cloned())
    }

    /// True when this is a cloud-only Cloud home (no home computer linked).
    pub(crate) fn cloud_only(self, ctx: Ctx) -> bool {
        if ctx.lan.get() {
            return false;
        }
        if let Some(m) = self.row(ctx) {
            return m.cloud_only();
        }
        self.health.with(|h| {
            h.as_ref()
                .is_some_and(|h| h.computer_online && h.computer_started == 0 && h.lan.is_empty())
        })
    }

    /// Count of online direct cloud cameras when a linked/hybrid home computer is offline.
    pub(crate) fn hybrid_offline_cloud_cameras(self, ctx: Ctx) -> usize {
        if ctx.lan.get() || self.cloud_only(ctx) {
            return 0;
        }
        self.row(ctx).map_or(0, |m| {
            if m.without_its_computer() {
                m.direct_cameras_online
            } else {
                0
            }
        })
    }

    /// A home made on the web with a home computer: from outside, our server answers for that computer
    /// and doesn't pass changes on. They are made at home.
    pub(crate) fn fixed_from_here(self, ctx: Ctx) -> bool {
        !ctx.lan.get()
            && self
                .row(ctx)
                .is_some_and(|m| m.mode == HomeMode::Cloud && m.has_computer)
    }

    /// Of a camera: whether that holds for it (those that record straight to the cloud are ours).
    pub(crate) fn camera_fixed_from_here(self, ctx: Ctx, camera: &str) -> bool {
        self.fixed_from_here(ctx) && self.row(ctx).is_none_or(|m| !m.movable.iter().any(|c| c == camera))
    }

    /// Seen from outside, the home computer is offline (the server's last word).
    pub(crate) fn offline(self) -> bool {
        self.health.with(|h| h.as_ref().is_some_and(|h| !h.computer_online))
    }

    /// Why an owner action can't be done now, if it can't: (not connected, home offline).
    pub(crate) fn blocked(self, ctx: Ctx) -> Option<bool> {
        if !ctx.connected.get() {
            Some(true)
        } else if !self.cloud_only(ctx) && self.offline() {
            Some(false)
        } else {
            None
        }
    }
}
