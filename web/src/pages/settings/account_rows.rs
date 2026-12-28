//! The account: who this is, the other devices, logging out.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::connection::start_stop::Connection;
use crate::actions::settings::op::Op;
use crate::actions::wording::account_answers::logged_out;
use crate::actions::wording::reasons::reason;
use crate::adapters::{android, http};
use crate::locales::{fill, w};
use crate::pages::settings::passkey_rows::PasskeyRow;
use crate::pages::settings::password_row::PasswordRow;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// Who this is, the password, the other devices, and logging out.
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
        let plan = (!android::in_app() && !a.plan.is_empty()).then(|| a.plan_title().to_string());
        view! { <li><div class="srow"><span class="text"><span class="title">{email}</span>{plan.map(|p| view! { <span class="sub">{p}</span> })}</span></div></li> }
    };
    view! {
        <ul class="set-list">
            {who}
            <PasswordRow />
            <PasskeyRow />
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
        <button type="button" class="bare srow" disabled=busy aria-busy=move || busy.get().to_string() on:click=click>
            <span class="text">
                <span class="title">{move || if busy.get() { w().account.logging_out } else { w().account.log_out }}</span>
                <span class="sub">{move || if ctx.lan.get() { w().account.of_the_owners_things_on } else { w().account.of_this_device }}</span>
            </span>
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
            http::fetch_method("POST", "/api/me/logout-others", None),
            move |body| done.set(logged_out(&body).to_string()),
        );
    };
    view! {
        <li>
            <button type="button" class="bare srow" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=click>
                <span class="text">
                    <span class="title">{move || if op.busy.get() { w().account.logging_out } else { w().account.log_out_other_devices }}</span>
                    <span class="sub" role="status">{move || if done.with(String::is_empty) { w().account.phones_and_browsers_where_this.to_string() } else { done.get() }}</span>
                </span>
            </button>
            {op.error()}
        </li>
    }
}
