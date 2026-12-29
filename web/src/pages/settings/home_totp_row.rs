//! Optional 6-digit authenticator code for the home computer's owner password (`docs/SIGN-IN.md` step 3).

use crate::actions::connection::owner_login::lan_login_key;
use crate::actions::state::ctx::Ctx;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::{http, me, storage};
use crate::components::fold::Fold;
use crate::locales::{fill, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::Me;

fn bearer(ctx: Ctx) -> String {
    ctx.client
        .try_get_untracked()
        .flatten()
        .and_then(|c| storage::local_get(&lan_login_key(&c)))
        .unwrap_or_default()
}

fn run_step<F, Fut>(busy: RwSignal<bool>, err: RwSignal<Option<String>>, f: F)
where
    F: FnOnce() -> Fut + 'static,
    Fut: Future<Output = crate::models::res::Res<()>> + 'static,
{
    busy.set(true);
    err.set(None);
    spawn_local(async move {
        if let Err(e) = f().await {
            let _ = err.try_set(Some(reason_sentence(&e)));
        }
        let _ = busy.try_set(false);
    });
}

#[component]
pub(crate) fn HomeTotpRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, enabled, busy) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(false));
    let (secret, code, err) = (
        RwSignal::new(None::<String>),
        RwSignal::new(String::new()),
        RwSignal::new(None::<String>),
    );
    Effect::new(move |_| {
        if ctx.lan.get() && open.get() {
            spawn_local(async move {
                if let Ok(Me::AtHome { has_totp, .. }) = me::me().await {
                    let _ = enabled.try_set(has_totp);
                }
            });
        }
    });
    let start = move |_| {
        let tok = bearer(ctx);
        run_step(busy, err, move || async move {
            let r: serde_json::Value = http::read_auth("POST", "/api/owner/totp/start", None, &tok).await?;
            let _ = secret.try_set(r["secret"].as_str().map(str::to_string));
            Ok(())
        });
    };
    let enable = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let (tok, c) = (bearer(ctx), code.get_untracked());
        run_step(busy, err, move || async move {
            let body = serde_json::json!({ "code": c.trim() });
            http::ask_auth("POST", "/api/owner/totp/enable", Some(body), Some(&tok)).await?;
            let _ = (enabled.try_set(true), secret.try_set(None), code.try_set(String::new()));
            Ok(())
        });
    };
    let disable = move |_| {
        let tok = bearer(ctx);
        run_step(busy, err, move || async move {
            http::ask_auth("DELETE", "/api/owner/totp", None, Some(&tok)).await?;
            let _ = enabled.try_set(false);
            Ok(())
        });
    };
    let line = Signal::derive(move || {
        if enabled.get() {
            w().auth.home_code_on
        } else {
            w().auth.home_code_off
        }
        .to_string()
    });
    view! {
        <li>
            <Fold title=Signal::stored(w().auth.home_code.to_string()) line=line open=open>
                <p class="hint">{w().auth.home_code_hint}</p>
                <Show when=move || enabled.get()><button type="button" disabled=busy on:click=disable>{w().auth.home_code_turn_off}</button></Show>
                <Show when=move || !enabled.get() && secret.with(Option::is_none)><button type="button" disabled=busy on:click=start>{w().auth.home_code_turn_on}</button></Show>
                {move || secret.get().map(|s| view! {
                    <p class="hint">{fill(w().auth.home_code_secret, &[("secret", &s)])}</p>
                    <form class="ask-form" on:submit=enable>
                        <input type="text" inputmode="numeric" autocomplete="one-time-code" maxlength="8" disabled=busy prop:value=code on:input=move |e| code.set(event_target_value(&e)) />
                        <button type="submit" disabled=busy>{w().auth.home_code_confirm}</button>
                    </form>
                })}
                <p class="field-error" role="alert">{move || err.get()}</p>
            </Fold>
        </li>
    }
}
