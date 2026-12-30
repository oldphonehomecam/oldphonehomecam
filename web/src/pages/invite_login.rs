//! The "Log in" tab form inside `/invite` (without the irrelevant home-Wi-Fi hint).

use crate::actions::login::fields::LoginFields;
use crate::adapters::page::focus_soon;
use crate::components::login::fields::{code_field, email_field, password_field};
use crate::locales::w;
use leptos::prelude::*;

pub(crate) fn invite_login_tab(
    f: LoginFields,
    passkey: bool,
    on_done: Callback<()>,
    got_temp: Callback<(String, String)>,
    on_forgot: Callback<()>,
) -> AnyView {
    let back = move |_| {
        f.code_step.set(false);
        f.code.set(String::new());
        f.err.set(None);
        focus_soon("#owner-pw");
    };
    view! {
        <Show when=move || f.code_step.get()>
            <button type="button" class="auth-back" on:click=back>"‹ "{w().login.use_another_password}</button>
        </Show>
        <form class="login-form" novalidate on:submit=move |e| { e.prevent_default(); f.submit(on_done, Some(got_temp)); }>
            <Show when=move || f.code_step.get() fallback=move || view! { {email_field(f)}{password_field(f, Some(on_forgot))} }>
                {code_field(f, true)}
            </Show>
            {f.messages()}{f.button()}
            <Show when=move || !f.code_step.get() && passkey>
                <div class="auth-alts">
                    <button type="button" class="secondary auth-full" disabled=move || f.held()
                        aria-busy=move || f.passkey_busy().to_string() on:click=move |_| f.passkey(on_done)>
                        {move || if f.passkey_busy() { w().login.waiting_for_passkey } else { w().auth.passkey_login }}
                    </button>
                </div>
            </Show>
            <Show when=move || !f.code_step.get()><p class="hint auth-stay">{w().login.stays_logged_in}</p></Show>
        </form>
    }
    .into_any()
}
