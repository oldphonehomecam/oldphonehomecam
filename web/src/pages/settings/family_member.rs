//! Active family member card with inline `<Ask>` confirmation before removal.

use crate::actions::settings::home_change::home_url;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::reasons::reason;
use crate::adapters::http;
use crate::components::ask::Ask;
use crate::locales::{fill, w};
use crate::pages::settings::family_data::MemberEntry;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub(crate) fn MemberCard(
    home: HomeCtx,
    member: MemberEntry,
    confirming: RwSignal<Option<String>>,
    msg: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let (busy, err) = (RwSignal::new(false), RwSignal::new(String::new()));
    let id = StoredValue::new(member.id);
    let addr = StoredValue::new(member.email);
    let home_name = StoredValue::new(home.info.with_untracked(|s| s.name.clone()));
    let is_open = Memo::new(move |_| id.with_value(|v| confirming.with(|c| c.as_deref() == Some(v.as_str()))));
    let do_remove = Callback::new(move |()| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        err.set(String::new());
        let url = home_url(home, &format!("/family/members/{}", id.get_value()));
        let who = addr.get_value();
        spawn_local(async move {
            match http::ask("DELETE", &url, None).await {
                Ok(_) => {
                    let _ = confirming.try_set(None);
                    let _ = msg.try_set(Some(fill(w().family.removed, &[("email", &who)])));
                    reload.run(());
                }
                Err(e) => {
                    let _ = err.try_set(fill(
                        w().family.remove_failed,
                        &[("email", &who), ("reason", &reason(&e))],
                    ));
                    let _ = busy.try_set(false);
                }
            }
        });
    });
    let f = &w().family;
    let question = fill(
        f.remove_confirm,
        &[("email", &addr.get_value()), ("home", &home_name.get_value())],
    );
    let aria = StoredValue::new(fill(
        f.remove_aria,
        &[("email", &addr.get_value()), ("home", &home_name.get_value())],
    ));
    view! {
        <li class="family-card">
            <Show when=move || is_open.get() fallback=move || view! {
                <div class="family-info">
                    <span class="family-email">{addr.get_value()}</span>
                    <div class="family-meta">
                        <span class="family-ok"><span class="dot ok" aria-hidden="true"></span>{f.can_watch}</span>
                    </div>
                </div>
                <button type="button" class="danger-secondary" aria-label=aria.get_value()
                    on:click=move |_| { err.set(String::new()); confirming.set(Some(id.get_value())); }>
                    {w().auth.family_remove}
                </button>
            }>
                <Ask question=question.clone() keep=f.keep act=w().auth.family_remove acting=f.removing
                    busy=busy.into() error=err
                    on_keep=Callback::new(move |()| { err.set(String::new()); confirming.set(None); })
                    on_act=do_remove />
            </Show>
        </li>
    }
}
