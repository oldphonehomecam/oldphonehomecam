//! Family invite acceptance page (`/invite#t=<token>`). Cloud only.

use crate::actions::frame::Frame;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::{hash, replace_url};
use crate::adapters::me::{forget_me, me};
use crate::adapters::{http, storage};
use crate::locales::w;
use crate::models::failure::Failure;
use crate::pages::invite_gate::InviteGate;
use crate::pages::invite_views::{InvState, RETURN_KEY, TOKEN_KEY, clear_invite, render_state};
use crate::services::account_answers::link_token;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Reason;
use serde::Deserialize;

#[derive(Deserialize)]
struct Accepted {
    home_name: String,
}

fn accept_error(e: Failure, who: String) -> InvState {
    match e {
        Failure::Refused(Reason::LinkExpired) => InvState::WrongOrExpired(who),
        Failure::Refused(Reason::LimitReached) => {
            clear_invite();
            InvState::Failed(w().invite.limit_reached.into())
        }
        Failure::Refused(Reason::PlanNeeded) => {
            clear_invite();
            InvState::Failed(w().invite.plan_inactive.into())
        }
        Failure::Refused(Reason::NoSuchHome) => {
            clear_invite();
            InvState::Failed(w().invite.home_gone.into())
        }
        other => InvState::Failed(reason_sentence(&other)),
    }
}

#[component]
pub(crate) fn InvitePage() -> impl IntoView {
    if let Some(tok) = link_token(&hash()).filter(|t| !t.is_empty()) {
        storage::tab_set(TOKEN_KEY, &tok);
    }
    replace_url("/invite");
    storage::tab_remove(RETURN_KEY);
    let token = StoredValue::new(storage::tab_get(TOKEN_KEY).unwrap_or_default());
    let frame = expect_context::<Frame>();
    let state = RwSignal::new(if token.with_value(String::is_empty) {
        InvState::InvalidLink
    } else {
        InvState::Loading
    });
    let (gate_notice, switching) = (RwSignal::new(None::<&'static str>), RwSignal::new(false));
    let accept = Callback::new(move |()| {
        if token.with_value(String::is_empty) {
            state.set(InvState::InvalidLink);
            return;
        }
        spawn_local(async move {
            let who = match me().await {
                Ok(m) if m.at_home() => return drop(state.try_set(InvState::NotCloud)),
                Ok(m) if m.logged_in() => {
                    frame.cloud_signed_in.set(true);
                    state.try_set(InvState::Accepting);
                    m.account().map_or_else(String::new, |a| a.email.clone())
                }
                _ => return drop(state.try_set(InvState::NeedLogin)),
            };
            let body = serde_json::json!({ "token": token.get_value() });
            let next = match http::read::<Accepted>("POST", "/api/invites/accept", Some(body)).await {
                Ok(r) => {
                    clear_invite();
                    InvState::Accepted(r.home_name)
                }
                Err(e) => accept_error(e, who),
            };
            let _ = state.try_set(next);
        });
    });
    if !token.with_value(String::is_empty) {
        accept.run(());
    }
    let on_switch = Callback::new(move |()| {
        if switching.get_untracked() {
            return;
        }
        switching.set(true);
        spawn_local(async move {
            let _ = http::ask("POST", "/api/logout", Some(serde_json::json!({}))).await;
            forget_me();
            frame.cloud_signed_in.set(false);
            let _ = switching.try_set(false);
            let _ = gate_notice.try_set(Some(w().invite.switched_notice));
            let _ = state.try_set(InvState::NeedLogin);
        });
    });
    move || match state.get() {
        InvState::NeedLogin => view! { <InviteGate notice=gate_notice on_done=accept /> }.into_any(),
        other => render_state(other, switching, on_switch),
    }
}
