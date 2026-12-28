//! A row that opens in place.

use crate::adapters::storage;
use crate::components::icon;
use leptos::prelude::*;

/// A row's words: what it is, and how it is now.
pub(crate) fn row_words(title: Signal<String>, line: Signal<String>) -> impl IntoView {
    view! { <span class="text"><span class="title">{title}</span><Show when=move || !line.with(String::is_empty)><span class="sub">{line}</span></Show></span> }
}

/// A row that opens in place (▾): what it is, how it is set now, and its form.
#[component]
pub(crate) fn Fold(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] line: Signal<String>,
    open: RwSignal<bool>,
    #[prop(optional, into)] id: String,
    children: ChildrenFn,
) -> impl IntoView {
    let children = StoredValue::new(children);
    let id = StoredValue::new(if id.is_empty() {
        format!("set-{}", storage::random_id(6))
    } else {
        id
    });
    view! {
        <button type="button" class="bare srow" id=id.get_value() aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>
            {row_words(title, line)}<span class="chev">{icon::next()}</span>
        </button>
        <Show when=move || open.get()><div class="fold-body" role="group" aria-labelledby=id.get_value()>{children.with_value(|c| c())}</div></Show>
    }
}
