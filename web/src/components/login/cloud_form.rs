//! The account's login, from outside.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::login::fields::LoginFields;
use crate::actions::passkeys::browser_answer::can_use_passkeys;
use crate::adapters::page;
use crate::adapters::page::{focus, focus_soon};
use crate::components::login::email_panel::{EmailPanel, EmailPanelKind};
use crate::components::login::fields::{code_field, email_field, password_field};
use crate::locales::{fill, w};
use leptos::prelude::*;

#[component]
pub(crate) fn CloudForm(on_done: Callback<()>, temporary: Callback<String>, page: bool) -> impl IntoView {
    let f = LoginFields::new(None);
    let panel = RwSignal::new(None::<EmailPanelKind>);
    let passkey = can_use_passkeys();
    let host = page::window().location().host().unwrap_or_default();
    request_animation_frame(|| {
        focus("#owner-email");
    });
    let back = move |_| {
        f.code_step.set(false);
        f.code.set(String::new());
        f.pw.set(String::new());
        f.err.set(None);
        focus_soon("#owner-pw");
    };
    view! {
        <form class="login-form" on:submit=move |e| { e.prevent_default(); f.submit(on_done, Some(temporary)); } novalidate>
            <Show when=move || f.code_step.get() fallback=move || view! { {email_field(f)}{password_field(f)} }>
                {code_field(f)}
            </Show>
            {f.messages()}
            {f.button()}
            {passkey.then(|| view! {
                <Show when=move || !f.code_step.get()>
                    <div class="actions">
                        <button type="button" class="secondary" id="passkey-go" disabled=move || f.held() on:click=move |_| f.passkey(on_done)>{w().auth.passkey_login}</button>
                    </div>
                </Show>
            })}
            <Show when=move || f.code_step.get() fallback=move || view! { <p class="hint">{fill(w().login.you_stay_logged_in_to, &[("host", &host)])}</p> }>
                <button type="button" class="quiet" on:click=back>{w().login.use_another_password}</button>
            </Show>
        </form>
        <div class="login-foot">
            {page.then(|| view! { <p class="hint at-home">{w().login.at_home_on_the_home}</p> })}
            {email_opener(f, panel, EmailPanelKind::Forgot, w().login.forgot_the_password)}
            {email_opener(f, panel, EmailPanelKind::Signup, w().auth.signup)}
        </div>
    }
}

/// "Forgot the password?" and "No account?" each open the email line under them, one at a time.
pub(crate) fn email_opener(
    f: LoginFields,
    panel: RwSignal<Option<EmailPanelKind>>,
    kind: EmailPanelKind,
    label: &'static str,
) -> impl IntoView {
    view! {
        <button type="button" class="quiet" aria-expanded=move || (panel.get() == Some(kind)).to_string()
            on:click=move |_| panel.update(|p| *p = if *p == Some(kind) { None } else { Some(kind) })>{label}</button>
        <Show when=move || panel.get() == Some(kind)>
            <EmailPanel kind=kind email=f.email.get_untracked() />
        </Show>
    }
}
