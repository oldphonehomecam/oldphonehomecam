//! A page's notice.

use leptos::prelude::*;

/// A page notice (SYSTEM §16): its tone ("ok", "info", "warn", "danger"), line 1, line 2, and
/// a button.
pub(crate) fn notice(
    tone: &'static str,
    title: String,
    line: impl Into<String>,
    action: Option<(&'static str, Callback<()>)>,
) -> impl IntoView {
    let line = line.into();
    view! {
        <div class=format!("notice {tone}")>
            <div class="text">
                <p class="l1">{title}</p>
                {(!line.is_empty()).then(|| view! { " "<p class="l2">{line}</p> })}
            </div>
            {action.map(|(label, f)| view! { <button class="quiet" on:click=move |_| f.run(())>{label}</button> })}
        </div>
    }
}
