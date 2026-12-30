//! Shared centered `.login-page` + `.mark` + `.login-box` shell and small helpers for auth pages.

use crate::adapters::address::{go, here};
use crate::adapters::http;
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use serde::Deserialize;

#[derive(Deserialize)]
struct Started {
    authorize_url: String,
}

pub(crate) fn auth_shell(inner: AnyView) -> AnyView {
    view! {
        <div class="login-page">
            <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
            <div class="login-box">{inner}</div>
        </div>
    }
    .into_any()
}

pub(crate) fn auth_skeleton() -> AnyView {
    view! {
        <div class="auth-skeleton" aria-hidden="true">
            <div class="sk sk-h1"></div><div class="sk sk-lead"></div>
            <div class="sk sk-field"></div><div class="sk sk-btn"></div>
        </div>
    }
    .into_any()
}

pub(crate) fn auth_wait_card(title: &'static str, detail: &'static str) -> AnyView {
    auth_shell(
        view! {
            <h1 class="auth-title">{title}</h1>
            <p class="lead">{detail}</p>
            <div class="auth-skeleton auth-wait-bars" aria-hidden="true">
                <div class="sk sk-bar1"></div><div class="sk sk-bar2"></div>
            </div>
        }
        .into_any(),
    )
}

pub(crate) fn not_cloud_card(title: &'static str, detail: AnyView) -> AnyView {
    auth_shell(
        view! {
            <h1 class="auth-title">{title}</h1>
            <p class="lead">{detail}</p>
            <A href="/watch" attr:class="button auth-full">{w().shared.your_cameras}</A>
        }
        .into_any(),
    )
}

pub(crate) fn start_owner_cloud_login(busy: RwSignal<bool>, err: RwSignal<Option<&'static str>>) {
    let body = serde_json::json!({ "return_url": here().split('#').next().unwrap_or_default() });
    spawn_local(async move {
        if let Ok(s) = http::read::<Started>("POST", "/api/owner/account/start", Some(body)).await {
            go(&s.authorize_url);
        } else {
            let _ = err.try_set(Some(w().login.account_login_failed));
            let _ = busy.try_set(false);
        }
    });
}
