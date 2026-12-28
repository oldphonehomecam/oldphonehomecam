//! The language of the pages.

use crate::actions::language::choose;
use crate::components::choices::choices;
use crate::components::fold::Fold;
use crate::locales;
use crate::locales::lang::Lang;
use crate::locales::w;
use leptos::prelude::*;

/// The language preference belongs to this browser, across accounts and homes: a row of the times
/// list (cloud) or of the computer list (at home).
#[component]
pub(crate) fn LanguageRow() -> impl IntoView {
    let open = RwSignal::new(false);
    let saved = locales::saved();
    let error = RwSignal::new(false);
    let label = |choice: Option<Lang>| choice.map_or_else(|| w().settings_page.language_automatic, Lang::name);
    let list = move || {
        std::iter::once(None)
            .chain(Lang::ALL.map(Some))
            .map(|choice| (choice, label(choice).to_string(), ""))
            .collect()
    };
    let choose = move |choice| error.set(!choose(choice));
    view! {
        <li>
            <Fold title=Signal::stored(w().settings_page.language_title.to_string()) line=Signal::stored(label(saved).to_string()) open=open>
                {choices(w().settings_page.language_title, list, Signal::stored(saved), move |choice| label(*choice).into(), Signal::stored(false), choose)}
                <Show when=move || error.get()><p class="field-error" role="alert">{w().settings_page.language_save_error}</p></Show>
            </Fold>
        </li>
    }
}
