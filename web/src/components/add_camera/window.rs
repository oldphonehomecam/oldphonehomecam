//! "Add a camera", over the page.

use crate::actions::adding::window::AddWindow;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::adapters::page::focus_soon;
use crate::components::add_camera::added::Added;
use crate::components::add_camera::steps::Steps;
use crate::components::ask::Ask;
use crate::components::icon;
use crate::components::wifi::add::AddWifi;
use crate::locales::{rich, w};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// The window mod.rs opens. `on_close` closes it, and gets the camera that was added.
#[component]
pub(crate) fn AddCameraModal(home_id: String, home_name: String, on_close: Callback<Option<String>>) -> impl IntoView {
    view! { <Window home_id=home_id home_name=home_name on_close=on_close wifi_first=false /> }
}

/// `on_close` takes away the history step the window came with, however it was opened.
#[component]
pub(crate) fn Window(
    home_id: String,
    home_name: String,
    on_close: Callback<Option<String>>,
    wifi_first: bool,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = HomeCtx::follow(ctx, home_id);
    let home_name = StoredValue::new(home_name);
    let a = AddWindow::new(ctx, home, on_close, wifi_first);
    let AddWindow {
        dialog,
        wifi,
        added,
        asking,
        guard,
        ..
    } = a;
    Effect::new(move |_| {
        if let Some(d) = dialog.get()
            && !d.open()
        {
            let _ = d.show_modal();
            focus_soon("#add-camera-title");
        }
    });
    // on the page beside it: the dialog itself, not something in it. Not once something is typed
    let beside = move |e: leptos::ev::MouseEvent| {
        if e.target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlDialogElement>().ok())
            .is_some()
            && !a.typed()
        {
            a.close();
        }
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            a.close();
        }
    };
    let several = ctx.homes.with_untracked(|v| v.len() > 1);
    let to_wifi = Callback::new(move |()| {
        wifi.set(true);
        focus_soon("#wifi-title");
    });
    view! {
        <dialog class="modal" node_ref=dialog aria-labelledby="add-camera-title" on:click=beside on:keydown=keys
            on:cancel=move |e: web_sys::Event| { e.prevent_default(); a.close(); }
            on:input=move |_| if a.typed() { guard.open() }>
            <div class="modal-body">
                <div class="modal-head">
                    <h2 id="add-camera-title" tabindex="-1">{if several {
                        rich(w().pair.add_to_home, |key| (key == "home").then(|| view! { <span translate="no">{home_name.get_value()}</span> }.into_any()))
                    } else {
                        vec![w().shared.add_camera.into_any()]
                    }}</h2>
                    <button type="button" id="add-camera-close" class="bare square" title=w().shared.close aria-label=w().shared.close on:click=move |_| a.close()>{icon::close()}</button>
                </div>
                <Show when=move || asking.get()>
                    <Ask question=w().pair.leave_what_you_typed_is keep=w().pair.stay act=w().pair.leave acting=w().pair.leaving busy=Signal::stored(false) error=Signal::stored(String::new())
                        on_keep=Callback::new(move |()| guard.close()) on_act=Callback::new(move |()| a.leave(None)) />
                </Show>
                {move || if let Some((id, name)) = added.get() {
                    let new = StoredValue::new(id.clone());
                    view! {
                        <Added home=home id=id name=name done=Callback::new(move |()| a.leave(Some(new.get_value())))
                            another=Callback::new(move |()| { a.look_again(); added.set(None); focus_soon("#add-camera-title"); }) />
                    }.into_any()
                } else if wifi.get() {
                    view! { <AddWifi on_close=Callback::new(move |id| a.leave(id)) on_back=Callback::new(move |()| { a.look_again(); wifi.set(false); focus_soon("#add-camera-title"); }) /> }.into_any()
                } else {
                    view! { <Steps home=home wifi=to_wifi /> }.into_any()
                }}
            </div>
        </dialog>
    }
}
