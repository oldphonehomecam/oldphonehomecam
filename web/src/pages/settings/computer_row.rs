//! A home's computer, and a code to link one.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::settings::home_change::{home_row_title, home_url};
use crate::actions::settings::op::Op;
use crate::adapters::{http, page};
use crate::components::ask::Ask;
use crate::components::fold::Fold;
use crate::locales::{rich, w};
use leptos::prelude::*;

/// The home computer's link to this account: its state, and a code for a new one.
#[component]
pub(crate) fn ComputerRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let code = ComputerCode::new(ctx, home);
    let line = Signal::derive(move || match home.meta(ctx) {
        Some(m) if m.computer_connected => w().settings_page.connected.to_string(),
        Some(m) if m.has_computer => w().settings_page.offline.into(),
        _ => w().settings_page.none_cameras_record_straight_to.into(),
    });
    let body = move || match code.token.get() {
        Some(t) => code.made(t).into_any(),
        None => code.ask().into_any(),
    };
    view! { <li><Fold title=Signal::stored(home_row_title(home, several, w().settings_page.home_computer, w().settings_page.home_computer_home)) line=line open=code.open>{body}</Fold></li> }
}

/// A code that links a home computer to this account.
#[derive(Clone, Copy)]
pub(crate) struct ComputerCode {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) open: RwSignal<bool>,
    pub(crate) op: Op,
    pub(crate) token: RwSignal<Option<String>>,
    pub(crate) copied: RwSignal<bool>,
    /// before the code in use stops working
    pub(crate) asking: RwSignal<bool>,
    /// the home has a computer already
    pub(crate) has: Memo<bool>,
}

impl ComputerCode {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx) -> Self {
        let (open, op) = (RwSignal::new(false), Op::new());
        let (token, copied) = (RwSignal::new(Option::<String>::None), RwSignal::new(false));
        let asking = RwSignal::new(false);
        let has = Memo::new(move |_| home.meta(ctx).is_some_and(|m| m.has_computer));
        // shown once: closing the row forgets it
        Effect::new(move |_| {
            if !open.get() {
                token.set(None);
                copied.set(false);
                asking.set(false);
            }
        });
        Self {
            ctx,
            home,
            open,
            op,
            token,
            copied,
            asking,
            has,
        }
    }

    pub(crate) fn make(self) {
        let Self { op, token, .. } = self;
        self.asking.set(false);
        let url = home_url(self.home, "/token");
        op.run(
            w().settings.make_code_failed,
            async move { http::fetch_method("POST", &url, None).await },
            move |body| {
                let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                let origin = page::window().location().origin().unwrap_or_default();
                token.set(v["computer_token"].as_str().map(|t| {
                    format!(
                        "CLOUD_URL={origin}\nHOME_ID={}\nCOMPUTER_TOKEN={t}",
                        v["id"].as_str().unwrap_or_default()
                    )
                }));
            },
        );
    }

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
            <p class="hint">{w().settings_page.a_linux_computer_at_home}</p>
            <Show when=move || asking.get() fallback=move || view! {
                <div class="actions">
                    <button type="button" class="secondary" disabled=move || op.busy.get() || !ctx.account.with(|a| a.cloud_enabled) aria-busy=move || op.busy.get().to_string()
                        on:click=move |_| if has.get_untracked() { asking.set(true) } else { self.make() }>
                        {move || if op.busy.get() { w().settings_page.making } else { w().settings_page.make_a_new_code }}
                    </button>
                </div>
            }>
                <Ask question=w().settings_page.the_home_computer_is_cut.to_string() keep=w().shared.keep_it act=w().settings_page.make_a_new_code acting=w().settings_page.making
                    busy=op.busy.into() error=op.err on_keep=Callback::new(move |()| asking.set(false)) on_act=Callback::new(move |()| self.make()) />
            </Show>
            {op.error()}
        }
    }
}
