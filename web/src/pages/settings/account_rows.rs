//! The account: identity header card, billing, password, passkeys, other devices, and logging out.

use crate::actions::connection::start_stop::Connection;
use crate::actions::settings::op::Op;
use crate::actions::wording::account_answers::logged_out;
use crate::actions::wording::reasons::reason;
use crate::adapters::{android, http};
use crate::components::icon;
use crate::locales::{fill, w};
use crate::pages::settings::billing_row::BillingRow;
use crate::pages::settings::mcp_row::McpRow;
use crate::pages::settings::passkey_rows::PasskeyRow;
use crate::pages::settings::password_row::PasswordRow;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// Who this is, billing, password, passkeys, other devices, and logging out.
#[component]
pub(crate) fn AccountRows(conn: Connection) -> impl IntoView {
    let ctx = conn.ctx;
    let who = move || {
        let a = ctx.account.get();
        let email = if a.email.is_empty() {
            w().account.owner.into()
        } else {
            a.email.clone()
        };
        // no plans in the app
        let plan = (!android::in_app() && a.plan.is_some()).then(|| a.plan_title().to_string());
        view! {
            <div class="account-card">
                <span class="account-email">{email}</span>
                {plan.map(|p| view! { <span class="plan-pill">{p}</span> })}
            </div>
        }
    };
    view! {
        {who}
        <ul class="set-list">
            <BillingRow />
            <PasswordRow />
            <PasskeyRow />
            <McpRow />
            <OtherDevices />
            <li><LogOut conn=conn /></li>
        </ul>
    }
}

/// "Log out", of the account, or of the owner's things on the home Wi-Fi.
#[component]
pub(crate) fn LogOut(conn: Connection) -> impl IntoView {
    let ctx = conn.ctx;
    let (busy, err) = (RwSignal::new(false), RwSignal::new(String::new()));
    let click = move |_| {
        ctx.frame.guard(move || {
            busy.set(true);
            err.set(String::new());
            spawn_local(async move {
                if let Err(e) = conn.log_out().await {
                    err.try_set(fill(w().account.couldnt_log_out_try_again, &[("value", &reason(&e))]));
                }
                busy.try_set(false);
            });
        });
    };
    view! {
        <button type="button" class="bare srow srow-action" disabled=busy aria-busy=move || busy.get().to_string() on:click=click>
            <span class="text">
                <span class="title">{move || if busy.get() { w().account.logging_out } else { w().account.log_out }}</span>
                <span class="sub">{move || if ctx.lan.get() { w().account.log_out_hint_home } else { w().account.log_out_hint }}</span>
            </span>
            <span class="row-pill" aria-hidden="true">{icon::log_out()}{w().account.log_out}</span>
        </button>
        <p class="field-error" role="alert">{err}</p>
    }
}

#[component]
pub(crate) fn OtherDevices() -> impl IntoView {
    let op = Op::new();
    let done = RwSignal::new(String::new());
    let click = move |_| {
        op.run(
            w().settings.logout_others_failed,
            http::read("POST", "/api/me/logout-others", None),
            move |ended| done.set(logged_out(ended).to_string()),
        );
    };
    view! {
        <li>
            <button type="button" class="bare srow srow-action" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=click>
                <span class="text">
                    <span class="title">{move || if op.busy.get() { w().account.logging_out } else { w().account.log_out_other_devices }}</span>
                    <span class="sub" role="status">{move || if done.with(String::is_empty) { w().account.log_out_others_hint.to_string() } else { done.get() }}</span>
                </span>
                <span class="row-pill" aria-hidden="true">{w().account.log_out_others_chip}</span>
            </button>
            {op.error()}
        </li>
    }
}
