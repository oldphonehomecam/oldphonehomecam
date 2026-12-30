//! Post-send confirmation card for password reset and free account signup.

use crate::components::login::email_panel::EmailPanelKind;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// Shows where the email was sent, with a primary return path and a retry-email escape.
pub(crate) fn email_sent(
    kind: EmailPanelKind,
    email: &str,
    on_done: Option<Callback<()>>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let body = if kind == EmailPanelKind::Signup {
        fill(w().auth.signup_sent, &[("email", &email)])
    } else {
        fill(w().auth.reset_sent, &[("email", &email)])
    };
    let cta = if kind == EmailPanelKind::Signup {
        w().login.go_to_log_in
    } else {
        w().login.back_to_log_in
    };
    view! {
        <div class="auth-notice ok" id="recovery-sent" tabindex="-1" role="status">
            <p class="notice-title">
                <span class="ok-mark" aria-hidden="true">"✓ "</span>
                {w().login.check_your_email}
            </p>
            <p>{body}</p>
        </div>
        {match on_done {
            Some(done) => view! {
                <button type="button" class="auth-full" on:click=move |_| done.run(())>{cta}</button>
            }
            .into_any(),
            None => view! {
                <a class="button auth-full" href="/watch">{cta}</a>
            }
            .into_any(),
        }}
        <button type="button" class="quiet auth-retry" on:click=move |_| on_retry.run(())>
            {w().login.use_different_email}
        </button>
    }
}
