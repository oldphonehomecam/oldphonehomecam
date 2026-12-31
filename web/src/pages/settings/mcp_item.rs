//! One active MCP token row with revoke confirmation.

use crate::actions::wording::days::day_label;
use crate::adapters::page::focus_soon;
use crate::adapters::{clock, storage};
use crate::components::ask::Ask;
use crate::locales::{fill, w};
use crate::pages::settings::mcp_data::{McpTokenRow, revoke_token};
use leptos::prelude::*;

#[component]
pub(crate) fn McpTokenItem(row: McpTokenRow, asked: RwSignal<Option<String>>, reload: Callback<()>) -> impl IntoView {
    let McpTokenRow {
        id,
        label,
        allow_pair,
        created_at,
        last_used_at,
        ..
    } = row;
    let m = &w().mcp;
    let date = |s: u64| day_label(s as i64 * 1000, &clock::browser_tz(), clock::now_ms(), true);
    let scope = if allow_pair { m.scope_pair } else { m.scope_read };
    let created = fill(m.created_on, &[("date", &date(created_at))]);
    let used = last_used_at.map_or_else(|| m.never_used.into(), |s| fill(m.used_on, &[("date", &date(s))]));
    let question = fill(m.revoke_confirm, &[("label", &label)]);
    let button = format!("mcp-tok-{}", storage::random_id(6));
    let opener = format!("#{button}");
    let id = StoredValue::new(id);
    let (busy, err) = (RwSignal::new(false), RwSignal::new(String::new()));
    let here = Memo::new(move |_| asked.with(|a| a.as_ref().is_some_and(|a| id.with_value(|i| a == i))));
    let keep = Callback::new(move |()| {
        asked.set(None);
        focus_soon(opener.clone());
    });
    let act = Callback::new(move |()| revoke_token(id.get_value(), busy, err, asked, reload));
    view! {
        <li>
            <div class="srow">
                <span class="text">
                    <span class="title">{label}</span>
                    <span class="sub">{scope}" · "{created}</span>
                    <span class="sub">{used}</span>
                </span>
                <button type="button" class="quiet" id=button disabled=move || asked.with(Option::is_some)
                    on:click=move |_| asked.set(Some(id.get_value()))>{m.revoke}</button>
            </div>
            <Show when=move || here.get()>
                <Ask question=question.clone() keep=w().shared.keep_it act=m.revoke acting=m.revoking
                    busy=busy.into() error=err on_keep=keep on_act=act />
            </Show>
        </li>
    }
}
