//! AI assistants (MCP) token management row inside Account Settings.

use crate::actions::state::ctx::Ctx;
use crate::adapters::copy_text::try_copy_text;
use crate::components::fold::Fold;
use crate::locales::{lang, w};
use crate::pages::settings::mcp_data::{MAX_ACTIVE_TOKENS, McpTokenRow, create_token, load_tokens};
use crate::pages::settings::mcp_item::McpTokenItem;
use leptos::prelude::*;
use protocol::answers::Plan;

const MCP_ENDPOINT: &str = "https://api.oldphonehomecam.com/mcp";

#[component]
pub(crate) fn McpRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, busy) = (RwSignal::new(false), RwSignal::new(false));
    let list = RwSignal::new(Vec::<McpTokenRow>::new());
    let (label, allow_pair) = (RwSignal::new(String::new()), RwSignal::new(false));
    let (created, copied) = (RwSignal::new(None::<String>), RwSignal::new(false));
    let (asked, err) = (RwSignal::new(None::<String>), RwSignal::new(String::new()));
    let reload = Callback::new(move |()| load_tokens(list, busy, err));
    Effect::new(move |_| {
        if open.get() {
            reload.run(());
        }
    });
    let show = move || !ctx.lan.get();
    let paid = move || ctx.account.with(|a| matches!(a.plan, Some(Plan::Basic | Plan::Plus)));
    let at_cap = move || list.with(|v| v.len() >= MAX_ACTIVE_TOKENS);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() || at_cap() {
            return;
        }
        let name = label.get_untracked().trim().to_string();
        if name.is_empty() {
            return;
        }
        copied.set(false);
        label.set(String::new());
        create_token(name, allow_pair.get_untracked() && paid(), busy, err, created, reload);
    };
    let guide_url = move || {
        if lang().code() == "pt" {
            "https://oldphonehomecam.com/pt/mcp/"
        } else {
            "https://oldphonehomecam.com/mcp/"
        }
    };
    let m = &w().mcp;
    view! {
        <Show when=show>
            <li>
                <Fold id="account-mcp" title=Signal::stored(m.title.to_string()) line=Signal::stored(m.intro.to_string()) open=open>
                    <p class="hint">{m.privacy}</p>
                    <p class="hint">
                        {m.endpoint_label}" "<code>{MCP_ENDPOINT}</code>" · "
                        <a href=guide_url target="_blank" rel="noopener">{m.setup_guide}</a>
                    </p>
                    <form class="family-form" on:submit=submit>
                        <input id="mcp-token-label" type="text" maxlength="64" aria-label=m.label_field placeholder=m.label_placeholder
                            readonly=busy prop:value=label on:input=move |e| label.set(event_target_value(&e)) />
                        <button type="submit" disabled=move || busy.get() || at_cap() || label.with(|v| v.trim().is_empty())
                            aria-busy=move || busy.get().to_string()>
                            {move || if busy.get() { m.creating } else { m.create }}
                        </button>
                    </form>
                    <Show when=paid>
                        <label class="hint">
                            <input type="checkbox" prop:checked=allow_pair
                                on:change=move |e| allow_pair.set(event_target_checked(&e)) />
                            " "{m.allow_pair}
                        </label>
                    </Show>
                    <Show when=at_cap><p class="hint">{m.limit_reached}</p></Show>
                    {move || created.get().map(|tok| {
                        let tok_copy = tok.clone();
                        view! {
                            <div class="done" role="status">
                                <p>{m.created_hint}</p>
                                <p><code>{tok}</code></p>
                                <button type="button" class="secondary" on:click=move |_| {
                                    if try_copy_text(&tok_copy) { copied.set(true); }
                                }>{move || if copied.get() { m.copied } else { m.copy }}</button>
                            </div>
                        }
                    })}
                    <p class="field-error" role="alert">{err}</p>
                    <Show when=move || !busy.get() && list.with(Vec::is_empty)>
                        <p class="hint">{m.empty}</p>
                    </Show>
                    <ul class="set-list" aria-busy=move || busy.get().to_string()>
                        <For each=move || list.get() key=|r| (r.id.clone(), r.last_used_at) let:row>
                            <McpTokenItem row=row asked=asked reload=reload />
                        </For>
                    </ul>
                </Fold>
            </li>
        </Show>
    }
}
