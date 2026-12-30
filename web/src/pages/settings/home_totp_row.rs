//! Optional 6-digit authenticator code for the home computer's owner password (B4).

use crate::actions::settings::home_totp::HomeTotp;
use crate::actions::state::ctx::Ctx;
use crate::adapters::me;
use crate::adapters::page::focus_soon;
use crate::components::ask::Ask;
use crate::components::fold::Fold;
use crate::locales::w;
use crate::pages::settings::home_totp_setup::{HomeTotpSetup, lost_phone_hint};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::Me;

#[component]
pub(crate) fn HomeTotpRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let open = RwSignal::new(false);
    let t = HomeTotp::new(ctx);

    Effect::new(move |_| {
        if ctx.lan.get() {
            spawn_local(async move {
                if let Ok(Me::AtHome { has_totp, .. }) = me::me().await {
                    let _ = t.enabled.try_set(Some(has_totp));
                }
            });
        }
    });

    let line = Signal::derive(move || match t.enabled.get() {
        Some(true) => w().auth.home_code_on.into(),
        Some(false) => w().auth.home_code_off.into(),
        None => String::new(),
    });
    let line_ok = Signal::derive(move || t.enabled.get() == Some(true));
    let on_enable = Callback::new(move |digits: String| t.set_enabled(Some(digits)));
    let on_disable = Callback::new(move |()| t.set_enabled(None));
    let cancel_setup = Callback::new(move |()| {
        t.secret.set(None);
        t.err.set(None);
        focus_soon("#home-totp-on-btn");
    });
    let cancel_off = Callback::new(move |()| {
        t.confirm_off.set(false);
        t.err.set(None);
        focus_soon("#home-totp-off-btn");
    });

    view! {
        <li>
            <Fold title=Signal::stored(w().auth.home_code.to_string()) line=line line_ok=line_ok open=open>
                <Show when=move || t.enabled.get() == Some(true)>
                    <p class="hint">{w().settings_page.home_code_on_detail}</p>
                    <Show when=move || t.confirm_off.get() fallback=move || view! {
                        <div class="actions">
                            <button type="button" id="home-totp-off-btn" class="danger-secondary" disabled=t.busy on:click=move |_| { t.err.set(None); t.confirm_off.set(true); }>
                                {w().auth.home_code_turn_off}
                            </button>
                        </div>
                    }>
                        <div class="totp-confirm">
                            <Ask question=w().settings_page.home_code_turn_off_confirm.to_string() keep=w().shared.cancel
                                act=w().auth.home_code_turn_off acting=w().settings_page.home_code_turning_off
                                busy=t.busy.into() error=Signal::derive(move || t.err.get().unwrap_or_default())
                                on_keep=cancel_off on_act=on_disable />
                        </div>
                    </Show>
                </Show>
                <Show when=move || t.enabled.get() != Some(true) && t.secret.with(Option::is_none)>
                    <p class="hint">{w().auth.home_code_hint}</p>
                    <div class="actions">
                        <button type="button" id="home-totp-on-btn" disabled=t.busy aria-busy=move || t.busy.get().to_string() on:click=move |_| t.start()>
                            {move || if t.busy.get() { w().settings_page.home_code_starting } else { w().auth.home_code_turn_on }}
                        </button>
                    </div>
                    {lost_phone_hint()}
                </Show>
                {move || t.secret.get().map(|s| view! { <HomeTotpSetup secret=s busy=t.busy err=t.err on_enable=on_enable on_cancel=cancel_setup /> })}
                <Show when=move || !t.confirm_off.get()><p class="field-error" id="home-totp-err" role="alert">{move || t.err.get()}</p></Show>
                <Show when=move || t.need_login.get()>
                    <div class="actions"><button type="button" class="secondary" on:click=move |_| ctx.owner.set(false)>{w().settings_page.home_code_log_in_again}</button></div>
                </Show>
                {move || t.status.get().map(|msg| view! { <p class="totp-ok" role="status">"✓ " {msg}</p> })}
            </Fold>
        </li>
    }
}
