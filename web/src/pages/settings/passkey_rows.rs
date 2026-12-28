//! The account's passkeys.

use crate::actions::homes::ctx::Ctx;
use crate::actions::passkeys::browser_answer::can_use_passkeys;
use crate::actions::passkeys::list::PasskeyList;
use crate::actions::passkeys::remove::remove_passkey;
use crate::actions::wording::days::day_label;
use crate::adapters::page::focus_soon;
use crate::adapters::{clock, storage};
use crate::components::ask::Ask;
use crate::components::fold::Fold;
use crate::locales::{fill, w};
use crate::models::passkey::Passkey;
use leptos::prelude::*;

/// The account's passkeys: each with when it was added and last used, and Remove; and "Add a
/// passkey" where the browser can make one.
#[component]
pub(crate) fn PasskeyRow() -> impl IntoView {
    let p = PasskeyList::new(expect_context::<Ctx>());
    let PasskeyList {
        open,
        busy,
        list,
        asked,
        err,
        ..
    } = p;
    // asked each time the row opens
    Effect::new(move |_| {
        if open.get() {
            err.set("");
            p.load();
        }
    });
    // asking to remove one clears what an earlier add said
    Effect::new(move |_| {
        if asked.with(Option::is_some) {
            err.set("");
        }
    });
    view! {
        <li><Fold id="account-passkeys" title=Signal::stored(w().auth.passkeys.to_string()) line=Signal::stored(w().auth.passkey_intro.to_string()) open=open>
            <ul class="set-list" aria-busy=move || busy.get().to_string()>
                <For each=move || list.get() key=|k| (k.id.clone(), k.last_used_at) let:key>
                    <PasskeyItem key=key list=list asked=asked />
                </For>
            </ul>
            <p class="field-error" role="alert">{err}</p>
            {can_use_passkeys().then(|| view! {
                <div class="actions">
                    <button type="button" class="secondary" id="passkey-add" disabled=busy aria-busy=move || busy.get().to_string() on:click=move |_| p.add()>
                        {move || if busy.get() { w().auth.adding } else { w().auth.passkey_add }}
                    </button>
                </div>
            })}
        </Fold></li>
    }
}

/// One passkey: its name, when it was added and last used, and Remove (asked first).
#[component]
pub(crate) fn PasskeyItem(
    key: Passkey,
    list: RwSignal<Vec<Passkey>>,
    asked: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let Passkey {
        id,
        name,
        created_at,
        last_used_at,
    } = key;
    let date = |s: i64| day_label(s.saturating_mul(1000), &clock::browser_tz(), clock::now_ms(), true);
    let added = fill(w().auth.passkey_added_on, &[("date", &date(created_at))]);
    let used = last_used_at.map_or_else(
        || w().auth.passkey_never_used.into(),
        |s| fill(w().auth.passkey_used_on, &[("date", &date(s))]),
    );
    let question = fill(w().auth.passkey_remove_question, &[("name", &name)]);
    let button = format!("passkey-{}", storage::random_id(6));
    let opener = format!("#{button}");
    let id = StoredValue::new(id);
    let (busy, err) = (RwSignal::new(false), RwSignal::new(String::new()));
    let here = Memo::new(move |_| asked.with(|a| a.as_ref().is_some_and(|a| id.with_value(|id| a == id))));
    let keep = Callback::new(move |()| {
        asked.set(None);
        focus_soon(opener.clone());
    });
    let act = Callback::new(move |()| remove_passkey(ctx, list, asked, id.get_value(), busy, err));
    view! {
        <li>
            <div class="srow">
                <span class="text">
                    <span class="title">{name}</span>
                    <span class="sub">{added}</span>
                    <span class="sub">{used}</span>
                </span>
                <button type="button" class="quiet" id=button disabled=move || asked.with(Option::is_some)
                    on:click=move |_| asked.set(Some(id.get_value()))>{w().camera_settings.remove}</button>
            </div>
            <Show when=move || here.get()>
                <Ask question=question.clone() keep=w().shared.keep_it act=w().camera_settings.remove acting=w().camera_settings.removing busy=busy.into() error=err on_keep=keep on_act=act />
            </Show>
        </li>
    }
}
