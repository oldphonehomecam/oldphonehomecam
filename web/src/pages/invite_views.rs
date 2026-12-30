//! State views and token helpers for `/invite`.

use crate::adapters::storage;
use crate::components::icon;
use crate::components::login::auth_shell::{auth_shell, auth_skeleton, auth_wait_card};
use crate::locales::{fill, w};
use leptos::prelude::*;
use leptos_router::components::A;

pub(crate) const TOKEN_KEY: &str = "hc_invite_token";
pub(crate) const RETURN_KEY: &str = "hc_invite_return";

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum InvState {
    Loading,
    NotCloud,
    InvalidLink,
    NeedLogin,
    Accepting,
    Accepted(String),
    WrongOrExpired(String),
    Failed(String),
}

pub(crate) fn clear_invite() {
    storage::tab_remove(TOKEN_KEY);
    storage::tab_remove(RETURN_KEY);
}

pub(crate) fn render_state(st: InvState, switching: RwSignal<bool>, on_switch: Callback<()>) -> AnyView {
    let inv = &w().invite;
    match st {
        InvState::Loading => auth_shell(auth_skeleton()),
        InvState::NotCloud => w().page.route_not_found.into_any(),
        InvState::InvalidLink => auth_shell(
            view! {
                <h1 id="page-title" tabindex="-1">{inv.invalid_title}</h1>
                <p class="lead">{inv.invalid_detail}</p>
                <A href="/watch" attr:class="button auth-full">{w().billing.open_cameras}</A>
            }
            .into_any(),
        ),
        InvState::Accepting => auth_wait_card(inv.joining, inv.joining_detail),
        InvState::Accepted(name) => auth_shell(
            view! {
                <div class="done-badge" aria-hidden="true">{icon::fine()}</div>
                <h1 id="page-title" tabindex="-1">{fill(inv.accepted_title, &[("home", &name)])}</h1>
                <p class="lead">{fill(inv.accepted_detail, &[("home", &name)])}</p>
                <A href="/watch" attr:class="button auth-full">{w().billing.open_cameras}</A>
            }
            .into_any(),
        ),
        InvState::WrongOrExpired(who) => {
            let body = if who.is_empty() {
                inv.wrong_or_expired_plain.into()
            } else {
                fill(inv.wrong_or_expired, &[("email", &who)])
            };
            auth_shell(
                view! {
                    <h1 id="page-title" tabindex="-1">{inv.failed_title}</h1>
                    <div class="auth-notice warn" role="alert"><p>{body}</p></div>
                    <div class="invite-actions">
                        <button type="button" disabled=switching aria-busy=move || switching.get().to_string()
                            on:click=move |_| on_switch.run(())>
                            {move || if switching.get() { w().account.logging_out } else { inv.switch_account }}
                        </button>
                        <A href="/watch" attr:class="button secondary" on:click=move |_| clear_invite()>
                            {w().billing.open_cameras}
                        </A>
                    </div>
                }
                .into_any(),
            )
        }
        InvState::Failed(msg) => auth_shell(
            view! {
                <h1 id="page-title" tabindex="-1">{inv.failed_title}</h1>
                <div class="auth-notice danger" role="alert"><p>{msg}</p></div>
                <A href="/watch" attr:class="button auth-full" on:click=move |_| clear_invite()>
                    {w().billing.open_cameras}
                </A>
            }
            .into_any(),
        ),
        InvState::NeedLogin => ().into_any(),
    }
}
