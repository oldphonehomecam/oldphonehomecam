//! Cloud authorization redirect for "Log in with your account" on a linked home computer
//! (`/authorize?home=<id>&nonce=<n>&return=<url>`).

use crate::actions::frame::Frame;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::{go, param};
use crate::adapters::http;
use crate::adapters::me::me;
use crate::components::login::whole_page::LoginPage;
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

#[derive(Deserialize)]
struct Authorized {
    redirect_url: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AuthState {
    Loading,
    NotCloud,
    NeedLogin,
    Issuing,
}

#[component]
pub(crate) fn AuthorizePage() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let state = RwSignal::new(AuthState::Loading);
    let err = RwSignal::new(None::<String>);
    let home = param("home").unwrap_or_default();
    let nonce = param("nonce").unwrap_or_default();
    let ret = param("return").unwrap_or_default();

    let issue = StoredValue::new((home, nonce, ret));
    let proceed = Callback::new(move |()| {
        spawn_local(async move {
            match me().await {
                Ok(m) if m.at_home() => {
                    state.try_set(AuthState::NotCloud);
                    return;
                }
                Ok(m) if m.logged_in() => {
                    frame.cloud_signed_in.set(true);
                    state.try_set(AuthState::Issuing);
                }
                _ => {
                    state.try_set(AuthState::NeedLogin);
                    return;
                }
            }
            let (home_id, nonce, return_url) = issue.get_value();
            let body = serde_json::json!({ "home_id": home_id, "nonce": nonce, "return_url": return_url });
            match http::read::<Authorized>("POST", "/api/authorize", Some(body)).await {
                Ok(a) => go(&a.redirect_url),
                Err(e) => {
                    let _ = err.try_set(Some(reason_sentence(&e)));
                }
            }
        });
    });
    proceed.run(());

    move || {
        match state.get() {
        AuthState::Loading => ().into_any(),
        AuthState::NotCloud => w().page.route_not_found.into_any(),
        AuthState::NeedLogin => view! { <LoginPage why=Signal::stored(None) on_done=proceed /> }.into_any(),
        AuthState::Issuing => view! {
            <div class="login-page">
                <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
                <h1>{w().auth.authorizing}</h1>
                {move || err.get().map(|e| view! { <p class="field-error" role="alert">{e}</p> })}
            </div>
        }.into_any(),
    }
    }
}
