//! Choosing a password after a temporary one, or a new one from the emailed link.

use crate::actions::login::new_password::PasswordChoice;
use crate::actions::login::replaced_password::NewPassword;
use crate::adapters::page::focus_soon;
use crate::components::login::expired_link::ExpiredLink;
use crate::locales::w;
use leptos::prelude::*;

/// "Choose your password" / "Choose a new password": the password twice, then Save. `page`: it is
/// the page's heading (h1), else a part of another page (h2). `on_log_in`: the new password is
/// saved but the account has a 6-digit code, so the person logs in with both (a reset link never
/// stands for the code); without it, `on_done`.
#[component]
pub(crate) fn ChoosePassword(
    kind: NewPassword,
    page: bool,
    on_done: Callback<()>,
    #[prop(optional)] on_log_in: Option<Callback<()>>,
) -> impl IntoView {
    let title = if matches!(kind, NewPassword::Reset(_)) {
        w().auth.choose_new_password
    } else {
        w().auth.choose_password
    };
    if page && let Some(d) = crate::adapters::page::window().document() {
        d.set_title(w().auth.title_choose_password);
    }
    let c = PasswordChoice::new(kind, on_done, on_log_in);
    let expired = c.expired;
    focus_soon(if expired.get_untracked() {
        "#pw-expired"
    } else {
        "#pw-choose"
    });
    view! {
        {if page {
            view! { <h1 id="page-title" tabindex="-1">{title}</h1> }.into_any()
        } else {
            view! { <h2 id="pw-title" tabindex="-1">{title}</h2> }.into_any()
        }}
        <Show when=move || expired.get() fallback=move || c.form()>
            <ExpiredLink />
        </Show>
    }
}

impl PasswordChoice {
    pub(crate) fn error(self, at: &'static str) -> impl IntoView {
        let bad = self.bad;
        view! { <p class="field-error" id=format!("{at}-err") role="alert">{move || bad.with(|b| b.as_ref().filter(|b| b.0 == at).map(|b| b.1.clone()))}</p> }
    }

    pub(crate) fn field(
        self,
        id: &'static str,
        label: &'static str,
        value: RwSignal<String>,
        described: &'static str,
    ) -> impl IntoView {
        let Self { shown, busy, bad, .. } = self;
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <input id=id type=move || if shown.get() { "text" } else { "password" } autocomplete="new-password" autocapitalize="none" spellcheck="false"
                    readonly=busy aria-describedby=described aria-invalid=move || bad.with(|b| b.as_ref().is_some_and(|b| b.0 == id)).to_string()
                    prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) />
                {self.error(id)}
            </div>
        }
    }

    pub(crate) fn form(self) -> impl IntoView {
        let Self {
            reset,
            next,
            again,
            shown,
            busy,
            ..
        } = self;
        let submit = move |e: leptos::ev::SubmitEvent| {
            e.prevent_default();
            self.submit();
        };
        view! {
            {(!reset).then(|| view! { <p class="lead" id="pw-line">{w().auth.temporary_once}</p> })}
            <form class="login-form" novalidate on:submit=submit>
                {self.field("pw-choose", w().account.new_password, next, "pw-line pw-hint pw-choose-err")}
                <p class="hint" id="pw-hint">{w().auth.password_hint}</p>
                {self.field("pw-again", w().setup.the_same_password_again, again, "pw-again-err")}
                <label class="check"><input type="checkbox" prop:checked=shown on:change=move |e| shown.set(event_target_checked(&e)) />{w().account.show_passwords}</label>
                {self.error("pw-save")}
                <div class="actions">
                    <button type="submit" id="pw-save" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { w().settings.saving } else { w().shared.save }}</button>
                </div>
            </form>
        }
    }
}
