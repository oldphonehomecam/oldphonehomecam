//! Error and recovery card for `/authorize` (B2).

use crate::adapters::address::go;
use crate::adapters::page::focus_soon;
use crate::components::icon;
use crate::locales::{rich, w};
use crate::models::failure::Failure;
use crate::services::code_format::safe_return_url;
use leptos::prelude::*;
use protocol::Reason;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuthErr {
    NoSuchHome,
    BadRequest,
    MissingParams,
    Network,
}

impl AuthErr {
    pub(crate) const fn from_failure(f: &Failure) -> Self {
        match f {
            Failure::Refused(Reason::NoSuchHome) => Self::NoSuchHome,
            Failure::Refused(Reason::BadRequest) => Self::BadRequest,
            _ => Self::Network,
        }
    }
}

#[component]
pub(crate) fn AuthorizeErrorCard(
    kind: AuthErr,
    email: Signal<String>,
    return_url: String,
    retrying: Signal<bool>,
    switching: Signal<bool>,
    on_retry: Callback<()>,
    on_switch: Callback<()>,
) -> impl IntoView {
    focus_soon("#authorize-err-title");
    let missing = kind == AuthErr::MissingParams;
    let busy = move || retrying.get() || switching.get();
    let has_return = safe_return_url(&return_url).is_some();
    let back_label = if has_return {
        w().auth.return_to_home
    } else {
        w().link.back_to_cameras
    };
    let go_back = move |_| {
        go(safe_return_url(&return_url).unwrap_or("/watch"));
    };
    let (title, body): (&'static str, AnyView) = match kind {
        AuthErr::NoSuchHome => (
            w().auth.authorize_wrong_account_title,
            view! {
                <p>{move || {
                    let who = email.get();
                    if who.is_empty() {
                        w().auth.authorize_wrong_account_body_plain.into_any()
                    } else {
                        rich(w().auth.authorize_wrong_account_body, |k| {
                            (k == "email").then(|| view! { <strong class="email-wrap">{who.clone()}</strong> }.into_any())
                        }).into_any()
                    }
                }}</p>
            }.into_any(),
        ),
        AuthErr::BadRequest | AuthErr::MissingParams => (
            w().auth.authorize_bad_link_title,
            view! { <p>{w().auth.authorize_bad_link_body}</p> }.into_any(),
        ),
        AuthErr::Network => (
            w().auth.authorize_network_title,
            view! { <p>{w().auth.authorize_network_body}</p> }.into_any(),
        ),
    };
    view! {
        <h1 id="authorize-err-title" class="auth-title" tabindex="-1">{w().auth.authorize_failed_title}</h1>
        <div class="auth-notice warn auth-notice-icon" role="alert">
            <span class="notice-ico">{icon::offline()}</span>
            <div class="notice-copy">
                <p class="notice-title">{title}</p>
                {body}
            </div>
        </div>
        <div class="auth-stack">
            {(!missing).then(|| view! {
                <button type="button" class="auth-stack-btn" disabled=busy aria-busy=move || retrying.get().to_string() on:click=move |_| on_retry.run(())>
                    {move || if retrying.get() { w().auth.trying_again } else { w().shared.try_again }}
                </button>
                <button type="button" class="secondary auth-stack-btn" disabled=busy aria-busy=move || switching.get().to_string() on:click=move |_| on_switch.run(())>
                    {w().auth.log_in_different_account}
                </button>
            })}
            <button type="button" class=if missing { "auth-stack-btn" } else { "quiet auth-full-quiet" } disabled=busy on:click=go_back>
                {back_label}
            </button>
        </div>
    }
}
