//! Family list body (skeleton, error+retry, empty state, and member/invite cards) + send helper.

use crate::actions::settings::home_change::home_url;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::http;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::pages::settings::family_data::FamilyList;
use crate::pages::settings::family_invite::InviteCard;
use crate::pages::settings::family_member::MemberCard;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Reason;

pub(crate) fn send_invite_req(
    home: HomeCtx,
    addr: String,
    email: RwSignal<String>,
    busy: RwSignal<bool>,
    msg: RwSignal<Option<String>>,
    err: RwSignal<Option<String>>,
    reload: Callback<()>,
) {
    let url = home_url(home, "/family/invite");
    spawn_local(async move {
        match http::ask("POST", &url, Some(serde_json::json!({ "email": addr }))).await {
            Ok(_) => {
                let _ = email.try_set(String::new());
                let _ = msg.try_set(Some(fill(w().family.sent_to, &[("email", &addr)])));
                reload.run(());
            }
            Err(Failure::Refused(Reason::LimitReached)) => {
                let _ = err.try_set(Some(w().family.limit_reached.into()));
            }
            Err(Failure::Refused(Reason::BadEmail)) => {
                let _ = err.try_set(Some(w().auth.email_invalid.into()));
            }
            Err(e) => {
                let _ = err.try_set(Some(reason_sentence(&e)));
            }
        }
        let _ = busy.try_set(false);
    });
}

#[component]
pub(crate) fn FamilyListBody(
    home: HomeCtx,
    loaded: RwSignal<bool>,
    load_err: RwSignal<bool>,
    data: RwSignal<FamilyList>,
    confirming: RwSignal<Option<String>>,
    msg: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let f = &w().family;
    move || {
        if !loaded.get() {
            view! { <div class="family-list" aria-hidden="true"><div class="sk family-sk"></div><div class="sk family-sk"></div></div> }.into_any()
        } else if load_err.get() {
            view! {
                <div class="notice warn" role="alert">
                    <span class="text">{f.load_failed}</span>
                    <button type="button" class="secondary" on:click=move |_| reload.run(())>{w().shared.try_again}</button>
                </div>
            }.into_any()
        } else {
            let list = data.get();
            if list.members.is_empty() && list.invites.is_empty() {
                view! { <p class="hint">{f.empty}</p> }.into_any()
            } else {
                view! {
                    <ul class="family-list">
                        {list.members.into_iter().map(|m| view! { <MemberCard home=home member=m confirming=confirming msg=msg reload=reload /> }).collect_view()}
                        {list.invites.into_iter().map(|i| view! { <InviteCard home=home invite=i msg=msg reload=reload /> }).collect_view()}
                    </ul>
                }.into_any()
            }
        }
    }
}
