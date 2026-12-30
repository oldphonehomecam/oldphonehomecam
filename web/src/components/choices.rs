//! One of a few, side by side.

use crate::adapters::storage;
use crate::components::icon;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// One of a few, side by side: a tap chooses and saves, the arrow keys do nothing. A stored value that
/// isn't offered stands first as its own choice, "900p (now)", while the page is open.
pub(crate) fn choices<T: Clone + PartialEq + Send + Sync + 'static>(
    label: &'static str,
    list: impl Fn() -> Vec<(T, String, &'static str)> + Send + Sync + 'static,
    now: Signal<T>,
    odd: impl Fn(&T) -> String + Send + Sync + 'static,
    off: Signal<bool>,
    set: impl Fn(T) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let list = Memo::new(move |_| list());
    let other = Memo::new(move |was: Option<&Option<T>>| {
        let n = now.get();
        list.with(|l| (!l.iter().any(|o| o.0 == n)).then_some(n)).or_else(|| {
            was.cloned()
                .flatten()
                .filter(|w| list.with(|l| !l.iter().any(|o| o.0 == *w)))
        })
    });
    let all = move || {
        other
            .get()
            .map(|v| (odd(&v), v, "", true))
            .into_iter()
            .chain(list.get().into_iter().map(|(v, w, small)| (w, v, small, false)))
            .collect::<Vec<_>>()
    };
    let id = format!("ch-{}", storage::random_id(6));
    let named = id.clone();
    view! {
        <div class="field" role="group" aria-labelledby=named>
            <p class="lab" id=id>{label}</p>
            <div class="seg">
                <For each=all key=|o| (o.0.clone(), o.3) let((word, value, small, own))>
                    {
                        let v = StoredValue::new(value);
                        let on = Memo::new(move |_| v.with_value(|v| now.with(|n| n == v)));
                        let wide = word.chars().count() > 13;
                        view! {
                            <button type="button" class:wide=wide aria-pressed=move || on.get().to_string() disabled=off on:click=move |_| set(v.get_value())>
                                <span>{move || if own && on.get() { fill(w().settings.current_choice, &[("choice", &word)]) } else { word.clone() }}{(!small.is_empty()).then(|| view! { <small>{small}</small> })}</span>
                            </button>
                        }
                    }
                </For>
            </div>
        </div>
    }
}

/// Why nothing can be changed now: once, on top.
pub(crate) fn off_line(words: Signal<Option<String>>) -> impl IntoView {
    move || {
        words
            .get()
            .map(|w| view! { <p class="set-off" role="status">{icon::offline()}<span>{w}</span></p> })
    }
}
