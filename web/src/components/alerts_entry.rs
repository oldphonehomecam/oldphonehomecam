//! Watch page entry link for Alerts: shown only on paid cloud homes (and family of one).

use leptos::prelude::*;
use leptos_router::components::A;
use protocol::answers::Plan;

use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::address::uri_part;
use crate::locales::w;

/// Paid-home link to `/alerts?home_id=<id>`. Hidden on free and local-Wi-Fi homes (Play Store rule).
#[component]
pub(crate) fn AlertsLine(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let show = move || {
        !ctx.lan.get()
            && (home.row(ctx).is_some_and(|r| r.family)
                || ctx
                    .account
                    .with(|a| matches!(a.plan, Some(Plan::Basic | Plan::Plus | Plan::ReadOnly))))
    };
    let href = move || format!("/alerts?home_id={}", uri_part(&home.info.with(|s| s.id.clone())));
    view! {
        <Show when=show>
            <A href=href attr:class="alerts-entry">
                <span>{w().alerts.watch_link}</span>
                <span aria-hidden="true">"→"</span>
            </A>
        </Show>
    }
}
