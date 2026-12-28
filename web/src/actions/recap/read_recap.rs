//! What the server made of a home's day: read, and kept for the next time.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::cache;
use crate::models::failure::Failure;
use crate::models::res::Res;
use domain::{CameraRecap, DayRecap};
use leptos::prelude::*;
use protocol::Query;

/// Ask the server for a home's day; `None` when it has none (or isn't a server).
pub(crate) async fn read_recap(ctx: Ctx, home_id: String, day: String) -> Res<Option<DayRecap>> {
    let c = ctx.client_soon().await.ok_or(Failure::Unreachable)?;
    let key = cache::recap_key(&home_id, &day);
    let r = c.query::<Option<DayRecap>>(Query::DayRecap { home_id, day }).await?;
    if r.is_some() {
        cache::put(&key, &r);
    }
    Ok(r)
}

/// The recap this browser saw last time.
pub(crate) fn kept_recap(home_id: &str, day: &str) -> Option<DayRecap> {
    cache::get::<Option<DayRecap>>(&cache::recap_key(home_id, day))?.1
}

/// The last finished day whose page was opened in this browser, by home.
pub(crate) fn seen_key(home_id: &str) -> String {
    format!("hc_recap:{home_id}")
}

/// The recap's cameras whose gaps say something: one that keeps no pictures between videos has one in
/// every quiet half hour.
pub(crate) fn known_gaps(home: HomeCtx, r: &DayRecap) -> Vec<&CameraRecap> {
    r.cameras
        .iter()
        .filter(|c| {
            home.info.with(|s| {
                s.cameras
                    .iter()
                    .find(|x| x.id == c.camera)
                    .is_none_or(|x| x.settings.between != domain::Between::Nothing)
            })
        })
        .collect()
}
