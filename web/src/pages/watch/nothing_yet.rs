//! What shows while there is nothing: connecting, no cloud, no home.

use crate::actions::settings::op::Op;
use crate::actions::state::ctx::Ctx;
use crate::adapters::page::focus_soon;
use crate::adapters::{android, clock, http};
use crate::components::header::Header;
use crate::components::home_control::HomeControl;
use crate::components::setup_paths::{PathKind, SetupPaths};
use crate::locales::w;
use leptos::prelude::*;
use leptos_router::components::A;
use protocol::answers::CreatedHome;

/// An account that keeps nothing in the cloud: where watching is free.
#[component]
pub(crate) fn NoCloud() -> impl IntoView {
    focus_soon("#page-title");
    view! {
        <Header title=Signal::stored(w().watch.watch_at_home.to_string()) id="page-title"><HomeControl /></Header>
        <p class="lead">{w().watch.nothing_in_cloud}</p>
        <SetupPaths kind=PathKind::NoHome hide_hint=true />
        <div class="actions"><A href=android::settings_url() attr:class="button quiet">{w().settings.title}</A></div>
    }
}

/// Nothing here yet: a first camera, where this account may add one. The home it needs is made
/// behind it, named "Home" (Settings renames it): with one, there is nothing to say about homes.
#[component]
pub(crate) fn NoHome(on_made: Callback<(String, String)>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let add = move |_| {
        let body = serde_json::json!({ "name": w().watch.home, "tz": clock::browser_tz(), "mode": "cloud" });
        op.run(
            w().watch.create_home_failed,
            async move { http::read::<CreatedHome>("POST", "/api/homes", Some(body)).await },
            move |home| on_made.run((home.id, home.name)),
        );
    };
    move || {
        if !ctx.lan.get() && ctx.is_read_only() {
            view! {
                <div class="empty">
                    <h2>{w().watch.no_cameras}</h2>
                    <SetupPaths kind=PathKind::NoHome read_only=true />
                </div>
            }
            .into_any()
        } else if !ctx.lan.get() && ctx.account.with(|a| a.limits.cloud_enabled) {
            view! {
                <div class="empty">
                    <h2>{w().watch.make_your_first_camera}</h2>
                    <p>{w().watch.first_camera_hint}</p>
                    <div class="actions">
                        <button type="button" id="first-camera" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=add>{move || if op.busy.get() { w().watch.one_moment } else { w().shared.add_camera }}</button>
                    </div>
                    {op.error()}
                </div>
            }
            .into_any()
        } else if !ctx.lan.get() {
            let can_link = ctx.account.with(|a| a.limits.live_enabled);
            view! {
                <div class="empty">
                    <h2>{w().watch.no_cameras_yet}</h2>
                    <SetupPaths kind=PathKind::NoHome can_link=can_link />
                </div>
            }
            .into_any()
        } else {
            view! {
                <div class="empty">
                    <h2>{w().watch.no_cameras_yet}</h2>
                    <p>{w().watch.install_home_computer_hint}</p>
                </div>
            }
            .into_any()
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
