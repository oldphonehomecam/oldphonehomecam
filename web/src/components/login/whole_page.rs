//! The owner's log in: the page that stands in for `/watch` from outside when this browser has no login, and
//! the same on the camera page. It checks the password the same way as the home's panel and says the same
//! things when it doesn't work.

use crate::actions::frame::Frame;
use crate::actions::login::replaced_password::NewPassword;
use crate::actions::login::what_for::what_for;
use crate::adapters::page;
use crate::components::login::choose_password::ChoosePassword;
use crate::components::login::cloud_form::CloudForm;
use crate::locales::w;
use leptos::prelude::*;

/// The login page from outside: it stands in for whatever the address asked for. `why`: what
/// happened, when that brought the person here ("You logged out.", or the login ended).
#[component]
pub(crate) fn LoginPage(why: Signal<Option<&'static str>>, on_done: Callback<()>) -> impl IntoView {
    if let Some(d) = page::window().document() {
        d.set_title(w().page.title_login);
    }
    view! {
        <div class="login-page">
            <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
            <LoginForm on_done=on_done line=Signal::derive(move || why.get().map_or_else(what_for, String::from)) />
        </div>
    }
}

/// The account's login, from outside: the email, the password, the code where two-step login is
/// on, and passkeys; then, after a temporary password, the person's own. `line`: it is the page,
/// with its heading and this line under it (else a part of another page).
#[component]
pub(crate) fn LoginForm(on_done: Callback<()>, #[prop(optional, into)] line: Option<Signal<String>>) -> impl IntoView {
    // the temporary password just used, in memory only, while the new one is chosen (the form
    // stays until the page that asked for the login replaces it)
    let temporary = RwSignal::new(None::<String>);
    let page = line.is_some();
    let frame = expect_context::<Frame>();
    let got_temporary = Callback::new(move |password: String| {
        temporary.set(Some(password));
        frame.say(w().auth.choose_password, false);
    });
    move || {
        match temporary.get() {
        Some(current) => view! { <ChoosePassword kind=NewPassword::Temporary(current) page=page on_done=on_done /> }.into_any(),
        None => view! {
            {line.map(|l| view! { <h1 id="page-title" tabindex="-1">{w().shared.log_in}</h1><p id="login-line">{l}</p> })}
            <CloudForm on_done=on_done temporary=got_temporary page=page />
        }
        .into_any(),
    }
    }
}
