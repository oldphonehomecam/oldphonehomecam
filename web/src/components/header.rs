//! A page's header.

use crate::adapters::page;
use crate::components::icon;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// A page's header: the way back (or the app's sign, up to the top), its title, and one control.
#[component]
pub(crate) fn Header(
    /// where Back leads, in words, and what it does; none: this is the first page
    #[prop(optional)]
    back: Option<(Signal<String>, Callback<()>)>,
    #[prop(into)] title: Signal<String>,
    /// the title's id: focus goes there
    id: &'static str,
    /// under the title (which home)
    #[prop(optional, into)]
    under: Option<Signal<String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let top = move |e: leptos::ev::MouseEvent| {
        e.prevent_default();
        page::window().scroll_to_with_x_and_y(0.0, 0.0);
    };
    let is_first = back.is_none();
    view! {
        <header class="bar">
            {match back {
                Some((to, go)) => view! {
                    <button class="bare back" aria-label=move || fill(w().shared.parts_back_to, &[("value", &to.get())]) title=move || to.get() on:click=move |_| go.run(())>{icon::back()}</button>
                }.into_any(),
                None => view! { <a class="mark" href="/watch" aria-label=w().shared.parts_old_phone_home_camera_to on:click=top><img src="/icons/icon.svg" alt="" width="28" height="28" /></a> }.into_any(),
            }}
            <h1 id=id tabindex="-1" class:first=is_first>
                <span translate="no">{title}</span>
                {under.map(|u| view! { <Show when=move || !u.with(String::is_empty)><small translate="no">{u}</small></Show> })}
            </h1>
            <div class="end">{children.map(|c| c())}</div>
        </header>
    }
}
