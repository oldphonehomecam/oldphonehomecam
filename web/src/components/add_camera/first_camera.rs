//! A home with no camera yet.

use crate::actions::adding::look_out::this_device;
use crate::actions::layer::Layer;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page::focus_soon;
use crate::components::add_camera::steps::Steps;
use crate::components::add_camera::window::Window;
use crate::locales::w;
use leptos::prelude::*;

/// A home with no camera yet: making the first one is what the page is for.
#[component]
pub(crate) fn FirstCamera(home: HomeCtx, id: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let several = move || ctx.homes.with(|v| v.len() > 1);
    let id = StoredValue::new(id);
    let wifi = Layer::new().on_close(move || focus_soon(id.with_value(|i| format!("#{i}"))));
    let (home_id, name) = home
        .info
        .with_untracked(|s| (StoredValue::new(s.id.clone()), StoredValue::new(s.name.clone())));
    let steps = Memo::new(move |_| ctx.owner.get() && !ctx.is_read_only());
    let title = move || {
        if several() {
            w().pair.no_cameras_here_yet
        } else {
            w().pair.make_your_first_camera
        }
    };
    move || {
        if steps.get() {
            view! {
                <section class="first-camera">
                    <h2 id=id.get_value() tabindex="-1">{title}</h2>
                    <Steps home=home wifi=Callback::new(move |()| wifi.open()) />
                    <Show when=move || wifi.is_open()>
                        <Window home_id=home_id.get_value() home_name=name.get_value() wifi_first=true on_close=Callback::new(move |_| wifi.close()) />
                    </Show>
                </section>
            }
            .into_any()
        } else if ctx.is_read_only() {
            view! { <section class="first-camera"><h2>{w().pair.no_cameras}</h2><p>{w().pair.this_account_cant_add_any}</p></section> }.into_any()
        } else {
            let here = this_device(ctx, &home_id.get_value());
            view! {
                <section class="first-camera">
                    <h2>{w().pair.no_cameras_yet}</h2>
                    <p>{w().pair.an_old_phone_or_laptop}</p>
                    {move || here.get().map(|h| view! { <div class="actions"><a class="button" rel="external" href=h>{w().shared.use_as_camera}</a></div> })}
                </section>
            }
            .into_any()
        }
    }
}
