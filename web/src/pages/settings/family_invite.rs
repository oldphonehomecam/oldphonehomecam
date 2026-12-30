//! Waiting family invite card with expiry text and per-row busy Cancel action.

use crate::actions::settings::home_change::home_url;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::reasons::reason;
use crate::adapters::http;
use crate::locales::{fill, w};
use crate::pages::settings::family_data::{InviteEntry, expires_label};
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub(crate) fn InviteCard(
    home: HomeCtx,
    invite: InviteEntry,
    msg: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let (busy, err) = (RwSignal::new(false), RwSignal::new(String::new()));
    let exp = expires_label(invite.expires_at);
    let id = StoredValue::new(invite.id);
    let addr = StoredValue::new(invite.email.clone());
    let cancel = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        err.set(String::new());
        let url = home_url(home, &format!("/family/invites/{}", id.get_value()));
        let who = addr.get_value();
        spawn_local(async move {
            match http::ask("DELETE", &url, None).await {
                Ok(_) => {
                    let _ = msg.try_set(Some(fill(w().family.cancelled, &[("email", &who)])));
                    reload.run(());
                }
                Err(e) => {
                    let _ = err.try_set(fill(w().family.cancel_failed, &[("reason", &reason(&e))]));
                    let _ = busy.try_set(false);
                }
            }
        });
    };
    let aria = fill(w().family.cancel_aria, &[("email", &invite.email)]);
    view! {
        <li class="family-card">
            <div class="family-info">
                <span class="family-email">{invite.email}</span>
                <div class="family-meta">
                    <span class="family-pill">{w().auth.family_pending}</span>
                    {(!exp.is_empty()).then(|| view! { <span>{exp}</span> })}
                </div>
                <Show when=move || !err.with(String::is_empty)><p class="field-error" role="alert">{err}</p></Show>
            </div>
            <button type="button" class="secondary" disabled=busy aria-busy=move || busy.get().to_string()
                aria-label=aria on:click=cancel>
                {move || if busy.get() { w().family.cancelling } else { w().auth.family_cancel }}
            </button>
        </li>
    }
}
