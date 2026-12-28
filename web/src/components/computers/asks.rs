//! A computer that asks to join a home, by the code both show.

use crate::actions::homes::computers::{ComputerSay, computers_of};
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::locales::{fill, rich, w};
use leptos::prelude::*;
use protocol::ComputerAct;

impl ComputerSay {
    pub(crate) fn error(self) -> impl IntoView {
        view! { <span class="field-error block" role="alert">{self.err}</span> }
    }
}

/// Computers that ask to join, over the cameras: the owner compares the code.
#[component]
pub(crate) fn ComputerAsks(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let all = computers_of(home);
    let asks = Memo::new(move |_| {
        all.with(|v| {
            v.iter()
                .filter_map(|c| Some((c.id.clone(), c.name.clone(), c.code.clone()?)))
                .collect::<Vec<_>>()
        })
    });
    let say = ComputerSay::new(ctx, home);
    view! {
        <Show when=move || ctx.owner.get() && !ctx.is_read_only()>
            <For each=move || asks.get() key=Clone::clone let((id, name, code))>
                {
                    let (id, name) = (StoredValue::new(id), StoredValue::new(name));
                    view! {
                        <div class="notice warn">
                            <div class="text">
                                <p class="l1">{fill(w().computers.wants_to_join_as_another, &[("name", &name.get_value())])}</p>
                                " "
                                <p class="l2">{rich(w().computers.compare_code, |key| (key == "code").then(|| view! { <strong class="code">{code.clone()}</strong> }.into_any()))}</p>
                                {say.error()}
                            </div>
                            <div class="actions">
                                <button type="button" class="secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Approve, fill(w().computers.is_one_of_the_homes, &[("name", &name.get_value())]))>{w().computers.let_it_in}</button>
                                <button type="button" class="quiet" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Remove, w().computers.turned_away.into())>{w().computers.no}</button>
                            </div>
                        </div>
                    }
                }
            </For>
        </Show>
    }
}
