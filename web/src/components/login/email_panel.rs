//! Exclusive mode for requesting a password-reset link or a free account's temporary password.

use crate::actions::frame::Frame;
use crate::actions::login::recovery::send_recovery;
use crate::adapters::page::focus_soon;
use crate::components::login::auth_alts::GoogleAlt;
use crate::components::login::email_sent::email_sent;
use crate::locales::w;
use leptos::prelude::*;

/// What the email request asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EmailPanelKind {
    /// A2: a link to choose a new password (exclusive mode inside `LoginForm`)
    Forgot,
    /// A3: a free account with a 7-day temporary password (exclusive mode inside `LoginForm`)
    Signup,
    /// A4 expired link: direct 1-step recovery form on /reset
    Expired,
}

#[component]
pub(crate) fn EmailPanel(
    kind: EmailPanelKind,
    email: RwSignal<String>,
    page: bool,
    #[prop(optional)] google: Option<Signal<bool>>,
    #[prop(optional)] hide_heading: bool,
    #[prop(optional)] email_hint: Option<&'static str>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    #[prop(optional)] on_done: Option<Callback<()>>,
) -> impl IntoView {
    let signup = kind == EmailPanelKind::Signup;
    let expired = kind == EmailPanelKind::Expired;
    let (busy, sent) = (RwSignal::new(false), RwSignal::new(None::<String>));
    let err = RwSignal::new(None::<(&'static str, bool)>);
    let frame = expect_context::<Frame>();
    focus_soon("#recovery-email");
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        send_recovery(signup, email, busy, sent, err, frame);
    };
    let retry = Callback::new(move |()| {
        sent.set(None);
        err.set(None);
        focus_soon("#recovery-email");
    });
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape"
            && let Some(back) = on_back
        {
            e.prevent_default();
            back.run(());
        }
    };
    let heading = if signup {
        w().login.signup_heading
    } else {
        w().login.reset_heading
    };
    let cta = match kind {
        EmailPanelKind::Signup => w().auth.send_temporary,
        EmailPanelKind::Expired => w().auth.send_new_link,
        EmailPanelKind::Forgot => w().auth.send_link,
    };
    let show_head = !expired && !hide_heading;
    view! {
        <div on:keydown=keys>
            {move || sent.with(Option::is_none).then(|| on_back.map(|back| view! {
                <button type="button" class="auth-back" on:click=move |_| back.run(())>"‹ "{w().login.back_to_log_in}</button>
            }))}
            {show_head.then(|| if page { view! { <h1 id="page-title" tabindex="-1">{heading}</h1> }.into_any() }
                else { view! { <h2 id="page-title" tabindex="-1">{heading}</h2> }.into_any() })}
            {move || match sent.get() {
                Some(addr) => email_sent(kind, &addr, on_done, retry).into_any(),
                None => view! {
                    {show_head.then(|| view! { <p class="lead" id="recovery-lead">{if signup { w().login.signup_lead } else { w().login.reset_lead }}</p> })}
                    <form class="login-form" novalidate on:submit=submit>
                        <div class="field">
                            <label for="recovery-email">{w().auth.email}</label>
                            <input id="recovery-email" type="email" name="email" autocomplete="email" autocapitalize="none" spellcheck="false"
                                readonly=busy aria-describedby="recovery-lead recovery-err"
                                aria-invalid=move || err.with(|e| e.is_some_and(|e| e.1)).to_string()
                                prop:value=move || email.get() on:input=move |e| email.set(event_target_value(&e)) />
                            {email_hint.map(|h| view! { <p class="hint" id="recovery-lead">{h}</p> })}
                        </div>
                        <p class="field-error" id="recovery-err" role="alert">{move || err.get().map(|e| e.0)}</p>
                        <button type="submit" id="recovery-go" disabled=busy aria-busy=move || busy.get().to_string()>
                            {move || if busy.get() { w().auth.sending } else { cta }}
                        </button>
                    </form>
                    <Show when=move || signup && google.is_some_and(|g| g.get())>
                        <GoogleAlt busy=busy />
                    </Show>
                }
                .into_any(),
            }}
        </div>
    }
}
