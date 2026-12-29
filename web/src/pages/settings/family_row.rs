//! Family members and pending invites for an owned paid home (`docs/SIGN-IN.md` step 4).

use crate::actions::settings::home_change::{home_row_title, home_url};
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::http;
use crate::components::fold::Fold;
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::Plan;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct Entry {
    #[serde(alias = "account_id")]
    id: String,
    email: String,
}

#[derive(Clone, Default, Deserialize)]
struct FamilyList {
    members: Vec<Entry>,
    invites: Vec<Entry>,
}

#[component]
pub(crate) fn FamilyRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, busy) = (RwSignal::new(false), RwSignal::new(false));
    let (data, email) = (RwSignal::new(FamilyList::default()), RwSignal::new(String::new()));
    let (msg, err) = (RwSignal::new(None::<String>), RwSignal::new(None::<String>));
    let show = move || {
        !ctx.lan.get()
            && home.row(ctx).is_some_and(|r| !r.family)
            && ctx.account.with(|a| matches!(a.plan, Some(Plan::Basic | Plan::Plus)))
    };
    let reload = move || {
        let url = home_url(home, "/family");
        spawn_local(async move {
            if let Ok(list) = http::read::<FamilyList>("GET", &url, None).await {
                let _ = data.try_set(list);
            }
        });
    };
    Effect::new(move |_| {
        if open.get() {
            reload();
        }
    });
    let send = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let addr = email.get_untracked().trim().to_string();
        if addr.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        err.set(None);
        msg.set(None);
        let url = home_url(home, "/family/invite");
        spawn_local(async move {
            match http::ask("POST", &url, Some(serde_json::json!({ "email": addr }))).await {
                Ok(_) => {
                    let _ = email.try_set(String::new());
                    let _ = msg.try_set(Some(w().auth.family_invited.to_string()));
                    reload();
                }
                Err(e) => {
                    let _ = err.try_set(Some(reason_sentence(&e)));
                }
            }
            let _ = busy.try_set(false);
        });
    };
    let drop_one = move |suffix: String| {
        let url = home_url(home, &suffix);
        spawn_local(async move {
            if http::ask("DELETE", &url, None).await.is_ok() {
                reload();
            }
        });
    };
    let title = Signal::stored(home_row_title(home, several, w().auth.family, w().auth.family_home));
    view! {
        <Show when=show>
            <li>
                <Fold title=title line=Signal::stored(w().auth.family_hint.to_string()) open=open>
                    <form class="ask-form" on:submit=send>
                        <input type="email" autocomplete="email" placeholder=w().auth.email disabled=busy prop:value=email on:input=move |e| email.set(event_target_value(&e)) />
                        <button type="submit" disabled=busy>{w().auth.family_invite}</button>
                    </form>
                    <p class="hint" role="status">{move || msg.get()}</p>
                    <p class="field-error" role="alert">{move || err.get()}</p>
                    <ul class="set-list">
                        {move || data.get().members.into_iter().map(|m| { let p = format!("/family/members/{}", m.id); view! { <li><div class="srow"><span class="text"><span class="title">{m.email}</span></span><button type="button" class="bare" on:click=move |_| drop_one(p.clone())>{w().auth.family_remove}</button></div></li> } }).collect_view()}
                        {move || data.get().invites.into_iter().map(|i| { let p = format!("/family/invites/{}", i.id); view! { <li><div class="srow"><span class="text"><span class="title">{i.email}</span><span class="sub">{w().auth.family_pending}</span></span><button type="button" class="bare" on:click=move |_| drop_one(p.clone())>{w().auth.family_cancel}</button></div></li> } }).collect_view()}
                    </ul>
                </Fold>
            </li>
        </Show>
    }
}
