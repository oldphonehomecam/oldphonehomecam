//! Which place a camera is in, in its settings.

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::homes::say_place::say_place;
use crate::actions::settings::gone::Gone;
use crate::actions::settings::op::Op;
use crate::components::fold::Fold;
use crate::components::place::new_place::NewPlace;
use crate::locales::{fill, w};
use domain::Camera;
use leptos::prelude::*;

/// In a camera's settings, when there are several places: which one it is in. A home computer's
/// cameras are where that computer is.
#[component]
pub(crate) fn PlaceSetting(
    home: HomeCtx,
    camera: Memo<Option<Camera>>,
    moved: Callback<Gone>,
    #[prop(into)] off: Signal<bool>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let naming = RwSignal::new(false);
    let select = NodeRef::<leptos::html::Select>::new();
    let cancel = Callback::new(move |()| {
        op.err.set(String::new());
        naming.set(false);
        if let Some(s) = select.get_untracked() {
            s.set_value(&home.info.with_untracked(|s| s.id.clone()));
            let _ = s.focus();
        }
    });
    let id = move || camera.with_untracked(|c| c.as_ref().map(|c| (c.id.clone(), c.name.clone())));
    let shown = Memo::new(move |_| {
        let one = camera.with(|c| c.as_ref().map(|c| c.id.clone()));
        ctx.homes.with(|v| v.len() > 1) && one.is_some_and(|id| home.meta(ctx).is_some_and(|m| m.movable.contains(&id)))
    });
    let go = move |to: Result<String, String>| {
        let Some((id, name)) = id() else { return };
        say_place(ctx, op, home, id, to, move |place| moved.run(Gone::Moved(name, place)));
    };
    let pick = move |e: leptos::ev::Event| {
        let to = event_target_value(&e);
        op.err.set(String::new());
        naming.set(to.is_empty());
        if !to.is_empty() && to != home.info.with_untracked(|s| s.id.clone()) {
            go(Ok(to));
        }
    };
    let options = move || {
        let here = home.info.with(|s| s.id.clone());
        ctx.homes
            .get()
            .into_iter()
            .map(|s| view! { <option value=s.id.clone() selected=s.id == here>{s.name}</option> })
            .collect_view()
    };
    let open = RwSignal::new(false);
    let line = Signal::derive(move || {
        fill(
            w().place.in_its_videos_move_with,
            &[("name", &home.info.with(|s| s.name.clone()))],
        )
    });
    view! {
        <Show when=move || shown.get()>
            <li>
                <Fold title=Signal::stored(w().place.another_place.to_string()) line=line open=open>
                    <div class="field">
                        <label for="cs-place">{w().place.this_camera_is_in}</label>
                        <select id="cs-place" node_ref=select disabled=move || op.busy.get() || off.get() on:change=pick>
                            {options}
                            <option value="">{w().place.another_place_2}</option>
                        </select>
                    </div>
                    <Show when=move || naming.get()>
                        <NewPlace id="cs-new-place".into() op=op on_name=Callback::new(move |n| go(Err(n))) on_cancel=cancel />
                    </Show>
                    {op.error()}
                </Fold>
            </li>
        </Show>
    }
}
