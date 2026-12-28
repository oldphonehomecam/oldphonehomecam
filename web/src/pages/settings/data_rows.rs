//! A copy of the person's data, and the account's end.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::connection::start_stop::Connection;
use crate::actions::settings::op::Op;
use crate::adapters::{android, files, http};
use crate::components::ask::Ask;
use crate::components::fold::Fold;
use crate::locales::w;
use leptos::prelude::*;

/// A copy of the person's data, deleting it all, and the policies.
#[component]
pub(crate) fn DataRows(conn: Connection, deleted: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = conn.ctx;
    let (export, erase) = (Op::new(), Op::new());
    let open = RwSignal::new(false);
    let download = move |_| {
        export.run(
            w().settings.download_failed,
            http::fetch_method("GET", "/api/me/export", None),
            |body| files::download_json("oldphonehomecam-account-export.json", &body),
        );
    };
    let act = Callback::new(move |()| {
        erase.run(
            w().settings.delete_account_failed,
            http::fetch_method("DELETE", "/api/me", None),
            move |body| {
                let bill = serde_json::from_str::<serde_json::Value>(&body)
                    .ok()
                    .and_then(|v| v["billing_notice"].as_str().map(String::from));
                deleted.set(Some(
                    bill.unwrap_or_else(|| w().account.your_homes_videos_and_account.into()),
                ));
                conn.signed_out(None);
            },
        );
    });
    let question = Signal::derive(move || {
        let paid = ctx.account.with(|a| matches!(a.plan.as_str(), "basic" | "plus"));
        if paid && !android::in_app() {
            w().account.erase_with_plan
        } else {
            w().account.erase
        }
        .to_string()
    });
    view! {
        <li>
            <button type="button" class="bare srow" disabled=export.busy aria-busy=move || export.busy.get().to_string() on:click=download>
                <span class="text">
                    <span class="title">{move || if export.busy.get() { w().account.downloading } else { w().account.download_my_data }}</span>
                    <span class="sub">{w().account.your_account_plan_usage_and}</span>
                </span>
            </button>
            {export.error()}
        </li>
        <li>
            <Fold title=Signal::stored(w().account.delete_my_account.to_string()) line=Signal::stored(w().account.with_every_camera_and_video.to_string()) open=open>
                <Ask question=question keep=w().shared.keep_it act=w().shared.delete acting=w().account.deleting busy=erase.busy.into() error=erase.err on_keep=Callback::new(move |()| open.set(false)) on_act=act />
            </Fold>
        </li>
        <li class="set-legal">
            <a href="https://oldphonehomecam.com/privacy" target="_blank" rel="noopener">{w().account.privacy_policy}</a>
            <a href="https://oldphonehomecam.com/terms" target="_blank" rel="noopener">{w().account.terms}</a>
        </li>
    }
}
