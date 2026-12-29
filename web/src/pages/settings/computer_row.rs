//! A home's computer, and a code to link one.

use crate::actions::settings::home_change::home_row_title;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page;
use crate::components::ask::Ask;
use crate::components::fold::Fold;
use crate::locales::{rich, w};
use crate::pages::settings::computer_code::ComputerCode;
use leptos::prelude::*;

/// The home computer's link to this account: its state, and a code for a new one.
#[component]
pub(crate) fn ComputerRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let code = ComputerCode::new(ctx, home);
    let line = Signal::derive(move || match home.row(ctx) {
        Some(m) if m.computer_connected => w().settings_page.connected.to_string(),
        Some(m) if m.has_computer => w().settings_page.offline.into(),
        _ => w().settings_page.no_home_computer.into(),
    });
    let body = move || match code.token.get() {
        Some(t) => code.made(t).into_any(),
        None => code.ask().into_any(),
    };
    view! { <li><Fold title=Signal::stored(home_row_title(home, several, w().settings_page.home_computer, w().settings_page.home_computer_home)) line=line open=code.open>{body}</Fold></li> }
}

impl ComputerCode {
    /// The code `t`, and where it goes.
    pub(crate) fn made(self, t: String) -> impl IntoView {
        let copied = self.copied;
        let copy = t.clone();
        view! {
            <p>{rich(w().settings_page.computer_code, |key| (key == "path").then(|| view! { <code>"~/.config/homecam/cloud.env"</code> }.into_any()))}</p>
            <pre class="code-box">{t}</pre>
            <div class="actions">
                <button type="button" on:click=move |_| { page::copy_text(&copy); copied.set(true); }>{move || if copied.get() { w().settings_page.copied } else { w().settings_page.copy }}</button>
            </div>
        }
    }

    pub(crate) fn ask(self) -> impl IntoView {
        let Self {
            ctx, op, asking, has, ..
        } = self;
        view! {
            <p class="hint">{w().settings_page.home_computer_hint}</p>
            <Show when=move || asking.get() fallback=move || view! {
                <div class="actions">
                    <button type="button" class="secondary" disabled=move || op.busy.get() || !ctx.account.with(|a| a.limits.cloud_enabled) aria-busy=move || op.busy.get().to_string()
                        on:click=move |_| if has.get_untracked() { asking.set(true) } else { self.make() }>
                        {move || if op.busy.get() { w().settings_page.making } else { w().settings_page.make_a_new_code }}
                    </button>
                </div>
            }>
                <Ask question=w().settings_page.new_code_question.to_string() keep=w().shared.keep_it act=w().settings_page.make_a_new_code acting=w().settings_page.making
                    busy=op.busy.into() error=op.err on_keep=Callback::new(move |()| asking.set(false)) on_act=Callback::new(move |()| self.make()) />
            </Show>
            {op.error()}
        }
    }
}
