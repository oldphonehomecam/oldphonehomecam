//! An emailed link that is no good any more: immediate 1-step recovery form.

use crate::components::login::email_panel::{EmailPanel, EmailPanelKind};
use crate::locales::w;
use leptos::prelude::*;

/// The emailed link is no good: explain why and show the email recovery form directly.
#[component]
pub(crate) fn ExpiredLink() -> impl IntoView {
    let email = RwSignal::new(String::new());
    view! {
        <div class="auth-notice danger" id="pw-expired-notice" role="alert">
            <p class="notice-title">{w().auth.reset_expired}</p>
            <p id="recovery-lead">{w().login.expired_lead}</p>
        </div>
        <EmailPanel kind=EmailPanelKind::Expired email=email page=true />
    }
}
