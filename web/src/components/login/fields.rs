//! The login form's fields and button, the same in the page and the panel.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::login::fields::LoginFields;
use crate::locales::w;
use leptos::prelude::*;

impl LoginFields {
    pub(crate) fn button(self) -> impl IntoView {
        view! {
            <button type="submit" id="owner-go" disabled=move || self.held()
                aria-busy=move || if self.busy.get() { "true" } else { "false" } aria-describedby="owner-wait">
                {move || if self.busy.get() { w().login.logging_in } else { w().shared.log_in }}
            </button>
        }
    }

    /// The two message lines: the error (an alert) and the wait (counted quietly; said by
    /// [`Self::start_wait`]).
    pub(crate) fn messages(self) -> impl IntoView {
        view! {
            <p class="field-error" id="owner-err" role="alert">{move || self.error()}</p>
            <p class="field-error" id="owner-wait" class:over=move || self.wait.get() == 0 >{move || self.wait_text()}</p>
        }
    }
}

/// The password, with Show / Hide, the Caps Lock hint, and the name password managers keep it under.
pub(crate) fn password_field(f: LoginFields) -> impl IntoView {
    let at_home = f.at_home.is_some();
    let caps = move |e: leptos::ev::KeyboardEvent| f.caps.set(e.get_modifier_state("CapsLock"));
    view! {
        {at_home.then(|| view! { <input class="sr" type="text" name="username" autocomplete="username" value="owner" readonly tabindex="-1" aria-hidden="true" /> })}
        <div class="field">
            <label for="owner-pw">{if at_home { w().login.owner_password } else { w().shared.password }}</label>
            <div class="pwrow">
                <input id="owner-pw" type=move || if f.shown.get() { "text" } else { "password" } name="password" autocomplete="current-password"
                    autocapitalize="none" spellcheck="false" readonly=move || f.busy.get() aria-invalid=move || f.invalid(false)
                    aria-describedby="owner-pw-hint owner-caps owner-err owner-wait"
                    prop:value=move || f.pw.get() on:input=move |e| f.pw.set(event_target_value(&e))
                    on:keydown=caps on:keyup=caps on:blur=move |_| f.caps.set(false) />
                <button type="button" class="quiet show" aria-pressed=move || if f.shown.get() { "true" } else { "false" } aria-controls="owner-pw"
                    on:click=move |_| f.shown.update(|s| *s = !*s)>{move || if f.shown.get() { w().login.hide } else { w().login.show }}</button>
            </div>
            <p class="hint" id="owner-caps">{move || if f.caps.get() { w().login.caps_lock_is_on } else { "" }}</p>
        </div>
    }
}

pub(crate) fn code_field(f: LoginFields) -> impl IntoView {
    view! {
        <div class="field">
            <label for="owner-code">{w().login.code}</label>
            <p class="hint" id="owner-code-hint">{w().login.code_prompt}</p>
            <input id="owner-code" class="code" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9]*" maxlength="7"
                readonly=move || f.busy.get() aria-invalid=move || f.invalid(true) aria-describedby="owner-code-hint owner-err owner-wait"
                prop:value=move || f.code.get() on:input=move |e| f.code.set(event_target_value(&e)) />
        </div>
    }
}

pub(crate) fn email_field(f: LoginFields) -> impl IntoView {
    view! {
        <div class="field">
            <label for="owner-email">{w().auth.email}</label>
            <input id="owner-email" type="email" name="username" autocomplete="username" autocapitalize="none" spellcheck="false"
                readonly=move || f.busy.get() aria-invalid=move || f.email_invalid() aria-describedby="owner-err"
                prop:value=move || f.email.get() on:input=move |e| f.email.set(event_target_value(&e)) />
        </div>
    }
}
