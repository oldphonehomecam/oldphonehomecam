//! The login form's fields and button, the same in the page and the panel.

use crate::actions::login::fields::LoginFields;
use crate::locales::w;
use leptos::prelude::*;

impl LoginFields {
    pub(crate) fn button(self) -> impl IntoView {
        view! {
            <button type="submit" id="owner-go" disabled=move || self.held()
                aria-busy=move || self.password_busy().to_string() aria-describedby="owner-wait">
                {move || if self.password_busy() { w().login.logging_in } else { w().shared.log_in }}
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

/// The password, with inline Show / Hide, optional "Forgot the password?" link, and Caps Lock hint.
pub(crate) fn password_field(f: LoginFields, forgot: Option<Callback<()>>) -> impl IntoView {
    let at_home = f.at_home.is_some();
    let caps = move |e: leptos::ev::KeyboardEvent| f.caps.set(e.get_modifier_state("CapsLock"));
    view! {
        {at_home.then(|| view! { <input class="sr" type="text" name="username" autocomplete="username" value="owner" readonly tabindex="-1" aria-hidden="true" /> })}
        <div class="field">
            <div class="field-head">
                <label for="owner-pw">{if at_home { w().login.owner_password } else { w().shared.password }}</label>
                {forgot.map(|cb| view! {
                    <button type="button" class="field-link" id="forgot-open" on:click=move |_| cb.run(())>
                        {w().login.forgot_the_password}
                    </button>
                })}
            </div>
            <div class="pw-box">
                <input id="owner-pw" type=move || if f.shown.get() { "text" } else { "password" } name="password"
                    autocomplete="current-password" autocapitalize="none" spellcheck="false"
                    readonly=move || f.is_busy() aria-invalid=move || f.invalid(false)
                    aria-describedby="owner-caps owner-err owner-wait"
                    prop:value=move || f.pw.get() on:input=move |e| f.pw.set(event_target_value(&e))
                    on:keydown=caps on:keyup=caps on:blur=move |_| f.caps.set(false) />
                <button type="button" class="pw-toggle" aria-pressed=move || f.shown.get().to_string()
                    aria-controls="owner-pw" on:click=move |_| f.shown.update(|s| *s = !*s)>
                    {move || if f.shown.get() { w().login.hide } else { w().login.show }}
                </button>
            </div>
            <p class="hint" id="owner-caps">{move || if f.caps.get() { w().login.caps_lock_is_on } else { "" }}</p>
        </div>
    }
}

pub(crate) fn code_field(f: LoginFields, show_hint: bool) -> impl IntoView {
    view! {
        <div class="field">
            <label for="owner-code">{w().login.code}</label>
            {show_hint.then(|| view! { <p class="hint" id="code-line">{w().login.code_prompt}</p> })}
            <input id="owner-code" class="code" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9]*"
                maxlength="7" placeholder="000 000" readonly=move || f.is_busy() aria-invalid=move || f.invalid(true)
                aria-describedby="code-line owner-err owner-wait"
                prop:value=move || f.code.get() on:input=move |e| f.code.set(event_target_value(&e)) />
        </div>
    }
}

pub(crate) fn email_field(f: LoginFields) -> impl IntoView {
    view! {
        <div class="field">
            <label for="owner-email">{w().auth.email}</label>
            <input id="owner-email" type="email" name="username" autocomplete="username" autocapitalize="none"
                spellcheck="false" readonly=move || f.is_busy() aria-invalid=move || f.email_invalid()
                aria-describedby="owner-email-err"
                prop:value=move || f.email.get() on:input=move |e| f.email.set(event_target_value(&e)) />
            <p class="field-error" id="owner-email-err" role="alert">{move || f.email_error()}</p>
        </div>
    }
}
