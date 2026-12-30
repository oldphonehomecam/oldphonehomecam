//! The home computer's owner password and account-login form (B1).

use crate::actions::login::fields::LoginFields;
use crate::actions::state::ctx::Ctx;
use crate::adapters::page::focus_soon;
use crate::adapters::storage;
use crate::components::icon;
use crate::components::login::auth_shell::start_owner_cloud_login;
use crate::components::login::fields::{code_field, password_field};
use crate::components::login::owner_panel::{card_title, home_badge};
use crate::locales::{rich, w};
use leptos::prelude::*;

#[component]
pub(crate) fn OwnerForm(
    page: bool,
    cloud_login: RwSignal<bool>,
    home_name: Memo<String>,
    on_done: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let f = LoginFields::new(Some(expect_context::<Ctx>()));
    let handoff_err = RwSignal::new(storage::tab_take("hc_home_auth_err").is_some());
    let (cloud_busy, cloud_err) = (RwSignal::new(false), RwSignal::new(None::<&'static str>));
    let title = Signal::derive(move || {
        if f.code_step.get() {
            w().login.enter_6_digit_code
        } else {
            w().page.owner_log_in
        }
    });
    let back_to_pw = move |_| {
        f.code_step.set(false);
        f.code.set(String::new());
        f.pw.set(String::new());
        f.err.set(None);
        cloud_err.set(None);
        focus_soon("#owner-pw");
    };
    let via_account = move |_| {
        if cloud_busy.get_untracked() || f.is_busy() {
            return;
        }
        handoff_err.set(false);
        cloud_err.set(None);
        cloud_busy.set(true);
        start_owner_cloud_login(cloud_busy, cloud_err);
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if cloud_busy.get_untracked() {
            return;
        }
        handoff_err.set(false);
        cloud_err.set(None);
        f.submit(on_done, None);
    };
    view! {
        {home_badge(home_name)}
        {card_title(page, title)}
        {move || if f.code_step.get() {
            view! { <p class="lead" id="code-line">{w().login.code_prompt}</p> }.into_any()
        } else {
            view! { <p class="lead">{w().login.owner_hint}</p> }.into_any()
        }}
        <Show when=move || handoff_err.get() && !f.code_step.get()>
            <div class="auth-notice warn auth-notice-icon" role="alert"><span class="notice-ico">{icon::offline()}</span><p>{w().login.account_login_unfinished}</p></div>
        </Show>
        <form class="login-form" on:submit=submit novalidate>
            <Show when=move || f.code_step.get() fallback=move || view! { {password_field(f, None)} }>{code_field(f, false)}</Show>
            {f.messages()}
            {move || cloud_err.get().map(|e| view! { <p class="field-error" role="alert">{e}</p> })}
            {f.button()}
            <Show when=move || f.code_step.get()>
                <button type="button" class="quiet auth-full-quiet" on:click=back_to_pw>"‹ "{w().login.back}</button>
            </Show>
        </form>
        <Show when=move || cloud_login.get() && !f.code_step.get()>
            <div class="auth-or"><span>{w().login.or_}</span></div>
            <div class="auth-alts">
                <button type="button" class="secondary" disabled=move || cloud_busy.get() || f.is_busy() aria-busy=move || cloud_busy.get().to_string() on:click=via_account>
                    {move || if cloud_busy.get() { w().login.opening_account_login } else { w().auth.log_in_with_account }}
                </button>
                <p class="hint auth-alt-hint">{w().login.account_login_hint}</p>
            </div>
        </Show>
        <Show when=move || !f.code_step.get()>
            <p class="hint owner-recover">{move || rich(if cloud_login.get() { w().login.owner_forgot_linked } else { w().login.owner_forgot }, |k| (k == "cmd").then(|| view! { <code>"./install.sh password"</code> }.into_any()))}</p>
        </Show>
        {(!page).then(|| view! { <div class="auth-foot-center"><button type="button" class="quiet auth-full-quiet" on:click=move |_| on_cancel.run(())>{w().shared.close}</button></div> })}
    }
}
