//! Link a home computer by code (`/link`, from `./install.sh link`). Cloud only.

use crate::actions::frame::Frame;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::param;
use crate::adapters::http;
use crate::adapters::me::me;
use crate::components::login::whole_page::LoginPage;
use crate::locales::{fill, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use serde::Deserialize;

#[derive(Deserialize)]
struct Linked {
    home_name: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PageState {
    Loading,
    NotCloud,
    NeedLogin,
    Ready,
}

#[component]
pub(crate) fn LinkPage() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let state = RwSignal::new(PageState::Loading);
    let code = RwSignal::new(param("code").unwrap_or_default());
    let busy = RwSignal::new(false);
    let err = RwSignal::new(None::<String>);
    let linked = RwSignal::new(None::<String>);

    let check_me = Callback::new(move |()| {
        spawn_local(async move {
            let next = match me().await {
                Ok(m) if m.at_home() => PageState::NotCloud,
                Ok(m) if m.logged_in() && !m.must_change_password() => {
                    frame.cloud_signed_in.set(true);
                    PageState::Ready
                }
                _ => PageState::NeedLogin,
            };
            state.try_set(next);
        });
    });
    check_me.run(());

    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let raw = code.get_untracked();
        if busy.get_untracked() || raw.trim().is_empty() {
            if raw.trim().is_empty() {
                err.set(Some(w().link.enter_code.into()));
            }
            return;
        }
        err.set(None);
        busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "code": raw });
            match http::read::<Linked>("POST", "/api/link/approve", Some(body)).await {
                Ok(r) => linked.set(Some(r.home_name)),
                Err(e) => err.set(Some(reason_sentence(&e))),
            }
            busy.set(false);
        });
    };

    move || {
        match state.get() {
        PageState::Loading => ().into_any(),
        PageState::NotCloud => w().page.route_not_found.into_any(),
        PageState::NeedLogin => view! { <LoginPage why=Signal::stored(None) on_done=check_me /> }.into_any(),
        PageState::Ready => view! {
            <div class="login-page">
                <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
                {move || match linked.get() {
                    Some(name) => view! {
                        <h1>{fill(w().link.linked_title, &[("home", &name)])}</h1>
                        <p class="lead">{w().link.linked_detail}</p>
                        <A href="/watch" attr:class="button">{w().shared.your_cameras}</A>
                    }.into_any(),
                    None => view! {
                        <h1>{w().link.title}</h1>
                        <p class="lead">{w().link.lead}</p>
                        <form novalidate on:submit=submit>
                            <div class="field">
                                <label for="link-code">{w().link.code_label}</label>
                                <input id="link-code" autocomplete="off" placeholder=w().link.code_placeholder
                                    prop:value=move || code.get()
                                    on:input=move |e| { code.set(event_target_value(&e)); err.set(None); } />
                                <p class="field-error" role="alert">{move || err.get()}</p>
                            </div>
                            <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>
                                {move || if busy.get() { w().link.linking } else { w().link.submit }}
                            </button>
                        </form>
                    }.into_any(),
                }}
            </div>
        }.into_any(),
    }
    }
}
