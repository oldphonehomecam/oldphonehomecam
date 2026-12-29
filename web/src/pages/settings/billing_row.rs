//! Billing portal button in Settings (browser only — never shown inside the Android app).

use crate::actions::state::ctx::Ctx;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::go;
use crate::adapters::{android, http};
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;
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
    let show = move || {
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
                Err(e) => {
                    err.set(Some(reason_sentence(&e)));
                    busy.set(false);
                }
            }
        });
    };
    view! {
        <Show when=show>
            <li>
                <button type="button" class="bare srow" disabled=busy aria-busy=move || busy.get().to_string() on:click=open>
                    <span class="text">
                        <span class="title">{move || if busy.get() { w().billing.opening } else { w().billing.manage_billing }}</span>
                        <span class="sub">{w().billing.manage_billing_hint}</span>
                    </span>
                </button>
                <p class="field-error" role="alert">{move || err.get()}</p>
            </li>
        </Show>
    }
}
