//! Step 1 (copyable key) and Step 2 (6-digit verify form) for home computer TOTP setup (B4).

use crate::actions::frame::Frame;
use crate::adapters::copy_text::try_copy_text;
use crate::adapters::page::focus_soon;
use crate::locales::{rich, w};
use crate::services::code_format::{group_secret, totp_digits};
use leptos::prelude::*;
use std::time::Duration;

pub(crate) fn lost_phone_hint() -> impl IntoView {
    view! {
        <p class="hint totp-recover">{rich(w().settings_page.home_code_lost_phone, |k| {
            (k == "cmd").then(|| view! { <code>"./install.sh password"</code> }.into_any())
        })}</p>
    }
}

#[component]
pub(crate) fn HomeTotpSetup(
    secret: String,
    busy: RwSignal<bool>,
    err: RwSignal<Option<String>>,
    on_enable: Callback<String>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let frame = expect_context::<Frame>();
    let code = RwSignal::new(String::new());
    let copied = RwSignal::new(false);
    let manual_copy = RwSignal::new(false);
    let grouped = group_secret(&secret);
    let raw_secret = StoredValue::new(secret);

    let copy_key = move |_| {
        let raw = raw_secret.get_value();
        if try_copy_text(&raw) {
            manual_copy.set(false);
            copied.set(true);
            frame.say(w().settings_page.home_code_copied_sr, false);
            set_timeout(
                move || {
                    let _ = copied.try_set(false);
                },
                Duration::from_secs(3),
            );
        } else {
            manual_copy.set(true);
        }
    };

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let digits = totp_digits(&code.get_untracked());
        if digits.len() != 6 {
            err.set(Some(w().login.type_the_6_digit_code.into()));
            focus_soon("#home-totp-code");
            return;
        }
        on_enable.run(digits);
    };

    view! {
        <div class="totp-setup">
            <p class="totp-step">{w().settings_page.home_code_step1}</p>
            <div class="totp-key-box">
                <code class="totp-key" id="home-totp-key">{grouped}</code>
                <div class="actions">
                    <button type="button" class="secondary" on:click=copy_key>
                        {move || if copied.get() { format!("✓ {}", w().settings_page.copied) } else { w().settings_page.home_code_copy_key.into() }}
                    </button>
                </div>
                <Show when=move || manual_copy.get()>
                    <p class="hint" role="status">{w().settings_page.home_code_copy_manual}</p>
                </Show>
            </div>
            <form class="totp-form" novalidate on:submit=submit>
                <div class="field">
                    <label for="home-totp-code">{w().settings_page.home_code_step2}</label>
                    <input id="home-totp-code" class="totp-input" type="text" inputmode="numeric"
                        autocomplete="one-time-code" maxlength="7" placeholder="000 000" readonly=busy
                        aria-invalid=move || err.with(Option::is_some).to_string() aria-describedby="home-totp-err"
                        prop:value=move || code.get()
                        on:input=move |e| { code.set(event_target_value(&e)); err.set(None); } />
                </div>
                <div class="actions">
                    <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>
                        {move || if busy.get() { w().settings_page.home_code_confirming } else { w().auth.home_code_confirm }}
                    </button>
                    <button type="button" class="quiet" disabled=busy on:click=move |_| on_cancel.run(())>
                        {w().shared.cancel}
                    </button>
                </div>
            </form>
            {lost_phone_hint()}
        </div>
    }
}
