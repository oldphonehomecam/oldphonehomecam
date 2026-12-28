//! An emailed link that is no good any more.

use crate::adapters::page::focus_soon;
use crate::components::login::email_panel::{EmailPanel, EmailPanelKind};
use crate::locales::w;
use leptos::prelude::*;

/// The emailed link is no good: say so, and offer to send a new one, right here.
#[component]
pub(crate) fn ExpiredLink() -> impl IntoView {
    let asking = RwSignal::new(false);
    let ask = move |_| {
        asking.update(|a| *a = !*a);
        if asking.get_untracked() {
            focus_soon("#recovery-email");
        }
    };
    view! {
        <p class="field-error" role="alert">{w().auth.reset_expired}</p>
        <div class="login-foot">
            <button type="button" class="quiet" id="pw-expired" aria-expanded=move || asking.get().to_string() on:click=ask>{w().auth.send_new_link}</button>
            <Show when=move || asking.get()>
                <EmailPanel kind=EmailPanelKind::Forgot email=String::new() />
            </Show>
        </div>
    }
}
