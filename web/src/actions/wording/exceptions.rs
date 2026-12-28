//! What's out of the ordinary with a camera, in short.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::state::computer_offline::computer_offline;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::times::since;
use crate::locales::{fill, w};
use domain::Camera;
use leptos::prelude::*;

/// A camera that isn't there, in short: "offline since 10:24", "put away", "hasn't connected yet"; none while
/// it's fine, or while we can't know.
pub(crate) fn exception(ctx: Ctx, home: HomeCtx, c: &Camera, heading: bool) -> Option<String> {
    if c.pending {
        return Some(
            if heading {
                w().tiles.wants_to_join_heading
            } else {
                w().tiles.camera_wants_to_join
            }
            .into(),
        );
    }
    if c.settings.retired {
        return Some(
            if heading {
                w().tiles.put_away_heading
            } else {
                w().tiles.put_away
            }
            .into(),
        );
    }
    if c.online || !ctx.connected.get() || !ctx.fresh.get() {
        return None;
    }
    if ctx.joined.with(|j| j.contains(&c.id)) {
        return Some(
            if heading {
                w().tiles.joining_heading
            } else {
                w().tiles.joining
            }
            .into(),
        );
    }
    Some(if computer_offline(ctx, home).is_some() {
        if heading {
            w().tiles.home_offline_heading
        } else {
            w().tiles.home_offline
        }
        .into()
    } else if c.seen > 0 {
        fill(
            if heading {
                w().tiles.offline_since_heading
            } else {
                w().tiles.offline_since
            },
            &[("time", &since(c.seen, &home.tz()))],
        )
    } else {
        if heading {
            w().tiles.never_connected_heading
        } else {
            w().tiles.never_connected
        }
        .into()
    })
}
