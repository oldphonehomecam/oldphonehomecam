//! What shows while there is nothing: connecting, no cloud, no home.

use crate::actions::homes::ctx::Ctx;
use crate::actions::settings::op::Op;
use crate::adapters::page::focus_soon;
use crate::adapters::{android, clock, http};
use crate::components::header::Header;
use crate::components::home_control::HomeControl;
use crate::locales::w;
use leptos::prelude::*;
use leptos_router::components::A;

/// An account that keeps nothing in the cloud: where watching is free.
#[component]
pub(crate) fn NoCloud() -> impl IntoView {
    focus_soon("#page-title");
    view! {
        <Header title=Signal::stored(w().watch.watch_on_your_home_wi.to_string()) id="page-title"><HomeControl /></Header>
        <p class="lead">{w().watch.this_account_keeps_nothing_in}</p>
        <A href=android::settings_url() attr:class="button secondary">{w().settings.title}</A>
    }
}

/// Nothing here yet: a first camera, where this account may add one. The home it needs is made
/// behind it, named "Home" (Settings renames it): with one, there is nothing to say about homes.
#[component]
pub(crate) fn NoHome(on_made: Callback<(String, String)>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let add = move |_| {
        let body =
            serde_json::json!({ "name": w().watch.home, "tz": clock::browser_tz(), "mode": "cloud" }).to_string();
        op.run(
            w().watch.create_home_failed,
            async move { http::fetch_method("POST", "/api/homes", Some(&body)).await },
            move |body| {
                let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                on_made.run((v["id"].as_str().unwrap_or_default().into(), w().watch.home.into()));
            },
        );
    };
    move || {
        if !ctx.lan.get() && ctx.is_read_only() {
            view! { <div class="empty"><h2>{w().watch.no_cameras}</h2><p>{w().watch.this_account_cant_add_any}</p></div> }.into_any()
        } else if !ctx.lan.get() && ctx.account.with(|a| a.cloud_enabled) {
            view! {
                <div class="empty">
                    <h2>{w().watch.make_your_first_camera}</h2>
                    <p>{w().watch.an_old_android_phone_will}</p>
                    <div class="actions">
                        <button type="button" id="first-camera" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=add>{move || if op.busy.get() { w().watch.one_moment } else { w().shared.add_camera }}</button>
                    </div>
                    {op.error()}
                </div>
            }
            .into_any()
        } else {
            view! { <div class="empty"><h2>{w().watch.no_cameras_yet}</h2><p>{w().watch.install_old_phone_home_camera}</p></div> }.into_any()
        }
    }
}

/// The page while it first connects: the layout's shapes, pulsing.
#[component]
pub(crate) fn Skeleton(connecting: Signal<bool>) -> impl IntoView {
    view! {
        <div class="skeleton" aria-hidden="true">
            <div class="sk sk-title"></div>
            <p class="hint connecting" class:hidden=move || !connecting.get()>{w().watch.connecting}</p>
            <div class="tiles">{(0..2).map(|_| view! { <div class="tile sk"></div> }).collect_view()}</div>
        </div>
    }
}
