//! The sheet "Things to check".

use crate::actions::checks::how_current::how_current;
use crate::actions::checks::open_checks::Checks;
use crate::actions::state::ctx::Ctx;
use crate::components::checks::more_details::MoreDetails;
use crate::components::checks::rows::{problem_row, state_row};
use crate::components::icon;
use crate::components::sign::sign;
use crate::locales::{fill, w};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// What the sentence opens: each thing to check and what to do; then the technical details. A sheet
/// from the right, over the page: the browser's own modal dialog, which keeps the focus in it and
/// gives it back.
#[component]
pub(crate) fn ChecksSheet(n: Checks, open_camera: Callback<String>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = n.home;
    let more = RwSignal::new(false);
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    Effect::new(move |_| {
        let open = n.sheet.is_open();
        let Some(d) = dialog.get() else { return };
        if open && !d.open() {
            let _ = d.show_modal();
        } else if !open && d.open() {
            d.close();
        }
    });
    // on the page beside it: the dialog itself, not something in it
    let beside = move |e: leptos::ev::MouseEvent| {
        if e.target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlDialogElement>().ok())
            .is_some()
        {
            n.sheet.close();
        }
    };
    let title_id = StoredValue::new(format!("checks-{}", home.info.with_untracked(|s| s.id.clone())));
    let state = Memo::new(move |_| how_current(ctx, n));
    // a camera that waits: the owner is asked on the page; here anyone reads what it waits for
    let waiting = move || {
        home.info.with(|s| {
            s.cameras
                .iter()
                .filter(|c| c.pending)
                .map(|c| c.name.clone())
                .collect::<Vec<_>>()
        })
    };
    view! {
        <dialog class="side" node_ref=dialog aria-labelledby=title_id.get_value() on:click=beside on:cancel=move |e: web_sys::Event| { e.prevent_default(); n.sheet.close(); }>
            <Show when=move || n.sheet.is_open()>
            <div class="side-body">
                <div class="head">
                    <h2 id=title_id.get_value()>{w().health.things_to_check}</h2>
                    <button type="button" class="bare square" title=w().shared.close aria-label=w().shared.close on:click=move |_| n.sheet.close()>{icon::close()}</button>
                </div>
                <Show when=move || ctx.homes.with(|v| v.len() > 1)><p class="hint" translate="no">{move || home.info.with(|s| s.name.clone())}</p></Show>
                <ul class="problems">
                    {move || state.get().map(|s| state_row(ctx, home, s))}
                    {move || n.list.get().into_iter().map(|p| problem_row(ctx, n, open_camera, p)).collect_view()}
                    {move || (!ctx.owner.get()).then(|| waiting().into_iter().map(|name| view! { <li class="problem"><span class="ico">{sign("unknown")}</span><div><h3>{fill(w().camera_health.camera_waits_for_owner, &[("w", &name)])}</h3></div></li> }).collect_view())}
                </ul>
                <Show when=move || home.health.with(Option::is_some)>
                    <button type="button" class="quiet" aria-expanded=move || more.get().to_string() on:click=move |_| more.update(|m| *m = !*m)>
                        {move || if more.get() { w().health.technical_details_open } else { w().health.technical_details_closed }}
                    </button>
                    <Show when=move || more.get()>
                        {move || home.health.get().map(|h| view! { <MoreDetails home=home h=h tz=home.tz() /> })}
                    </Show>
                </Show>
            </div>
            </Show>
        </dialog>
    }
}
