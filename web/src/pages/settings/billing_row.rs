//! Billing portal button in Settings (browser only — never shown inside the Android app).

use crate::actions::state::ctx::Ctx;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::go;
use crate::adapters::{android, http};
use crate::components::icon;
use crate::locales::w;
use crate::models::failure::Failure;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use protocol::Reason;
use protocol::answers::Plan;
use serde::Deserialize;

#[derive(Deserialize)]
struct Portal {
    url: String,
}

#[component]
pub(crate) fn BillingRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let busy = RwSignal::new(false);
    let err = RwSignal::new(None::<String>);
    let show_upgrade =
        move || !android::in_app() && !ctx.lan.get() && ctx.account.with(|a| matches!(a.plan, Some(Plan::Free)));
    let show_portal = move || {
        !android::in_app()
            && !ctx.lan.get()
            && ctx
                .account
                .with(|a| matches!(a.plan, Some(Plan::Basic | Plan::Plus | Plan::ReadOnly)))
    };
    let open = move |_| {
        if busy.get_untracked() {
            return;
        }
        err.set(None);
        busy.set(true);
        spawn_local(async move {
            match http::read::<Portal>("POST", "/api/billing/portal", None).await {
                Ok(p) => go(&p.url),
                Err(Failure::Refused(Reason::Failed { .. })) => {
                    let _ = err.try_set(Some(w().billing.portal_failed.into()));
                    let _ = busy.try_set(false);
                }
                Err(e) => {
                    let _ = err.try_set(Some(reason_sentence(&e)));
                    let _ = busy.try_set(false);
                }
            }
        });
    };
    view! {
        <Show when=show_upgrade>
            <li>
                <A href="/signup" attr:class="srow">
                    <span class="text">
                        <span class="title">{w().billing.upgrade_plan}</span>
                        <span class="sub">{w().billing.upgrade_plan_hint}</span>
                    </span>
                    <span class="chev muted-ico">{icon::next()}</span>
                </A>
            </li>
        </Show>
        <Show when=show_portal>
            <li>
                <button type="button" class="bare srow" disabled=busy aria-busy=move || busy.get().to_string() on:click=open>
                    <span class="text">
                        <span class="title">{move || if busy.get() { w().billing.opening_billing } else { w().billing.manage_billing }}</span>
                        <span class="sub">{w().billing.manage_billing_hint}</span>
                    </span>
                    <span class="chev muted-ico">{icon::external()}</span>
                </button>
                <Show when=move || err.with(Option::is_some)>
                    <p class="field-error" role="alert">{move || err.get()}</p>
                </Show>
            </li>
        </Show>
    }
}
