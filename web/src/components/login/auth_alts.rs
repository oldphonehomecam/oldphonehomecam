//! Secondary sign-in methods under the "or" divider on A1: Passkey and Google.

use crate::actions::login::fields::LoginFields;
use crate::adapters::http;
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

#[derive(Deserialize)]
struct Providers {
    #[serde(default)]
    google: bool,
}

/// Ask the server once whether Google sign-in is enabled.
pub(crate) fn google_enabled() -> RwSignal<bool> {
    let google = RwSignal::new(false);
    spawn_local(async move {
        if let Ok(p) = http::read::<Providers>("GET", "/api/auth/providers", None).await {
            google.try_set(p.google);
        }
    });
    google
}

#[component]
pub(crate) fn GoogleAlt(busy: RwSignal<bool>) -> impl IntoView {
    view! {
        <div class="auth-or" aria-hidden="true"><span>{w().login.or_}</span></div>
        <div class="auth-alts">
            <a class="button secondary" class:disabled=busy rel="external" href="/api/auth/google/start"
                aria-disabled=move || busy.get().then_some("true") tabindex=move || busy.get().then_some("-1")
                on:click=move |e| if busy.get_untracked() { e.prevent_default(); }>
                {w().auth.google_login}
            </a>
        </div>
    }
}

#[component]
pub(crate) fn AuthAlts(f: LoginFields, passkey: bool, google: RwSignal<bool>, on_done: Callback<()>) -> impl IntoView {
    view! {
        <Show when=move || !f.code_step.get() && (passkey || google.get())>
            <div class="auth-or" aria-hidden="true"><span>{w().login.or_}</span></div>
            <div class="auth-alts">
                {passkey.then(|| view! {
                    <button type="button" class="secondary" id="passkey-go" disabled=move || f.held()
                        aria-busy=move || f.passkey_busy().to_string() on:click=move |_| f.passkey(on_done)>
                        {move || if f.passkey_busy() { w().login.waiting_for_passkey } else { w().auth.passkey_login }}
                    </button>
                })}
                <Show when=move || google.get()>
                    <a class="button secondary" class:disabled=move || f.held() rel="external" href="/api/auth/google/start"
                        aria-disabled=move || f.held().then_some("true") tabindex=move || f.held().then_some("-1")
                        on:click=move |e| if f.held() { e.prevent_default(); }>
                        {w().auth.google_login}
                    </a>
                </Show>
            </div>
        </Show>
    }
}
