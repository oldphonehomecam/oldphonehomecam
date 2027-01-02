//! The cloud login gate: exclusive in-place modes for Login (A1), Forgot (A2), Free signup (A3),
//! and Temporary password replacement (A5).

use crate::actions::frame::Frame;
use crate::actions::login::replaced_password::NewPassword;
use crate::adapters::{address, android::tell_app_first, page};
use crate::components::login::auth_alts::google_enabled;
use crate::components::login::choose_password::ChoosePassword;
use crate::components::login::cloud_form::CloudForm;
use crate::components::login::email_panel::{EmailPanel, EmailPanelKind};
use crate::locales::w;
use leptos::prelude::*;

#[derive(Clone, PartialEq, Eq)]
enum AuthMode {
    Login(&'static str),
    Forgot,
    Signup,
    Temporary { email: String, current: String },
}

fn set_title(page: bool, title: &str) {
    if page && let Some(d) = page::window().document() {
        d.set_title(title);
    }
}

/// The login page from outside: stands in for whatever the address asked for.
#[component]
pub(crate) fn LoginPage(why: Signal<Option<&'static str>>, on_done: Callback<()>) -> impl IntoView {
    set_title(true, w().page.title_login);
    view! {
        <div class="login-page">
            <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
            <div class="login-box"><LoginForm on_done=on_done why=why /></div>
        </div>
    }
}

/// The account's login, from outside: switches cleanly between A1, A2, A3, and A5 inside one box.
#[component]
pub(crate) fn LoginForm(
    on_done: Callback<()>,
    #[prop(optional)] why: Option<Signal<Option<&'static str>>>,
) -> impl IntoView {
    let on_done = tell_app_first(on_done);
    let page = why.is_some();
    let frame = expect_context::<Frame>();
    let email = RwSignal::new(String::new());
    let google = google_enabled();
    let local_why = RwSignal::new(None::<&'static str>);
    let mode = RwSignal::new(if page && address::hash() == "#forgot" {
        set_title(true, w().login.title_reset_request);
        AuthMode::Forgot
    } else {
        AuthMode::Login("#owner-email")
    });
    let notice = Signal::derive(move || local_why.get().or_else(|| why.and_then(|s| s.get())));
    let to_login = move |target: &'static str| {
        set_title(page, w().page.title_login);
        mode.set(AuthMode::Login(target));
    };
    let open = move |next: AuthMode, title: &'static str, announce: &'static str| {
        Callback::new(move |()| {
            set_title(page, title);
            frame.say(announce, false);
            mode.set(next.clone());
        })
    };
    let got_temp = Callback::new(move |(who, current): (String, String)| {
        frame.say(w().auth.choose_password, false);
        mode.set(AuthMode::Temporary { email: who, current });
    });
    let logged_out = Callback::new(move |()| {
        local_why.set(Some(w().watch.you_logged_out));
        to_login("#owner-email");
    });
    let return_to = move |filled: &'static str| {
        Callback::new(move |()| {
            to_login(if email.with_untracked(|e| e.trim().is_empty()) {
                "#owner-email"
            } else {
                filled
            });
        })
    };
    move || {
        match mode.get() {
        AuthMode::Login(focus_target) => view! {
            <CloudForm email=email focus_target=focus_target page=page notice=notice google=google on_done=on_done temporary=got_temp
                on_forgot=open(AuthMode::Forgot, w().login.title_reset_request, w().login.reset_heading)
                on_signup=open(AuthMode::Signup, w().login.title_signup, w().login.signup_heading) />
        }
        .into_any(),
        AuthMode::Forgot => view! {
            <EmailPanel kind=EmailPanelKind::Forgot email=email page=page on_back=return_to("#forgot-open") on_done=return_to("#owner-pw") />
        }
        .into_any(),
        AuthMode::Signup => view! {
            <EmailPanel kind=EmailPanelKind::Signup email=email page=page google=google.into() on_back=return_to("#signup-open") on_done=return_to("#owner-pw") />
        }
        .into_any(),
        AuthMode::Temporary { email: who, current } => view! {
            <ChoosePassword kind=NewPassword::Temporary { email: who, current } page=page on_done=on_done on_logged_out=logged_out />
        }
        .into_any(),
    }
    }
}
