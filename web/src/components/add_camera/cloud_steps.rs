//! What to do on the old phone, from outside: read a code.

use crate::actions::adding::pair_code::PairCode;
use crate::actions::state::home_ctx::HomeCtx;
use crate::components::setup_paths::{PathKind, SetupPaths};
use crate::locales::{fill, w};
use crate::models::pair_code::Code;
use crate::services::qr_path::qr_path;
use leptos::prelude::*;

#[component]
pub(crate) fn CloudSteps(home: HomeCtx) -> impl IntoView {
    let p = PairCode::new(home);
    view! {
        <ol class="steps">
            <li>{w().pair.install_step}</li>
            <li>{w().pair.scan_step}</li>
            <li>{w().pair.point_it_at_this_code}</li>
        </ol>
        {move || code_card(p, p.code.get())}
    }
}

/// The code for the old phone, or why there is none.
pub(crate) fn code_card(p: PairCode, code: Code) -> AnyView {
    match code {
        Code::Loading => view! { <div class="qr-card"><div class="sk qr-sk" aria-hidden="true"></div></div><p class="hint" role="status">{w().pair.making_the_code}</p> }.into_any(),
        Code::Ready(q) => {
            let size = q.qr_size + 8;
            view! {
                <div class="qr-card">
                    <svg class="qr-svg" viewBox=format!("-4 -4 {size} {size}") role="img" aria-label=w().pair.code_label>
                        <rect x="-4" y="-4" width=size height=size fill="#ffffff" />
                        <path d=qr_path(&q.qr_rows) fill="#000000" />
                    </svg>
                </div>
                <p class="hint">{w().pair.code_hint}</p>
            }
            .into_any()
        }
        Code::Forbidden => view! {
            <p class="field-error" role="alert">{w().pair.this_account_cant_add_cameras}</p>
            <SetupPaths kind=PathKind::AddCamera hide_hint=true />
        }
        .into_any(),
        Code::Failed(why) => view! {
            <p class="field-error" role="alert">{fill(w().pair.the_code_didnt_come, &[("why", &why)])}</p>
            <div class="actions"><button type="button" class="secondary" on:click=move |_| { p.code.set(Code::Loading); p.ask(); }>{w().shared.try_again}</button></div>
        }
        .into_any(),
    }
}
