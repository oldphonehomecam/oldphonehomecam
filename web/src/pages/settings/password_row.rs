//! The account's password.

use crate::actions::homes::ctx::Ctx;
use crate::actions::login::password_change::PasswordChange;
use crate::components::fold::Fold;
use crate::locales::w;
use leptos::prelude::*;

#[component]
pub(crate) fn PasswordRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let c = PasswordChange::new(ctx);
    let PasswordChange {
        now,
        new,
        shown,
        open,
        done,
        busy,
        ..
    } = c;
    let adding = move || !ctx.account.with(|a| a.has_password);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        c.submit();
    };
    let line = Signal::derive(move || {
        if done.with(String::is_empty) {
            if adding() {
                String::new()
            } else {
                w().account.for_this_account_and_for.to_string()
            }
        } else {
            done.get()
        }
    });
    let title = Signal::derive(move || {
        if adding() {
            w().auth.add_password
        } else {
            w().shared.password
        }
        .to_string()
    });
    view! {
        <li><Fold id="account-password" title=title line=line open=open>
            <form novalidate on:submit=submit>
                <input class="sr" type="text" name="username" autocomplete="username" value=move || ctx.account.with(|a| a.email.clone()) readonly tabindex="-1" aria-hidden="true" />
                {move || (!adding()).then(|| c.input("pw-now", w().account.password_now, "current-password", now))}
                {c.input("pw-new", w().account.new_password, "new-password", new)}
                <label class="check"><input type="checkbox" prop:checked=shown on:change=move |e| shown.set(event_target_checked(&e)) />{w().account.show_passwords}</label>
                <p class="hint">{w().account.every_other_device_is_logged_2}</p>
                {c.error("pw-submit")}
                <div class="actions">
                    <button type="submit" id="pw-submit" disabled=busy aria-busy=move || busy.get().to_string()>
                        {move || match (busy.get(), adding()) { (true, true) => w().auth.adding, (true, false) => w().account.changing, (false, true) => w().auth.add_password, (false, false) => w().account.change_password }}
                    </button>
                </div>
            </form>
        </Fold></li>
    }
}

impl PasswordChange {
    pub(crate) fn error(self, field: &'static str) -> Option<impl IntoView + use<>> {
        self.bad
            .get()
            .filter(|b| b.0 == field)
            .map(|b| view! { <p class="field-error" role="alert" id=format!("{field}-err")>{b.1}</p> })
    }

    pub(crate) fn input(
        self,
        id: &'static str,
        label: &'static str,
        complete: &'static str,
        v: RwSignal<String>,
    ) -> impl IntoView {
        let Self { shown, bad, busy, .. } = self;
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <input id=id type=move || if shown.get() { "text" } else { "password" } autocomplete=complete autocapitalize="none" spellcheck="false"
                    readonly=busy aria-describedby=format!("{id}-err") aria-invalid=move || bad.with(|b| b.as_ref().is_some_and(|b| b.0 == id)).to_string()
                    prop:value=move || v.get() on:input=move |e| v.set(event_target_value(&e)) />
                {move || self.error(id)}
            </div>
        }
    }
}
