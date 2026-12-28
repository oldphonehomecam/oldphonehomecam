//! The cameras that ask to join.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::joining::Joining;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::components::ask::Ask;
use crate::locales::{fill, rich, w};
use crate::models::join_stage::JoinStage;
use leptos::prelude::*;

/// The cameras that ask to join: the owner says of one at a time whether it's theirs.
#[component]
pub(crate) fn JoinRequests(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let waiting = Memo::new(move |_| {
        home.info.with(|s| {
            s.cameras
                .iter()
                .filter(|c| c.pending)
                .map(|c| c.id.clone())
                .collect::<Vec<_>>()
        })
    });
    let first = Memo::new(move |_| waiting.with(|w| w.first().cloned()));
    let more = Memo::new(move |_| waiting.with(Vec::len).saturating_sub(1));
    move || {
        let id = first.get().filter(|_| ctx.owner.get())?;
        Some(view! { <JoinRequest home=home id=id more=more /> })
    }
}

#[component]
pub(crate) fn JoinRequest(home: HomeCtx, id: String, more: Memo<usize>) -> impl IntoView {
    let j = Joining::new(expect_context::<Ctx>(), home, id);
    let name = j.name;
    view! {
        <div class="ask" role="group" aria-label=move || fill(w().tiles.tile_wants_to_join, &[("name", &name.get())])>
            <p>{rich(w().tiles.join_prompt, |key| (key == "name").then(|| view! { <b translate="no">{name}</b> }.into_any()))}{move || (more.get() > 0).then(|| fill(w().tiles.more_after_it, &[("value", &more.get())]))}</p>
            {move || join_actions(j)}
        </div>
    }
}

/// What the owner can answer.
pub(crate) fn join_actions(j: Joining) -> AnyView {
    let Joining {
        stage,
        busy,
        err,
        ask,
        name,
        ..
    } = j;
    match (j.blocked(), stage.get()) {
        (Some(why), _) => view! { <p class="hint">{why}</p> }.into_any(),
        (None, JoinStage::Refusing) => view! {
            <Ask question=fill(w().tiles.turn_away_to_ask_again, &[("name", &name.get_untracked())]) keep=w().tiles.keep_it_waiting act=w().tiles.turn_away acting=w().tiles.turning_away
                busy=busy.into() error=err on_keep=Callback::new(move |()| ask.close()) on_act=Callback::new(move |()| j.act(false)) />
        }
        .into_any(),
        (None, s) => view! {
            <Show when=move || !err.with(String::is_empty)><p class="field-error" role="alert">{err}</p></Show>
            <div class="actions">
                <button type="button" class="yes" disabled=busy aria-busy=move || busy.get().to_string() on:click=move |_| j.act(true)>{if s == JoinStage::Adding { w().tiles.adding } else { w().tiles.add_it }}</button>
                <button type="button" class="quiet no" disabled=busy on:click=move |_| { err.set(String::new()); stage.set(JoinStage::Refusing); ask.open(); }>{w().tiles.not_mine}</button>
            </div>
        }
        .into_any(),
    }
}
