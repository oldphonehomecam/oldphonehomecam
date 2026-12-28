//! Tells the server which place a camera is in.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::settings::op::Op;
use crate::adapters::{clock, http};
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// Tell the server where a camera is: `to` a home by its id, or a new one by its name. `done`
/// gets that home's name; the list is read again.
pub(crate) fn say_place(
    ctx: Ctx,
    op: Op,
    home: HomeCtx,
    camera: String,
    to: Result<String, String>,
    done: impl FnOnce(String) + 'static,
) {
    let url = format!(
        "/api/homes/{}/cameras/{camera}/place",
        home.info.with_untracked(|s| s.id.clone())
    );
    let body = match to {
        Ok(id) => serde_json::json!({ "home": id }),
        Err(name) => serde_json::json!({ "new": name, "tz": clock::browser_tz() }),
    }
    .to_string();
    op.run(
        w().settings.save_failed,
        async move { http::fetch_method("POST", &url, Some(&body)).await },
        move |body| {
            let name = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v["name"].as_str().map(String::from))
                .unwrap_or_default();
            // answered: the question goes at once
            ctx.home_meta
                .update(|m| m.values_mut().for_each(|h| h.place_asks.retain(|a| a.camera != camera)));
            done(name);
            ctx.refresh();
            // a moved camera connects again: online by then
            spawn_local(async move {
                clock::sleep(4_000).await;
                ctx.refresh();
            });
        },
    );
}
