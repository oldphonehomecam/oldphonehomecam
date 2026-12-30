//! Confirmation page after Stripe Checkout (`/signup/done`).

use crate::adapters::address::param;
use crate::adapters::me::me;
use crate::adapters::{android, storage};
use crate::components::icon;
use crate::components::login::auth_shell::{auth_shell, auth_skeleton};
use crate::locales::{fill, rich, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

#[derive(Clone, PartialEq, Eq)]
enum DoneState {
    Loading,
    NotCloud,
    Upgraded(String),
    NewAccount,
}

#[component]
pub(crate) fn SignupDonePage() -> impl IntoView {
    let b = &w().billing;
    if android::in_app() {
        return auth_shell(
            view! {
                <div class="done-badge" aria-hidden="true">{icon::fine()}</div>
                <h1 id="page-title" tabindex="-1">{b.done_ready_app}</h1>
                <p class="lead">{b.done_ready_app_detail}</p>
                <A href="/watch" attr:class="button auth-full">{b.open_cameras}</A>
            }
            .into_any(),
        );
    }
    let is_trial = param("trial").as_deref() != Some("0");
    let saved_email = StoredValue::new(storage::tab_take("hc_checkout_email").filter(|s| !s.is_empty()));
    let state = RwSignal::new(DoneState::Loading);
    spawn_local(async move {
        match me().await {
            Ok(m) if m.at_home() => {
                state.try_set(DoneState::NotCloud);
            }
            Ok(m) => {
                if let Some(a) = m.account() {
                    state.try_set(DoneState::Upgraded(a.email.clone()));
                } else {
                    state.try_set(DoneState::NewAccount);
                }
            }
            Err(_) => {
                state.try_set(DoneState::NewAccount);
            }
        }
    });
    let heading = if is_trial { b.done_trial } else { b.done_paid };
    view! {
        {move || match state.get() {
            DoneState::Loading => auth_shell(auth_skeleton()),
            DoneState::NotCloud => w().page.route_not_found.into_any(),
            DoneState::Upgraded(addr) => auth_shell(view! {
                <div class="done-badge" aria-hidden="true">{icon::fine()}</div>
                <h1 id="page-title" tabindex="-1">{heading}</h1>
                <p class="lead done-email">{fill(b.done_upgraded, &[("email", &addr)])}</p>
                <A href="/watch" attr:class="button auth-full">{b.open_cameras}</A>
            }.into_any()),
            DoneState::NewAccount => {
                let sent_view = match saved_email.get_value() {
                    Some(addr) => view! {
                        <p class="lead done-email">
                            {rich(b.done_sent_to, |k| (k == "email").then(|| view! { <strong>{addr.clone()}</strong> }.into_any()))}
                        </p>
                    }.into_any(),
                    None => view! { <p class="lead">{b.done_detail}</p> }.into_any(),
                };
                auth_shell(view! {
                    <div class="done-badge" aria-hidden="true">{icon::fine()}</div>
                    <h1 id="page-title" tabindex="-1">{heading}</h1>
                    {sent_view}
                    <div class="done-steps">
                        <p class="done-steps-title">{b.done_next_title}</p>
                        <ol>
                            <li>{b.done_step_1}</li>
                            <li>{b.done_step_2}</li>
                            <li>{b.done_step_3}</li>
                        </ol>
                    </div>
                    <A href="/watch" attr:class="button auth-full">{w().shared.log_in}</A>
                    <details class="done-help">
                        <summary>{b.no_email_title}</summary>
                        <div class="done-help-body">
                            <p>{b.no_email_wait}</p>
                            <p>{b.no_email_existing}</p>
                            <p><a class="quiet" href="/watch#forgot">{b.send_new_password_link}</a></p>
                        </div>
                    </details>
                }.into_any())
            }
        }}
    }
    .into_any()
}
