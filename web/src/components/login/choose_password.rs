//! Choosing a password after a temporary one (A5), or a new one from the emailed link (A4).

use crate::actions::login::new_password::PasswordChoice;
use crate::actions::login::replaced_password::NewPassword;
use crate::adapters::page::focus_soon;
use crate::components::login::expired_link::ExpiredLink;
use crate::components::login::pw_box::new_pw_field;
use crate::components::login::pw_logout::TempLogout;
use crate::locales::{rich, w};
use leptos::prelude::*;

/// Unified A4 / A5 password setup form: two inline-reveal `.pw-box` fields, positive-only live cues,
/// and full-width "Save password".
#[component]
pub(crate) fn ChoosePassword(
    kind: NewPassword,
    page: bool,
    on_done: Callback<()>,
    #[prop(optional)] on_log_in: Option<Callback<()>>,
    #[prop(optional)] on_logged_out: Option<Callback<()>>,
) -> impl IntoView {
    let reset = matches!(kind, NewPassword::Reset(_));
    let who = kind.email().map(String::from);
    let (title, doc_title) = if reset {
        (w().auth.choose_new_password, w().login.title_choose_new_password)
    } else {
        (w().auth.choose_password, w().auth.title_choose_password)
    };
    if page && let Some(d) = crate::adapters::page::window().document() {
        d.set_title(doc_title);
    }
    let c = PasswordChoice::new(kind, on_done, on_log_in);
    let expired = c.expired;
    focus_soon(if expired.get_untracked() {
        "#recovery-email"
    } else {
        "#pw-choose"
    });
    view! {
        {reset.then(|| view! { <a class="auth-back" href="/watch">"‹ "{w().login.back_to_log_in}</a> })}
        {if page { view! { <h1 id="page-title" tabindex="-1">{title}</h1> }.into_any() }
            else { view! { <h2 id="pw-title" tabindex="-1">{title}</h2> }.into_any() }}
        <Show when=move || expired.get() fallback=move || c.form(who.clone(), on_logged_out)>
            <ExpiredLink />
        </Show>
    }
}

impl PasswordChoice {
    fn error(self, at: &'static str) -> impl IntoView {
        let bad = self.bad;
        view! {
            <p class="field-error" id=format!("{at}-err") role="alert">
                {move || bad.with(|b| b.as_ref().filter(|b| b.0 == at).map(|b| b.1.clone()))}
            </p>
        }
    }

    fn form(self, who: Option<String>, on_logged_out: Option<Callback<()>>) -> impl IntoView {
        let logging_out = RwSignal::new(false);
        let submit = move |e: leptos::ev::SubmitEvent| {
            e.prevent_default();
            if !logging_out.get_untracked() {
                self.submit();
            }
        };
        let lead = if self.reset {
            w().login.reset_password_lead
        } else {
            w().auth.temporary_once
        };
        let bad_choose = Signal::derive(move || self.has_error("pw-choose"));
        let bad_again = Signal::derive(move || self.has_error("pw-again"));
        view! {
            <p class="lead" id="pw-line">{lead}</p>
            {who.map(|e| {
                view! { <p class="auth-who">{rich(w().login.signed_in_as, |k| (k == "email").then(|| view! { <strong>{e.clone()}</strong> }.into_any()))}</p> }
            })}
            <form class="login-form" novalidate on:submit=submit>
                <div class="field">
                    {new_pw_field("pw-choose", w().account.new_password, self.next, self.shown[0], self.busy, bad_choose, "pw-hint pw-choose-err")}
                    {self.error("pw-choose")}
                    <p class="hint pw-cue" class:ok=move || self.len_ok() id="pw-hint" hidden=bad_choose>
                        {move || if self.len_ok() { format!("✓ {}", w().auth.password_hint) } else { w().auth.password_hint.into() }}
                    </p>
                </div>
                <div class="field">
                    {new_pw_field("pw-again", w().setup.the_same_password_again, self.again, self.shown[1], self.busy, bad_again, "pw-match-hint pw-again-err")}
                    {self.error("pw-again")}
                    <p class="hint pw-cue ok" id="pw-match-hint">
                        {move || if self.match_ok() && !bad_again.get() { format!("✓ {}", w().login.passwords_match) } else { String::new() }}
                    </p>
                </div>
                {self.error("pw-save")}
                <button type="submit" id="pw-save" disabled=move || self.busy.get() || logging_out.get()
                    aria-busy=move || self.busy.get().to_string()>
                    {move || if self.busy.get() { w().settings.saving } else { w().login.save_password }}
                </button>
            </form>
            {(!self.reset).then(|| on_logged_out.map(|cb| view! { <TempLogout logging_out=logging_out on_logged_out=cb /> }))}
        }
    }
}
