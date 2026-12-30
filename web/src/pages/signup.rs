//! Cloud plan sign-up (`/signup`): Billing cards, Setup mode, Email or Account card, and Stripe checkout.

use crate::adapters::android;
use crate::adapters::interval::Interval;
use crate::adapters::page::focus_soon;
use crate::components::login::auth_shell::auth_skeleton;
use crate::locales::{fill, w};
use crate::pages::signup_api::{load_signup_me, start_checkout};
use crate::pages::signup_cards::{BillingCards, ModeCards, signup_shell};
use crate::services::account_answers::valid_email;
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub(crate) fn SignupPage() -> impl IntoView {
    if android::in_app() {
        return w().page.route_not_found.into_any();
    }
    let (cloud, logged_email) = (RwSignal::new(None::<bool>), RwSignal::new(None::<String>));
    let (email, mode, interval) = (
        RwSignal::new(String::new()),
        RwSignal::new("cloud"),
        RwSignal::new("month"),
    );
    let (busy, wait, err) = (RwSignal::new(false), RwSignal::new(0u64), RwSignal::new(None::<String>));
    let timer = StoredValue::new_local(None::<Interval>);
    let _back = window_event_listener(leptos::ev::pageshow, move |_| busy.set(false));
    on_cleanup(move || timer.set_value(None));
    load_signup_me(cloud, email, logged_email);
    let start_wait = move |secs: u64| {
        wait.set(secs);
        timer.set_value(Some(Interval::new(1000, move || {
            wait.update(|w| *w = w.saturating_sub(1));
            if wait.get_untracked() == 0 {
                timer.set_value(None);
            }
        })));
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() || wait.get_untracked() > 0 {
            return;
        }
        let addr = email.get_untracked().trim().to_string();
        if !valid_email(&addr) {
            err.set(Some(w().billing.email_needed.into()));
            return focus_soon("#signup-email");
        }
        err.set(None);
        busy.set(true);
        start_checkout(
            addr,
            interval.get_untracked(),
            mode.get_untracked(),
            busy,
            err,
            start_wait,
        );
    };
    let b = &w().billing;
    view! {
        {move || match cloud.get() {
            None => signup_shell(auth_skeleton()),
            Some(false) => w().page.route_not_found.into_any(),
            Some(true) => signup_shell(view! {
                <h1 id="page-title" tabindex="-1">{b.title}</h1>
                <p class="lead">{b.lead}</p>
                <form class="login-form" novalidate on:submit=submit>
                    <BillingCards interval=interval /><ModeCards mode=mode />
                    {move || match logged_email.get() {
                        Some(addr) => view! {
                            <div class="signup-account">
                                <span class="signup-account-label">{b.account_label}</span>
                                <span class="signup-account-email">{addr}</span>
                                <span class="signup-account-note">{b.upgrading_short}</span>
                            </div>
                        }.into_any(),
                        None => view! {
                            <div class="field">
                                <label for="signup-email">{b.email_label}</label>
                                <input id="signup-email" type="email" autocomplete="email" autocapitalize="none" spellcheck="false"
                                    placeholder=b.email_placeholder aria-invalid=move || err.with(Option::is_some).to_string()
                                    aria-describedby="signup-err" prop:value=move || email.get()
                                    on:input=move |e| { email.set(event_target_value(&e)); err.set(None); } />
                            </div>
                        }.into_any(),
                    }}
                    <p class="field-error" id="signup-err" role="alert">{move || err.get()}</p>
                    <Show when=move || wait.get() != 0><p class="hint" role="status">{move || fill(b.rate_wait, &[("s", &wait.get())])}</p></Show>
                    <p class="signup-reassure">{b.reassurance}</p>
                    <button type="submit" disabled=move || busy.get() || wait.get() != 0 aria-busy=move || busy.get().to_string()>
                        {move || if busy.get() { b.opening } else { b.go }}
                    </button>
                    <p class="signup-note">{b.trial_note}</p>
                </form>
                <Show when=move || logged_email.with(Option::is_none)>
                    <div class="login-foot"><p class="auth-prompt"><span>{b.already_account}</span><A href="/watch" attr:class="quiet">{w().shared.log_in}</A></p></div>
                </Show>
            }.into_any()),
        }}
    }
    .into_any()
}
