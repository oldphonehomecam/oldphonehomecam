//! The account's login, from outside (A1 Step 1 & Step 2).

use crate::actions::login::fields::LoginFields;
use crate::actions::login::what_for::what_for;
use crate::adapters::page::{focus, focus_soon};
use crate::adapters::passkey::options::can_use_passkeys;
use crate::components::login::auth_alts::AuthAlts;
use crate::components::login::fields::{code_field, email_field, password_field};
use crate::locales::w;
use leptos::prelude::*;

fn notice_class(msg: &'static str) -> &'static str {
    if msg == w().auth.reset_log_in_with_code {
        "auth-notice ok"
    } else if msg == w().watch.you_logged_out {
        "auth-notice"
    } else {
        "auth-notice warn"
    }
}

#[component]
pub(crate) fn CloudForm(
    email: RwSignal<String>,
    focus_target: &'static str,
    page: bool,
    notice: Signal<Option<&'static str>>,
    google: RwSignal<bool>,
    on_done: Callback<()>,
    temporary: Callback<(String, String)>,
    on_forgot: Callback<()>,
    on_signup: Callback<()>,
) -> impl IntoView {
    let f = LoginFields::with_email(None, email);
    let passkey = can_use_passkeys();
    request_animation_frame(move || {
        focus(focus_target);
    });
    let back = move || {
        f.code_step.set(false);
        f.code.set(String::new());
        f.pw.set(String::new());
        f.err.set(None);
        focus_soon("#owner-pw");
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" && f.code_step.get_untracked() {
            e.prevent_default();
            back();
        }
    };
    view! {
        <div on:keydown=keys>
            <Show when=move || f.code_step.get()>
                <button type="button" class="auth-back" on:click=move |_| back()>"‹ "{w().login.use_another_password}</button>
            </Show>
            {page.then(|| view! {
                <h1 id="page-title" tabindex="-1">{w().shared.log_in}</h1>
                {move || if f.code_step.get() {
                    view! { <p class="lead" id="code-line">{w().login.code_prompt}</p> }.into_any()
                } else if let Some(msg) = notice.get() {
                    view! { <div class=notice_class(msg) id="login-line"><p>{msg}</p></div> }.into_any()
                } else {
                    view! { <p class="lead" id="login-line">{what_for()}</p> }.into_any()
                }}
            })}
            <form class="login-form" on:submit=move |e| { e.prevent_default(); f.submit(on_done, Some(temporary)); } novalidate>
                <Show when=move || f.code_step.get() fallback=move || view! { {email_field(f)}{password_field(f, Some(on_forgot))} }>
                    {code_field(f, !page)}
                </Show>
                {f.messages()}
                {f.button()}
                <AuthAlts f=f passkey=passkey google=google on_done=on_done />
                <Show when=move || !f.code_step.get()>
                    <p class="hint auth-stay">{w().login.stays_logged_in}</p>
                </Show>
            </form>
            <Show when=move || !f.code_step.get()>
                <div class="login-foot">
                    <p class="auth-prompt">
                        <span>{w().login.no_account_prompt}</span>
                        <button type="button" class="quiet" id="signup-open" on:click=move |_| on_signup.run(())>{w().login.make_free_one}</button>
                    </p>
                    {page.then(|| view! { <p class="hint at-home">{w().login.at_home_hint}</p> })}
                </div>
            </Show>
        </div>
    }
}
