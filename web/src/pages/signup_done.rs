//! Confirmation page after Stripe Checkout (`/signup/done`).

use crate::adapters::address::param;
use crate::locales::w;
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub(crate) fn SignupDonePage() -> impl IntoView {
    let is_trial = param("trial").as_deref() != Some("0");
    view! {
        <div class="login-page">
            <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
            <h1>{if is_trial { w().billing.done_trial } else { w().billing.done_paid }}</h1>
            <p class="lead">{w().billing.done_detail}</p>
            <A href="/watch" attr:class="button">{w().shared.log_in}</A>
        </div>
    }
}
