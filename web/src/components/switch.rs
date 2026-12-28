//! On or off: a row that turns it.

use leptos::prelude::*;

/// On or off: the whole row turns it.
#[component]
pub(crate) fn Switch(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] line: Signal<String>,
    #[prop(into)] on: Signal<bool>,
    #[prop(optional, into)] off: Signal<bool>,
    #[prop(into)] id: String,
    set: Callback<bool>,
) -> impl IntoView {
    let about = format!("{id}-about");
    let described = about.clone();
    view! {
        <button type="button" class="bare srow" role="switch" id=id aria-checked=move || on.get().to_string() aria-label=title aria-describedby=described disabled=off on:click=move |_| set.run(!on.get_untracked())>
            <span class="text" id=about><span class="title" aria-hidden="true">{title}</span><Show when=move || !line.with(String::is_empty)><span class="sub">{line}</span></Show></span>
            <span class="switch" aria-hidden="true"></span>
        </button>
    }
}
