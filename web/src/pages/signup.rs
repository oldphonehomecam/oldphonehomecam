//! Cloud plan sign-up (`/signup`): pick monthly or yearly, cloud or linked home, and continue to Stripe.

use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::go;
use crate::adapters::http;
use crate::adapters::me::me;
use crate::locales::{lang, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

#[derive(Deserialize)]
struct Checkout {
    url: String,
}

#[component]
pub(crate) fn SignupPage() -> impl IntoView {
    let cloud = RwSignal::new(None::<bool>);
    let email = RwSignal::new(String::new());
    let mode = RwSignal::new("cloud");
    let interval = RwSignal::new("month");
    let busy = RwSignal::new(false);
    let err = RwSignal::new(None::<String>);

    spawn_local(async move {
        match me().await {
            Ok(m) if m.at_home() => {
                cloud.try_set(Some(false));
            }
            Ok(m) => {
                if let Some(a) = m.account() {
                    email.try_set(a.email.clone());
                }
                cloud.try_set(Some(true));
            }
            Err(_) => {
                cloud.try_set(Some(true));
            }
        }
    });

    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let addr = email.get_untracked();
        if busy.get_untracked() || addr.trim().is_empty() {
            if addr.trim().is_empty() {
                err.set(Some(w().billing.email_needed.into()));
            }
            return;
        }
        err.set(None);
        busy.set(true);
        let (m, iv) = (mode.get_untracked(), interval.get_untracked());
        let l = lang().code();
        spawn_local(async move {
            let body = serde_json::json!({ "email": addr, "interval": iv, "mode": m, "lang": l });
            match http::read::<Checkout>("POST", "/api/billing/checkout", Some(body)).await {
                Ok(c) => go(&c.url),
                Err(e) => {
                    err.set(Some(reason_sentence(&e)));
                    busy.set(false);
                }
            }
        });
    };

    move || {
        match cloud.get() {
        None => ().into_any(),
        Some(false) => w().page.route_not_found.into_any(),
        Some(true) => view! {
            <div class="login-page">
                <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
                <h1>{w().billing.title}</h1>
                <p class="lead">{w().billing.lead}</p>
                <form novalidate on:submit=submit>
                    <fieldset class="field">
                        <legend>{w().billing.mode_label}</legend>
                        <label><input type="radio" name="mode" checked=move || mode.get() == "cloud" on:change=move |_| mode.set("cloud") />" "<strong>{w().billing.mode_cloud}</strong>" — "{w().billing.mode_cloud_hint}</label>
                        <label><input type="radio" name="mode" checked=move || mode.get() == "linked" on:change=move |_| mode.set("linked") />" "<strong>{w().billing.mode_linked}</strong>" — "{w().billing.mode_linked_hint}</label>
                    </fieldset>
                    <fieldset class="field">
                        <legend>{w().billing.interval_label}</legend>
                        <label><input type="radio" name="iv" checked=move || interval.get() == "month" on:change=move |_| interval.set("month") />" "{w().billing.monthly}</label>
                        <label><input type="radio" name="iv" checked=move || interval.get() == "year" on:change=move |_| interval.set("year") />" "{w().billing.yearly}</label>
                    </fieldset>
                    <div class="field">
                        <label for="signup-email">{w().billing.email_label}</label>
                        <input id="signup-email" type="email" autocomplete="email" prop:value=move || email.get()
                            on:input=move |e| { email.set(event_target_value(&e)); err.set(None); } />
                        <p class="field-error" role="alert">{move || err.get()}</p>
                    </div>
                    <p class="hint">{w().billing.trial_note}</p>
                    <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>
                        {move || if busy.get() { w().billing.opening } else { w().billing.go }}
                    </button>
                </form>
            </div>
        }.into_any(),
    }
    }
}
