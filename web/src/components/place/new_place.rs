//! The name of a new place, typed.

use crate::actions::settings::op::Op;
use crate::adapters::page::focus_soon;
use crate::locales::w;
use leptos::prelude::*;

/// The name of a new place, typed.
#[component]
pub(crate) fn NewPlace(id: String, op: Op, on_name: Callback<String>, on_cancel: Callback<()>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let field = StoredValue::new(id);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            op.err.set(w().place.type_a_name_for_the.into());
            return focus_soon(format!("#{}", field.get_value()));
        }
        on_name.run(n);
    };
    focus_soon(format!("#{}", field.get_value()));
    view! {
        <form class="new-place" novalidate on:submit=submit>
            <div class="field">
                <label for=field.get_value()>{w().place.what_do_you_call_that}</label>
                <input id=field.get_value() type="text" maxlength="64" placeholder=w().place.beach_house prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) />
            </div>
            <div class="actions">
                <button type="submit" disabled=op.busy aria-busy=move || op.busy.get().to_string()>{move || if op.busy.get() { w().place.saving } else { w().shared.save }}</button>
                <button type="button" class="quiet" disabled=op.busy on:click=move |_| on_cancel.run(())>{w().shared.cancel}</button>
            </div>
        </form>
    }
}
