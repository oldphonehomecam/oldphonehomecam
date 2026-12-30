//! Cloud authorization redirect for "Log in with your account" on a linked home computer
//! (`/authorize?home=<id>&nonce=<n>&return=<url>`).

use crate::actions::frame::Frame;
use crate::adapters::address::{go, param};
use crate::adapters::http;
use crate::adapters::me::{forget_me, me};
use crate::components::login::auth_shell::{auth_shell, auth_wait_card, not_cloud_card};
use crate::components::login::whole_page::LoginPage;
use crate::locales::w;
use crate::pages::authorize_error::{AuthErr, AuthorizeErrorCard};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

#[derive(Deserialize)]
struct Authorized {
    redirect_url: String,
}

#[derive(Clone, PartialEq, Eq)]
enum AuthState {
    Loading,
    NotCloud,
    NeedLogin,
    Issuing,
    Failed(AuthErr),
}

#[component]
pub(crate) fn AuthorizePage() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let state = RwSignal::new(AuthState::Loading);
    let (email, retrying, switching) = (RwSignal::new(String::new()), RwSignal::new(false), RwSignal::new(false));
    let params = StoredValue::new((
        param("home").unwrap_or_default(),
        param("nonce").unwrap_or_default(),
        param("return").unwrap_or_default(),
    ));
    let send_authorize = Callback::new(move |()| {
        let (home_id, nonce, return_url) = params.get_value();
        if home_id.is_empty() || nonce.is_empty() {
            state.try_set(AuthState::Failed(AuthErr::MissingParams));
            return;
        }
        retrying.try_set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "home_id": home_id, "nonce": nonce, "return_url": return_url });
            match http::read::<Authorized>("POST", "/api/authorize", Some(body)).await {
                Ok(a) => go(&a.redirect_url),
                Err(e) => {
                    retrying.try_set(false);
                    state.try_set(AuthState::Failed(AuthErr::from_failure(&e)));
                }
            }
        });
    });
    let proceed = Callback::new(move |()| {
        spawn_local(async move {
            match me().await {
                Ok(m) if m.at_home() => {
                    state.try_set(AuthState::NotCloud);
                }
                Ok(m) if m.logged_in() => {
                    if let Some(a) = m.account() {
                        email.try_set(a.email.clone());
                    }
                    frame.cloud_signed_in.set(true);
                    state.try_set(AuthState::Issuing);
                    send_authorize.run(());
                }
                _ => {
                    state.try_set(AuthState::NeedLogin);
                }
            }
        });
    });
    let switch_account = Callback::new(move |()| {
        switching.try_set(true);
        spawn_local(async move {
            let _ = http::ask("POST", "/api/logout", Some(serde_json::json!({}))).await;
            forget_me();
            frame.cloud_signed_in.set(false);
            email.try_set(String::new());
            switching.try_set(false);
            state.try_set(AuthState::NeedLogin);
        });
    });
    proceed.run(());
    move || {
        match state.get() {
        AuthState::NeedLogin => view! { <LoginPage why=Signal::stored(None) on_done=proceed /> }.into_any(),
        AuthState::NotCloud => not_cloud_card(w().auth.not_cloud_authorize_title, w().auth.not_cloud_authorize_detail.into_any()),
        AuthState::Loading | AuthState::Issuing => auth_wait_card(w().auth.authorizing, w().auth.authorizing_detail),
        AuthState::Failed(kind) => auth_shell(view! {
            <AuthorizeErrorCard kind=kind email=email.into() return_url=params.with_value(|p| p.2.clone())
                retrying=retrying.into() switching=switching.into() on_retry=send_authorize on_switch=switch_account />
        }.into_any()),
    }
    }
}
