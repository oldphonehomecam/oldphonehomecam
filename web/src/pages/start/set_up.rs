//! The first time, in a browser on the home computer itself: the home's name and its owner password. The home
//! computer says when that's so (`/api/me`, `setup`).

use crate::components::icon;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// `home_id`: the home's id, for the owner's login this browser keeps.
#[component]
pub fn SetUp(home_id: String) -> impl IntoView {
    let n = NewHome::new(home_id);
    move || match n.done.get() {
        None => n.form().into_any(),
        Some(SetUpDone { address }) => n.ready(address).into_any(),
    }
}

/// The home is made; the address for the phones, if it has one.
#[derive(Clone)]
pub(crate) struct SetUpDone {
    pub(crate) address: Option<String>,
}

/// A new home as it is typed: its name, and its owner's password.
#[derive(Clone, Copy)]
pub(crate) struct NewHome {
    pub(crate) name: RwSignal<String>,
    pub(crate) password: RwSignal<String>,
    pub(crate) again: RwSignal<String>,
    pub(crate) shown: RwSignal<bool>,
    pub(crate) busy: RwSignal<bool>,
    /// the field that is wrong, and why
    pub(crate) error: RwSignal<Option<(&'static str, String)>>,
    /// once it is made
    pub(crate) done: RwSignal<Option<SetUpDone>>,
    pub(crate) home_id: StoredValue<String>,
}

impl NewHome {
    pub(crate) fn field(
        self,
        id: &'static str,
        label: &'static str,
        hint: &'static str,
        value: RwSignal<String>,
        complete: &'static str,
    ) -> impl IntoView {
        let Self { shown, error, .. } = self;
        let secret = complete == "new-password";
        view! {
            <div class="field">
                <label for=id>{label}</label>
                {(!hint.is_empty()).then(|| view! { <p class="hint" id=format!("{id}-hint")>{hint}</p> })}
                <input id=id type=move || if secret && !shown.get() { "password" } else { "text" } autocomplete=complete maxlength=if secret { "200" } else { "60" }
                    aria-describedby=format!("{id}-hint {id}-err") aria-invalid=move || error.with(|e| e.as_ref().is_some_and(|e| e.0 == id)).to_string()
                    prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) />
                <p class="field-error" id=format!("{id}-err") role="alert">{move || error.get().filter(|e| e.0 == id).map(|e| e.1)}</p>
            </div>
        }
    }

    pub(crate) fn form(self) -> impl IntoView {
        let Self {
            name,
            password,
            again,
            shown,
            busy,
            error,
            ..
        } = self;
        let submit = move |e: leptos::ev::SubmitEvent| {
            e.prevent_default();
            self.submit();
        };
        view! {
            <h1 id="page-title" tabindex="-1">{w().setup.set_up_your_home}</h1>
            <p class="lead">{w().setup.this_computer_keeps_your_cameras}</p>
            <form novalidate on:submit=submit>
                {self.field("home-name", w().setup.name_of_the_home, w().setup.the_family_sees_it, name, "off")}
                {self.field("home-pw", w().setup.owner_password, w().setup.at_least_10_characters_its, password, "new-password")}
                {self.field("home-pw2", w().setup.the_same_password_again, "", again, "new-password")}
                <label class="check"><input type="checkbox" prop:checked=move || shown.get() on:change=move |e| shown.set(event_target_checked(&e)) />{w().setup.show_passwords}</label>
                <p class="field-error" role="alert">{move || error.get().filter(|e| e.0 == "home-go").map(|e| e.1)}</p>
                <button type="submit" id="home-go" class="wide" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { w().setup.setting_up } else { w().setup.set_up }}</button>
            </form>
        }
    }

    /// Done: what to do next, and the `address` for the phones.
    pub(crate) fn ready(self, address: Option<String>) -> impl IntoView {
        view! {
            <h1 id="page-title" tabindex="-1">{fill(w().setup.ready, &[("name", &self.name.get_untracked().trim())])}</h1>
            <p class="lead">{w().setup.now_add_a_camera_an}</p>
            <ul class="jobs">
                <li><a class="job" rel="external" href="/watch"><span class="t">{w().shared.add_camera}</span><span class="l">{w().setup.the_next_page_says_how}</span>{icon::next()}</a></li>
            </ul>
            {address.map(|a| view! {
                <section class="apart">
                    <h2>{w().setup.watch_from_your_phone}</h2>
                    <p>{w().setup.on_the_same_wi_fi}</p>
                    <p class="home-address" translate="no">{a}</p>
                </section>
            })}
        }
    }
}
