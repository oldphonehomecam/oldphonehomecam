//! Family invite acceptance page (`/invite#t=<token>`). Cloud only.

use crate::actions::frame::Frame;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::{hash, replace_url};
use crate::adapters::http;
use crate::adapters::me::me;
use crate::components::login::whole_page::LoginPage;
use crate::locales::{fill, w};
use crate::services::account_answers::link_token;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use serde::Deserialize;

#[derive(Deserialize)]
struct Accepted {
    home_name: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InvState {
    Loading,
    NotCloud,
    NeedLogin,
    Accepting,
}

#[component]
pub(crate) fn InvitePage() -> impl IntoView {
    let token = StoredValue::new(link_token(&hash()).unwrap_or_default());
    replace_url("/invite");
    let frame = expect_context::<Frame>();
    let state = RwSignal::new(InvState::Loading);
    let joined = RwSignal::new(None::<String>);
    let err = RwSignal::new(None::<String>);

    let accept = Callback::new(move |()| {
        spawn_local(async move {
            match me().await {
                Ok(m) if m.at_home() => {
                    state.try_set(InvState::NotCloud);
                    return;
                }
                Ok(m) if m.logged_in() => {
                    frame.cloud_signed_in.set(true);
                    state.try_set(InvState::Accepting);
                }
                _ => {
                    state.try_set(InvState::NeedLogin);
                    return;
                }
            }
            let body = serde_json::json!({ "token": token.get_value() });
            match http::read::<Accepted>("POST", "/api/invites/accept", Some(body)).await {
                Ok(r) => {
                    let _ = joined.try_set(Some(r.home_name));
                }
                Err(e) => {
                    let _ = err.try_set(Some(reason_sentence(&e)));
                }
            }
        });
    });
    accept.run(());

    move || {
        match state.get() {
        InvState::Loading => ().into_any(),
        InvState::NotCloud => w().page.route_not_found.into_any(),
        InvState::NeedLogin => view! { <LoginPage why=Signal::stored(None) on_done=accept /> }.into_any(),
        InvState::Accepting => view! {
            <div class="login-page">
                <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
                {move || match joined.get() {
                    Some(name) => view! {
                        <h1>{fill(w().link.linked_title, &[("home", &name)])}</h1>
                        <p class="lead">{w().link.linked_detail}</p>
                        <A href="/watch" attr:class="button">{w().shared.your_cameras}</A>
                    }.into_any(),
                    None => view! {
                        <h1>{w().auth.authorizing}</h1>
                        {move || err.get().map(|e| view! { <p class="field-error" role="alert">{e}</p> })}
                    }.into_any(),
                }}
            </div>
        }.into_any(),
    }
    }
}
