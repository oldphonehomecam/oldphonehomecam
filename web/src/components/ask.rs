//! A question before something that can't be undone.

use crate::adapters::page::focus_soon;
use leptos::prelude::*;

/// A question in place of what it's about, before something that can't be undone: what goes, "Keep it"
/// (focused) and the act.
#[component]
pub(crate) fn Ask(
    #[prop(into)] question: Signal<String>,
    #[prop(into)] keep: String,
    #[prop(into)] act: String,
    #[prop(into)] acting: String,
    busy: Signal<bool>,
    #[prop(into)] error: Signal<String>,
    #[prop(optional, into)] off: Signal<bool>,
    on_keep: Callback<()>,
    on_act: Callback<()>,
) -> impl IntoView {
    focus_soon(".askbox .keep");
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            e.stop_propagation();
            on_keep.run(());
        }
    };
    view! {
        <div class="askbox" role="group" aria-label=move || question.get() on:keydown=keys>
            <p>{question}</p>
            <Show when=move || !error.with(String::is_empty)><p class="field-error" role="alert">{error}</p></Show>
            <div class="actions">
                <button type="button" class="secondary keep" disabled=busy on:click=move |_| on_keep.run(())>{keep}</button>
                <button type="button" class="danger" disabled=move || busy.get() || off.get() aria-busy=move || busy.get().to_string() on:click=move |_| on_act.run(())>
                    {move || if busy.get() { acting.clone() } else { act.clone() }}
                </button>
            </div>
        </div>
    }
}
