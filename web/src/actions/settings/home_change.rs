//! Changes a home's name or time zone.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::settings::op::Op;
use crate::adapters::http;
use crate::locales::{fill, w};
use leptos::prelude::*;
use leptos::task::spawn_local;

pub(crate) fn home_url(home: HomeCtx, rest: &str) -> String {
    format!("/api/homes/{}{rest}", home.info.with_untracked(|s| s.id.clone()))
}

pub(crate) fn home_row_title(home: HomeCtx, several: bool, title: &str, title_with_home: &str) -> String {
    if several {
        fill(title_with_home, &[("home", &home.info.with(|s| s.name.clone()))])
    } else {
        title.into()
    }
}

/// Change a home's name or time zone, at once.
pub(crate) fn patch_home(ctx: Ctx, home: HomeCtx, op: Op, name: &str, tz: &str, done: &'static str) {
    let (url, body) = (
        home_url(home, ""),
        serde_json::json!({ "name": name, "tz": tz }).to_string(),
    );
    op.run(
        w().settings.save_failed,
        async move { http::fetch_method("PATCH", &url, Some(&body)).await },
        move |_| {
            ctx.frame.say(done, false);
            spawn_local(async move {
                ctx.reload().await;
            });
        },
    );
}
