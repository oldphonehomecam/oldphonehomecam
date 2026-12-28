//! Which place a cloud camera is in (docs/design/01-home.md, Several homes). A home is one Wi-Fi: the server
//! says when a camera just added comes from another one, and the owner is asked once. Who has one home never
//! reads the word.

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::homes::say_place::say_place;
use crate::actions::settings::op::Op;
use crate::components::place::new_place::NewPlace;
use crate::locales::{fill, w};
use crate::models::home_meta::PlaceAsk;
use leptos::prelude::*;

/// The question about one camera of `home`, until it's answered.
#[component]
pub(crate) fn PlaceQuestion(home: HomeCtx, ask: PlaceAsk) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let naming = RwSignal::new(false);
    let PlaceAsk { camera, name, like } = ask;
    let id = StoredValue::new(camera);
    let camera = StoredValue::new(name);
    let answer = move |to: Result<String, String>| {
        let stays = to.as_ref().ok() == Some(&home.info.with_untracked(|s| s.id.clone()));
        say_place(ctx, op, home, id.get_value(), to, move |place| {
            let camera = camera.get_value();
            ctx.frame.say(
                if stays {
                    fill(w().place.stays_here, &[("camera", &camera)])
                } else {
                    fill(w().place.is_in_now, &[("camera", &camera), ("place", &place)])
                },
                false,
            );
        });
    };
    let same = move |_| answer(Ok(home.info.with_untracked(|s| s.id.clone())));
    // another place this account already has, on that same Wi-Fi
    let known = like.and_then(|id| {
        ctx.homes
            .with_untracked(|v| v.iter().find(|s| s.id == id).map(|s| (id, s.name.clone())))
    });
    let line = known.as_ref().map_or_else(
        || w().place.is_it_in_another_place.to_string(),
        |(_, n)| fill(w().place.its_on_the_same_wi, &[("n", &n)]),
    );
    let yes = StoredValue::new(known);
    view! {
        <div class="notice info place-ask" role="group" aria-label=fill(w().place.where_is, &[("value", &camera.get_value())])>
            <div class="text">
                <p class="l1">{fill(w().place.is_on_another_wi_fi, &[("value", &camera.get_value())])}</p>
                " "
                <p class="l2">{line}</p>
            </div>
            {move || if naming.get() {
                view! { <NewPlace id=format!("place-{}", id.get_value()) op=op on_name=Callback::new(move |n| answer(Err(n))) on_cancel=Callback::new(move |()| { op.err.set(String::new()); naming.set(false); }) /> }.into_any()
            } else {
                view! {
                    <div class="actions">
                        <button type="button" class="secondary" disabled=op.busy on:click=same>{w().place.no_same_place}</button>
                        <button type="button" class="secondary" disabled=op.busy on:click=move |_| match yes.get_value() {
                            Some((id, _)) => answer(Ok(id)),
                            None => naming.set(true),
                        }>{yes.with_value(|y| y.as_ref().map_or_else(|| w().place.yes_another_place.to_string(), |(_, n)| fill(w().place.yes_in, &[("n", &n)])))}</button>
                    </div>
                }.into_any()
            }}
            {op.error()}
        </div>
    }
}

/// The questions about a home's cameras; `only` one of them.
#[component]
pub(crate) fn PlaceQuestions(home: HomeCtx, #[prop(optional, into)] only: Option<String>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let asks = Memo::new(move |_| {
        let mut v = home.meta(ctx).map_or_default(|m| m.place_asks);
        v.retain(|a| only.as_ref().is_none_or(|id| a.camera == *id));
        v
    });
    view! {
        <Show when=move || ctx.owner.get() && !ctx.is_read_only()>
            <For each=move || asks.get() key=|a| a.camera.clone() let:ask>
                <PlaceQuestion home=home ask=ask />
            </For>
        </Show>
    }
}
