//! The first page's control: Settings, or the way to log in.

use crate::actions::homes::ctx::Ctx;
use crate::adapters::android;
use crate::components::icon;
use crate::locales::w;
use leptos::prelude::*;
use leptos_router::components::A;

/// The first page's control: the owner's Settings, or at home the way to log in. The Android app has
/// its own tab for a cloud home's settings.
#[component]
pub(crate) fn HomeControl() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let click = move |_| {
        if let Some(f) = ctx.frame.owner_click.get_untracked() {
            f.run(());
        }
    };
    move || {
        if ctx.owner.get() {
            (!android::in_app() || ctx.lan.get())
                .then(|| view! { <A href=android::settings_url() attr:class="gear" attr:aria-label=w().settings.title attr:title=w().settings.title>{icon::settings()}</A> }.into_any())
        } else {
            ctx.lan.get().then(|| view! { <button id="owner-btn" class="quiet" aria-haspopup="dialog" on:click=click>{w().page.owner_log_in}</button> }.into_any())
        }
    }
}
