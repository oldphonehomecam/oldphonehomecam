//! The things to check, one by one.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::checks::how_current::Current;
use crate::actions::checks::open_checks::Checks;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::adapters::android;
use crate::components::sign::sign;
use crate::locales::{fill, w};
use crate::models::problem::{Lead, Problem};
use leptos::prelude::*;

pub(crate) fn state_row(ctx: Ctx, home: HomeCtx, (kind, headline, line, again): Current) -> impl IntoView {
    view! {
        <li class=format!("problem {kind}")>
            <span class="ico">{sign(kind)}</span>
            <div>
                <h3>{headline}</h3>
                {(!line.is_empty()).then(|| view! { <p>{line}</p> })}
                {again.then(|| view! { <button type="button" class="quiet" on:click=move |_| home.load_health(ctx)>{w().health.try_now}</button> })}
            </div>
        </li>
    }
}

pub(crate) fn problem_row(ctx: Ctx, n: Checks, open_camera: Callback<String>, p: Problem) -> impl IntoView {
    view! {
        <li class=if p.broken { "problem bad" } else { "problem todo" }>
            <span class="ico">{sign(if p.broken { "bad" } else { "todo" })}</span>
            <div>
                <h3>{p.headline}</h3>
                {(!p.detail.is_empty()).then(|| view! { <p>{p.detail}</p> })}
                {(!p.todo.is_empty()).then(|| view! { <p>{p.todo}</p> })}
                {lead_to(ctx, n, open_camera, p.lead)}
            </div>
        </li>
    }
}

/// The button that leads to where a problem is solved.
pub(crate) fn lead_to(ctx: Ctx, n: Checks, open_camera: Callback<String>, l: Lead) -> Option<AnyView> {
    match l {
        Lead::Camera(id) => {
            let name = n.home.info.with_untracked(|s| s.cameras.iter().find(|c| c.id == id).map(|c| c.name.clone()))?;
            Some(view! { <button type="button" class="quiet" on:click=move |_| { n.sheet.close(); let id = id.clone(); set_timeout(move || open_camera.run(id.clone()), std::time::Duration::from_millis(60)); }>{fill(w().health.open, &[("name", &name)])}</button> }.into_any())
        }
        Lead::Kept if ctx.owner.get() => Some(view! { <a class="button quiet" href=format!("{}#kept", android::settings_url())>{w().health.how_long_videos_are_kept}</a> }.into_any()),
        Lead::Kept => Some(view! { <p class="hint">{w().health.the_owner_can_change_this}</p> }.into_any()),
        Lead::Nowhere => None,
    }
}
