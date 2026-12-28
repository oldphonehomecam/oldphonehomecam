//! The owner's log in: the page that stands in for `/watch` from outside when this browser has no
//! login, the same on the camera page, and the panel "Owner log in" opens on the home Wi-Fi.
//! All check the password the same way and say the same things when it doesn't work.

use crate::locales::{fill, rich, w};

use super::auth::{self, ChoosePassword, NewPassword};
use super::passkeys;
use super::{Ctx, address, day, focus, focus_soon, hash, lan_login_key};
use crate::{Frame, net, util};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Action;

/// Why a try didn't get in, read from the server's or the home computer's answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Refusal {
    /// nothing typed (caught here, nothing sent)
    Empty,
    /// not a 6-digit code (caught here)
    BadCode,
    /// the server has several accounts and no email was given
    EmailNeeded,
    /// the account may not log in
    Suspended,
    /// a passkey the server doesn't know
    PasskeyUnknown,
    /// a passkey that couldn't be used or checked
    PasskeyFailed,
    /// the password or (`code`) the code; `left`: wrong tries before waits start, when known
    Wrong { code: bool, left: Option<u32> },
    /// the password is right and two-step login is on
    CodeNeeded,
    /// wait this many seconds
    Wait(u64),
    /// no answer
    Unreachable,
    /// an answer that isn't one of the above
    Failed,
}

impl Refusal {
    /// From the words of a refusal ("wrong password: 3 tries left", "code needed", "wrong code: 2
    /// tries left", "too many wrong tries: wait 8 s"; older servers say "wrong password or code").
    fn of(e: &str) -> Self {
        let e = e.trim();
        if e == "code needed" {
            Self::CodeNeeded
        } else if let Some(w) = e.strip_prefix("too many wrong tries: wait ") {
            Self::Wait(first_num(w).unwrap_or(60))
        } else if let Some(r) = e.strip_prefix("wrong code") {
            Self::Wrong { code: true, left: first_num(r) }
        } else if let Some(r) = e.strip_prefix("wrong password") {
            // an older server's "wrong password or code" has no number: tries left unknown
            Self::Wrong { code: false, left: first_num(r) }
        } else if e == "disconnected" {
            Self::Unreachable
        } else {
            Self::Failed
        }
    }

    /// The line under the form (`lan`: the home computer answered, not the server). A wait has
    /// its own counting line.
    fn line(self, lan: bool) -> String {
        let after = |left: Option<u32>| match left {
            Some(2) => w().login.login_2_more_wrong_tries_and,
            Some(1) => w().login.login_1_more_wrong_try_and,
            Some(0) => w().login.from_now_on_each_wrong,
            _ => w().login.check_it_and_try_again,
        };
        match self {
            Self::Empty => w().login.type_the_password.into(),
            Self::BadCode => w().login.type_the_6_digit_code.into(),
            Self::EmailNeeded => w().auth.email_needed.into(),
            Self::Suspended => w().auth.suspended.into(),
            Self::PasskeyUnknown => w().auth.passkey_unknown.into(),
            Self::PasskeyFailed => w().auth.passkey_login_failed.into(),
            Self::Wrong { code: false, left } => fill(w().login.that_password_didnt_work, &[("value", &after(left))]),
            Self::Wrong { code: true, left } => {
                let more = if left.is_some_and(|l| l <= 2) { format!(" {}", after(left)) } else { String::new() };
                fill(w().login.that_code_didnt_work_codes, &[("more", &more)])
            }
            Self::Unreachable if lan => w().login.couldnt_reach_the_home_computer.into(),
            Self::Unreachable => w().login.cant_connect_right_now_check.into(),
            Self::Failed if lan => w().login.something_went_wrong_on_the.into(),
            Self::Failed => w().login.something_went_wrong_try_again.into(),
            Self::CodeNeeded | Self::Wait(_) => String::new(),
        }
    }
}

/// The first number in `s`.
fn first_num<T: std::str::FromStr>(s: &str) -> Option<T> {
    s.split(|c: char| !c.is_ascii_digit()).find(|x| !x.is_empty())?.parse().ok()
}

/// "You can try again in 8 s." (minutes, rounded up, from a minute).
fn wait_line(s: u64) -> String {
    let when = if s < 60 { fill(w().login.wait_seconds, &[("s", &s)]) } else { fill(w().login.wait_minutes, &[("minutes", &s.div_ceil(60))]) };
    fill(w().login.too_many_wrong_tries_you, &[("when", &when)])
}

/// One try: the server's `/api/login` from outside, or the home computer's login on its own page.
/// Ok: in; true when the temporary password was used and the person must choose their own.
async fn try_login(at_home: Option<Ctx>, email: &str, password: &str, code: String) -> Result<bool, Refusal> {
    if let Some(ctx) = at_home {
        let c = ctx.client.get_untracked().ok_or(Refusal::Unreachable)?;
        let token = c.act_for(Action::Login { password: password.into() }).await.map_err(|e| {
            leptos::logging::log!("owner login: {e}");
            Refusal::of(&e)
        })?;
        if let Some(t) = token.as_str() {
            util::local_set(&lan_login_key(&c), t);
        }
        return Ok(false);
    }
    let body = serde_json::json!({ "email": email_of(email), "password": password, "code": code });
    let me = auth::request("POST", "/api/login", Some(body)).await.map_err(|e| cloud_refusal(&e, false))?;
    Ok(serde_json::from_str(&me).is_ok_and(|me| auth::must_change(&me)))
}

/// An email address as the server keeps it.
fn email_of(typed: &str) -> String {
    typed.trim().to_lowercase()
}

/// A cloud login's refusal (`passkey`: a passkey's).
fn cloud_refusal(e: &auth::Refusal, passkey: bool) -> Refusal {
    let why = e.body.trim();
    match e.status {
        0 => Refusal::Unreachable,
        401 if why == "email needed" => Refusal::EmailNeeded,
        401 if passkey && why == "that passkey isn't known here" => Refusal::PasskeyUnknown,
        401 if passkey => Refusal::PasskeyFailed,
        401 | 429 => Refusal::of(why),
        403 if why == "account suspended" => Refusal::Suspended,
        _ => Refusal::Failed,
    }
}

/// The form's state, shared by the page and the panel.
#[derive(Clone, Copy)]
struct Form {
    frame: Frame,
    /// the home computer's own page: it is asked, on the page's connection
    at_home: Option<Ctx>,
    email: RwSignal<String>,
    pw: RwSignal<String>,
    code: RwSignal<String>,
    /// asking for the code (two-step login)
    code_step: RwSignal<bool>,
    err: RwSignal<Option<Refusal>>,
    /// seconds still to wait (0: none)
    wait: RwSignal<u64>,
    /// a wait just ended
    waited: RwSignal<bool>,
    busy: RwSignal<bool>,
    shown: RwSignal<bool>,
    caps: RwSignal<bool>,
    /// a newer wait ends the count of an older one
    wait_gen: StoredValue<u32>,
}

impl Form {
    fn new(at_home: Option<Ctx>) -> Self {
        Self {
            frame: expect_context::<Frame>(),
            at_home,
            email: RwSignal::new(String::new()),
            pw: RwSignal::new(String::new()),
            code: RwSignal::new(String::new()),
            code_step: RwSignal::new(false),
            err: RwSignal::new(None),
            wait: RwSignal::new(0),
            waited: RwSignal::new(false),
            busy: RwSignal::new(false),
            shown: RwSignal::new(false),
            caps: RwSignal::new(false),
            wait_gen: StoredValue::new(0),
        }
    }

    /// `temporary`: where the password goes when it was a temporary one (the cloud's login page).
    fn submit(self, done: Callback<()>, temporary: Option<Callback<String>>) {
        if self.busy.get_untracked() || self.wait.get_untracked() > 0 {
            return;
        }
        let password = self.pw.get_untracked();
        let step2 = self.code_step.get_untracked();
        let code: String = self.code.get_untracked().chars().filter(char::is_ascii_digit).collect();
        if password.is_empty() {
            return self.fail(Refusal::Empty);
        }
        if step2 && code.len() != 6 {
            return self.fail(Refusal::BadCode);
        }
        self.err.set(None);
        self.waited.set(false);
        self.shown.set(false);
        self.busy.set(true);
        spawn_local(async move {
            let r = try_login(self.at_home, &self.email.get_untracked(), &password, if step2 { code } else { String::new() }).await;
            // the form may have gone meanwhile (the page left)
            if self.busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(must_change) => {
                    self.pw.set(String::new());
                    self.code.set(String::new());
                    if let Some(temporary) = temporary.filter(|_| must_change) {
                        temporary.run(password);
                    } else {
                        done.run(());
                    }
                }
                Err(Refusal::CodeNeeded) => {
                    self.code_step.set(true);
                    self.frame.say(w().login.code_prompt, false);
                    focus_soon("#owner-code");
                }
                Err(Refusal::Wait(s)) => self.start_wait(s),
                Err(e) => self.fail(e),
            }
        });
    }

    /// Say why, and put focus where the fix is.
    fn fail(self, e: Refusal) {
        self.err.set(Some(e));
        match e {
            Refusal::Wrong { code: true, .. } => {
                self.code.set(String::new());
                focus_soon("#owner-code");
            }
            Refusal::BadCode => focus_soon("#owner-code"),
            Refusal::Wrong { .. } => {
                self.pw.set(String::new());
                focus_soon("#owner-pw");
            }
            Refusal::Empty => focus_soon("#owner-pw"),
            Refusal::EmailNeeded => {
                self.code_step.set(false);
                self.code.set(String::new());
                focus_soon("#owner-email");
            }
            Refusal::PasskeyUnknown | Refusal::PasskeyFailed => focus_soon("#passkey-go"),
            _ => focus_soon("#owner-go"),
        }
    }

    /// Log in with a passkey the browser offers. Closing the browser's prompt says nothing.
    fn passkey(self, done: Callback<()>) {
        if self.busy.get_untracked() || self.wait.get_untracked() > 0 {
            return;
        }
        self.err.set(None);
        self.waited.set(false);
        self.busy.set(true);
        spawn_local(async move {
            let r = passkeys::login().await;
            if self.busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(_) => {
                    self.pw.set(String::new());
                    self.code.set(String::new());
                    done.run(());
                }
                Err(passkeys::Error::Cancelled) => focus_soon("#passkey-go"),
                Err(passkeys::Error::Exists | passkeys::Error::Browser) => self.fail(Refusal::PasskeyFailed),
                Err(passkeys::Error::Server(e)) => match cloud_refusal(&e, true) {
                    Refusal::Wait(s) => self.start_wait(s),
                    other => self.fail(other),
                },
            }
        });
    }

    /// Count a wait down, then say it's over.
    fn start_wait(self, s: u64) {
        self.err.set(Some(Refusal::Wait(s)));
        self.wait.set(s);
        self.frame.say(wait_line(s), true);
        self.wait_gen.update_value(|g| *g += 1);
        let mine = self.wait_gen.get_value();
        spawn_local(async move {
            loop {
                util::sleep(1000).await;
                if self.wait_gen.try_get_value() != Some(mine) {
                    return;
                }
                let left = self.wait.get_untracked().saturating_sub(1);
                self.wait.set(left);
                if left == 0 {
                    break;
                }
            }
            self.err.set(None);
            self.waited.set(true);
            self.frame.say(w().login.you_can_try_again_now, false);
            // the disabled button let go of the focus: back to the field
            let lost = util::window().document().and_then(|d| d.active_element()).is_none_or(|a| a.tag_name() == "BODY" || a.id() == "owner-go");
            if lost {
                focus(if self.code_step.get_untracked() { "#owner-code" } else { "#owner-pw" });
            }
        });
    }

    /// The error about the field (read out at once), if any.
    fn error(self) -> String {
        self.err.with(|e| e.filter(|e| !matches!(e, Refusal::Wait(_))).map_or_default(|e| e.line(self.at_home.is_some())))
    }

    /// The wait's counting line, or "You can try again now." once it's over.
    fn wait_text(self) -> String {
        match self.wait.get() {
            0 if self.waited.get() => w().login.you_can_try_again_now.into(),
            0 => String::new(),
            s => wait_line(s),
        }
    }

    /// The email field is what's wrong.
    fn email_invalid(self) -> &'static str {
        if self.err.with(|e| *e == Some(Refusal::EmailNeeded)) { "true" } else { "false" }
    }

    fn invalid(self, code: bool) -> &'static str {
        let bad = self.err.with(|e| match e {
            Some(Refusal::Empty) => !code,
            Some(Refusal::BadCode) => code,
            Some(Refusal::Wrong { code: c, .. }) => *c == code,
            _ => false,
        });
        if bad { "true" } else { "false" }
    }

    /// Busy, or waiting out the limit.
    fn held(self) -> bool {
        self.busy.get() || self.wait.get() != 0
    }

    fn button(self) -> impl IntoView {
        view! {
            <button type="submit" id="owner-go" disabled=move || self.held()
                aria-busy=move || if self.busy.get() { "true" } else { "false" } aria-describedby="owner-wait">
                {move || if self.busy.get() { w().login.logging_in } else { w().shared.log_in }}
            </button>
        }
    }

    /// The two message lines: the error (an alert) and the wait (counted quietly; said by
    /// [`Self::start_wait`]).
    fn messages(self) -> impl IntoView {
        view! {
            <p class="field-error" id="owner-err" role="alert">{move || self.error()}</p>
            <p class="field-error" id="owner-wait" class:over=move || self.wait.get() == 0 >{move || self.wait_text()}</p>
        }
    }
}

/// The password, with Show / Hide, the Caps Lock hint, and the name password managers keep it under.
fn password_field(f: Form) -> impl IntoView {
    let at_home = f.at_home.is_some();
    let caps = move |e: leptos::ev::KeyboardEvent| f.caps.set(e.get_modifier_state("CapsLock"));
    view! {
        {at_home.then(|| view! { <input class="sr" type="text" name="username" autocomplete="username" value="owner" readonly tabindex="-1" aria-hidden="true" /> })}
        <div class="field">
            <label for="owner-pw">{if at_home { w().login.owner_password } else { w().shared.password }}</label>
            <div class="pwrow">
                <input id="owner-pw" type=move || if f.shown.get() { "text" } else { "password" } name="password" autocomplete="current-password"
                    autocapitalize="none" spellcheck="false" readonly=move || f.busy.get() aria-invalid=move || f.invalid(false)
                    aria-describedby="owner-pw-hint owner-caps owner-err owner-wait"
                    prop:value=move || f.pw.get() on:input=move |e| f.pw.set(event_target_value(&e))
                    on:keydown=caps on:keyup=caps on:blur=move |_| f.caps.set(false) />
                <button type="button" class="quiet show" aria-pressed=move || if f.shown.get() { "true" } else { "false" } aria-controls="owner-pw"
                    on:click=move |_| f.shown.update(|s| *s = !*s)>{move || if f.shown.get() { w().login.hide } else { w().login.show }}</button>
            </div>
            <p class="hint" id="owner-caps">{move || if f.caps.get() { w().login.caps_lock_is_on } else { "" }}</p>
        </div>
    }
}

/// The panel "Owner log in" opens on the home Wi-Fi.
#[component]
pub(super) fn OwnerPanel(on_done: Callback<()>, on_cancel: Callback<()>) -> impl IntoView {
    // a home without an owner password yet: no form, how to set one (asked once, on open)
    let no_owner = RwSignal::new(None::<bool>);
    // on the home computer itself, it's set right here
    let here = StoredValue::new(false);
    spawn_local(async move {
        let me = net::me().await;
        here.try_set_value(me.as_ref().is_ok_and(|m| m["setup"].as_bool() == Some(true)));
        let none = me.is_ok_and(|m| m["no_owner"].as_bool() == Some(true));
        no_owner.try_set(Some(none));
        request_animation_frame(move || {
            focus(if none { ".panel.login button" } else { "#owner-pw" });
        });
    });
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            on_cancel.run(());
        }
    };
    move || {
        no_owner.get().map(|none| {
            if none {
                view! { <NoOwner here=here.get_value() keys=Callback::new(keys) on_cancel=on_cancel /> }.into_any()
            } else {
                view! { <OwnerForm keys=Callback::new(keys) on_done=on_done on_cancel=on_cancel /> }.into_any()
            }
        })
    }
}

/// No owner password yet: what that means, and where it's set.
#[component]
fn NoOwner(here: bool, keys: Callback<leptos::ev::KeyboardEvent>, on_cancel: Callback<()>) -> impl IntoView {
    let port = util::window().location().port().unwrap_or_default();
    view! {
        <div class="panel login" on:keydown=move |e| keys.run(e)>
            <h2>{w().login.no_owner_password_yet}</h2>
            <p>{w().login.until_its_set_anyone_on}</p>
            {(!here).then(|| view! { <p>{rich(w().login.set_owner_here, |key| (key == "address").then(|| view! { <code>{format!("http://localhost:{port}")}</code> }.into_any()))}</p> })}
            <div class="actions">
                {here.then(|| view! { <a class="button" href="/">{w().login.set_it_now}</a> })}
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>{w().shared.close}</button>
            </div>
        </div>
    }
}

#[component]
fn OwnerForm(keys: Callback<leptos::ev::KeyboardEvent>, on_done: Callback<()>, on_cancel: Callback<()>) -> impl IntoView {
    let f = Form::new(Some(expect_context::<Ctx>()));
    view! {
        <form class="panel login" on:submit=move |e| { e.prevent_default(); f.submit(on_done, None); } on:keydown=move |e| keys.run(e) novalidate>
            <h2>{w().page.owner_log_in}</h2>
            <p>{w().login.the_owner_adds_cameras_and}</p>
            {password_field(f)}
            {f.messages()}
            <div class="actions">
                {f.button()}
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>{w().shared.cancel}</button>
            </div>
        </form>
    }
}

/// What the login leads to, read from the address: it opens there afterwards.
fn what_for() -> String {
    let path = util::window().location().pathname().unwrap_or_default();
    if matches!(path.trim_end_matches('/'), "/settings" | "/account") {
        return w().login.to_open_your_settings.into();
    }
    let hash = hash();
    let part = |name: &str| hash.trim_start_matches('#').split('&').find_map(|p| p.strip_prefix(name).and_then(|p| p.strip_prefix('=')).map(String::from));
    let to_day = part("recap").or_else(|| part("day")).and_then(|d| {
        let tz = util::browser_tz();
        day::day_ms(&d, &tz).map(|ms| super::time::day_title(ms, &tz, util::now_ms(), true))
    });
    match (address(), to_day) {
        (Some(target), _) if target.settings => w().login.to_open_this_cameras_settings.into(),
        (Some(target), _) if target.video.is_some() => w().login.to_see_this_video.into(),
        (Some(_), None) => w().login.to_see_this_camera.into(),
        (Some(_), Some(d)) => fill(w().login.to_see_this_camera_2, &[("value", &d)]),
        (None, Some(d)) => fill(w().login.to_see, &[("value", &d)]),
        (None, None) => w().login.to_see_your_cameras.into(),
    }
}

/// The login page from outside: it stands in for whatever the address asked for. `why`: what
/// happened, when that brought the person here ("You logged out.", or the login ended).
#[component]
pub(super) fn LoginPage(why: Signal<Option<&'static str>>, on_done: Callback<()>) -> impl IntoView {
    if let Some(d) = util::window().document() {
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
    move || match temporary.get() {
        Some(current) => view! { <ChoosePassword kind=NewPassword::Temporary(current) page=page on_done=on_done /> }.into_any(),
        None => view! {
            {line.map(|l| view! { <h1 id="page-title" tabindex="-1">{w().shared.log_in}</h1><p id="login-line">{l}</p> })}
            <CloudForm on_done=on_done temporary=got_temporary page=page />
        }
        .into_any(),
    }
}

#[component]
fn CloudForm(on_done: Callback<()>, temporary: Callback<String>, page: bool) -> impl IntoView {
    let f = Form::new(None);
    let panel = RwSignal::new(None::<EmailPanelKind>);
    let passkey = passkeys::supported();
    let host = util::window().location().host().unwrap_or_default();
    request_animation_frame(|| {
        focus("#owner-email");
    });
    let back = move |_| {
        f.code_step.set(false);
        f.code.set(String::new());
        f.pw.set(String::new());
        f.err.set(None);
        focus_soon("#owner-pw");
    };
    let code_field = move || {
        view! {
            <div class="field">
                <label for="owner-code">{w().login.code}</label>
                <p class="hint" id="owner-code-hint">{w().login.code_prompt}</p>
                <input id="owner-code" class="code" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9]*" maxlength="7"
                    readonly=move || f.busy.get() aria-invalid=move || f.invalid(true) aria-describedby="owner-code-hint owner-err owner-wait"
                    prop:value=move || f.code.get() on:input=move |e| f.code.set(event_target_value(&e)) />
            </div>
        }
    };
    let email_field = move || {
        view! {
            <div class="field">
                <label for="owner-email">{w().auth.email}</label>
                <input id="owner-email" type="email" name="username" autocomplete="username" autocapitalize="none" spellcheck="false"
                    readonly=move || f.busy.get() aria-invalid=move || f.email_invalid() aria-describedby="owner-err"
                    prop:value=move || f.email.get() on:input=move |e| f.email.set(event_target_value(&e)) />
            </div>
        }
    };
    // "Forgot the password?" and "No account?" each open the email line under them, one at a time
    let opener = move |kind: EmailPanelKind, label: &'static str| {
        view! {
            <button type="button" class="quiet" aria-expanded=move || (panel.get() == Some(kind)).to_string()
                on:click=move |_| panel.update(|p| *p = if *p == Some(kind) { None } else { Some(kind) })>{label}</button>
            <Show when=move || panel.get() == Some(kind)>
                <EmailPanel kind=kind email=f.email.get_untracked() />
            </Show>
        }
    };
    view! {
        <form class="login-form" on:submit=move |e| { e.prevent_default(); f.submit(on_done, Some(temporary)); } novalidate>
            <Show when=move || f.code_step.get() fallback=move || view! { {email_field()}{password_field(f)} }>
                {code_field()}
            </Show>
            {f.messages()}
            {f.button()}
            {passkey.then(|| view! {
                <Show when=move || !f.code_step.get()>
                    <div class="actions">
                        <button type="button" class="secondary" id="passkey-go" disabled=move || f.held() on:click=move |_| f.passkey(on_done)>{w().auth.passkey_login}</button>
                    </div>
                </Show>
            })}
            <Show when=move || f.code_step.get() fallback=move || view! { <p class="hint">{fill(w().login.you_stay_logged_in_to, &[("host", &host)])}</p> }>
                <button type="button" class="quiet" on:click=back>{w().login.use_another_password}</button>
            </Show>
        </form>
        <div class="login-foot">
            {page.then(|| view! { <p class="hint at-home">{w().login.at_home_on_the_home}</p> })}
            {opener(EmailPanelKind::Forgot, w().login.forgot_the_password)}
            {opener(EmailPanelKind::Signup, w().auth.signup)}
        </div>
    }
}

/// What the email line asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EmailPanelKind {
    /// a link to choose a new password
    Forgot,
    /// a new account, with a temporary password
    Signup,
}

/// One line: the email address and "Send me a link" (or "Send my temporary password"), then what
/// was sent. The server answers the same whether the address has an account or not.
#[component]
pub(super) fn EmailPanel(kind: EmailPanelKind, email: String) -> impl IntoView {
    let signup = kind == EmailPanelKind::Signup;
    let typed = RwSignal::new(email);
    let (busy, sent) = (RwSignal::new(false), RwSignal::new(false));
    // the error, and whether it is about the address
    let err = RwSignal::new(None::<(&'static str, bool)>);
    let fail = move |why: &'static str, field: bool| {
        err.set(Some((why, field)));
        focus_soon(if field { "#recovery-email" } else { "#recovery-go" });
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let email = email_of(&typed.get_untracked());
        if email.is_empty() {
            return fail(w().auth.email_needed, true);
        }
        err.set(None);
        busy.set(true);
        spawn_local(async move {
            let url = if signup { "/api/signup" } else { "/api/password/forgot" };
            let body = serde_json::json!({ "email": email, "lang": crate::locales::lang().code() });
            let r = auth::request("POST", url, Some(body)).await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(_) => {
                    sent.set(true);
                    focus_soon("#recovery-sent");
                }
                Err(e) if e.status == 400 => fail(w().auth.email_invalid, true),
                Err(e) => fail(e.line(), false),
            }
        });
    };
    move || {
        if sent.get() {
            view! { <p class="hint" id="recovery-sent" tabindex="-1" role="status">{if signup { w().auth.signup_sent } else { w().auth.reset_sent }}</p> }.into_any()
        } else {
            view! {
                <form class="login-form" novalidate on:submit=submit>
                    <div class="field">
                        <label for="recovery-email">{w().auth.email}</label>
                        <input id="recovery-email" type="email" name="email" autocomplete="email" autocapitalize="none" spellcheck="false"
                            readonly=busy aria-describedby="recovery-err" aria-invalid=move || err.with(|e| e.is_some_and(|e| e.1)).to_string()
                            prop:value=move || typed.get() on:input=move |e| typed.set(event_target_value(&e)) />
                    </div>
                    <p class="field-error" id="recovery-err" role="alert">{move || err.get().map(|e| e.0)}</p>
                    <div class="actions">
                        <button type="submit" id="recovery-go" disabled=busy aria-busy=move || busy.get().to_string()>
                            {move || if busy.get() { w().auth.sending } else if signup { w().auth.send_temporary } else { w().auth.send_link }}
                        </button>
                    </div>
                </form>
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Refusal, cloud_refusal, email_of};
    use crate::watch::auth;

    #[test]
    fn reads_cloud_refusals() {
        let of = |status, body: &str, passkey| cloud_refusal(&auth::Refusal { status, body: body.into() }, passkey);
        assert_eq!(of(401, "email needed", false), Refusal::EmailNeeded);
        assert_eq!(of(401, "email needed", true), Refusal::EmailNeeded);
        assert_eq!(of(401, "wrong password: 2 tries left", false), Refusal::Wrong { code: false, left: Some(2) });
        assert_eq!(of(401, "code needed", false), Refusal::CodeNeeded);
        assert_eq!(of(429, "too many wrong tries: wait 8 s", true), Refusal::Wait(8));
        assert_eq!(of(401, "that passkey isn't known here", true), Refusal::PasskeyUnknown);
        assert_eq!(of(401, "the passkey couldn't be checked", true), Refusal::PasskeyFailed);
        assert_eq!(of(403, "account suspended", false), Refusal::Suspended);
        assert_eq!(of(403, "choose your own password first", false), Refusal::Failed);
        assert_eq!(of(0, "TypeError", false), Refusal::Unreachable);
        assert_eq!(of(500, "", false), Refusal::Failed);
        assert_eq!(email_of("  Ana@Example.COM "), "ana@example.com");
    }

    #[test]
    fn reads_refusals() {
        assert_eq!(Refusal::of("wrong password: 3 tries left"), Refusal::Wrong { code: false, left: Some(3) });
        assert_eq!(Refusal::of("wrong password or code"), Refusal::Wrong { code: false, left: None });
        assert_eq!(Refusal::of("wrong code: 0 tries left"), Refusal::Wrong { code: true, left: Some(0) });
        assert_eq!(Refusal::of("code needed"), Refusal::CodeNeeded);
        assert_eq!(Refusal::of("too many wrong tries: wait 8 s"), Refusal::Wait(8));
        assert_eq!(Refusal::of("disconnected"), Refusal::Unreachable);
        assert_eq!(Refusal::of("HTTP 500"), Refusal::Failed);
        assert_eq!(Refusal::Wrong { code: false, left: Some(2) }.line(false), "⚠ That password didn't work. 2 more wrong tries and you'll have to wait.");
        assert_eq!(Refusal::Wrong { code: false, left: Some(0) }.line(false), "⚠ That password didn't work. From now on, each wrong try makes you wait a little longer.");
    }
}
