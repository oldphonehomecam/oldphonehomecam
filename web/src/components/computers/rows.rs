//! A home with several computers (docs/design/09-settings.md, Home computers), in Settings. With one computer
//! none of this shows.

use crate::actions::homes::computers::{ComputerSay, computer_line, computers_of};
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::components::fold::Fold;
use crate::locales::{fill, w};
use domain::ComputerHealth;
use leptos::prelude::*;
use protocol::ComputerAct;

/// In Settings: the home's computers, and the owner's choices about each.
#[component]
pub(crate) fn ComputerRows(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let all = computers_of(home);
    let ids = Memo::new(move |_| {
        all.with(|v| {
            v.iter()
                .filter(|c| c.code.is_none())
                .map(|c| (c.id.clone(), c.main))
                .collect::<Vec<_>>()
        })
    });
    let row = move |(id, main): (String, bool)| {
        let id = StoredValue::new(id);
        let this = Memo::new(move |was: Option<&ComputerHealth>| {
            all.with(|v| v.iter().find(|c| id.with_value(|i| c.id == *i)).cloned())
                .or_else(|| was.cloned())
                .unwrap_or_default()
        });
        let say = ComputerSay::new(ctx, home);
        let open = RwSignal::new(false);
        let text = Signal::derive(move || this.with(|c| computer_line(ctx, c, &home.tz())));
        let name = move || this.with(|c| c.name.clone());
        view! {
            <li><Fold title=Signal::derive(name) line=text open=open>
                {if main {
                    view! { <p>{w().computers.it_does_everything_whenever_its}</p> }.into_any()
                } else {
                    view! {
                        <p>{w().computers.it_keeps_a_copy_of}</p>
                        {say.error()}
                        <div class="actions">
                            <button type="button" class="secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Main, fill(w().computers.is_the_main_computer_now, &[("name", &name())]))>{w().computers.make_it_the_main_computer}</button>
                            <button type="button" class="danger-secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Remove, fill(w().computers.was_taken_out, &[("name", &name())]))>{w().computers.take_it_out}</button>
                        </div>
                        <p class="hint">{w().computers.taken_out_it_keeps_the}</p>
                    }.into_any()
                }}
            </Fold></li>
        }
    };
    view! {
        <Show when=move || ids.with(|v| v.len() > 1)>
            <h2>{w().computers.home_computers}</h2>
            <ul class="set-list"><For each=move || ids.get() key=Clone::clone let:c>{row(c)}</For></ul>
        </Show>
    }
}
