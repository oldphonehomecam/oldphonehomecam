//! The owner's log in: the page that stands in for `/watch` from outside when this browser has no
//! login, the same on the camera page, and the panel "Owner log in" opens on the home Wi-Fi.
//! All check the password the same way and say the same things when it doesn't work.

use super::parts::day_title;
use super::{Ctx, address, day, focus, focus_soon, hash, lan_session_key};
use crate::{Frame, net, util};
use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::Action;

/// Why a try didn't get in, read from the server's or the home computer's answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Refusal {
    /// nothing typed (caught here, nothing sent)
    Empty,
    /// not a 6-digit code (caught here)
    BadCode,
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
            Some(2) => "2 more wrong tries and you'll have to wait.",
            Some(1) => "1 more wrong try and you'll have to wait.",
            Some(0) => "From now on, each wrong try makes you wait a little longer.",
            _ => "Check it and try again.",
        };
        match self {
            Self::Empty => "⚠ Type the password.".into(),
            Self::BadCode => "⚠ Type the 6-digit code.".into(),
            Self::Wrong { code: false, left } => format!("⚠ That password didn't work. {}", after(left)),
            Self::Wrong { code: true, left } => {
                let more = if left.is_some_and(|l| l <= 2) { format!(" {}", after(left)) } else { String::new() };
                format!("⚠ That code didn't work. Codes change every 30 seconds; use the newest one.{more}")
            }
            Self::Unreachable if lan => "⚠ Couldn't reach the home computer. Check the Wi-Fi and try again.".into(),
            Self::Unreachable => "⚠ Can't connect right now. Check your internet and try again.".into(),
            Self::Failed if lan => "⚠ Something went wrong on the home computer. Try again in a moment.".into(),
            Self::Failed => "⚠ Something went wrong. Try again in a moment.".into(),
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
    let when = if s < 60 { format!("{s} s") } else { format!("{} min", s.div_ceil(60)) };
    format!("⚠ Too many wrong tries. You can try again in {when}.")
}

const CODE_PROMPT: &str = "Enter the 6-digit code from your authenticator app.";

/// One try: the server's `/api/login` from outside, or the home computer's login on its own page.
async fn try_login(at_home: Option<Ctx>, password: String, code: String) -> Result<(), Refusal> {
    if let Some(ctx) = at_home {
        let c = ctx.client.get_untracked().ok_or(Refusal::Unreachable)?;
        let token = c.act_for(Action::Login { password }).await.map_err(|e| {
            leptos::logging::log!("owner login: {e}");
            Refusal::of(&e)
        })?;
        if let Some(t) = token.as_str() {
            util::local_set(&lan_session_key(&c), t);
        }
        return Ok(());
    }
    let body = serde_json::json!({ "password": password, "code": code }).to_string();
    match util::fetch_status("/api/login", Some(&body)).await {
        Ok((200, _)) => Ok(()),
        Ok((401 | 429, why)) => Err(Refusal::of(&why)),
        Ok((status, why)) => {
            leptos::logging::log!("login: {status} {why}");
            Err(Refusal::Failed)
        }
        Err(e) => {
            leptos::logging::log!("login: {e}");
            Err(Refusal::Unreachable)
        }
    }
}

/// The form's state, shared by the page and the panel.
#[derive(Clone, Copy)]
struct Form {
    frame: Frame,
    /// the home computer's own page: it is asked, on the page's connection
    at_home: Option<Ctx>,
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

    fn submit(self, done: Callback<()>) {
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
            let r = try_login(self.at_home, password, if step2 { code } else { String::new() }).await;
            // the form may have gone meanwhile (the page left)
            if self.busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(()) => {
                    self.pw.set(String::new());
                    self.code.set(String::new());
                    done.run(());
                }
                Err(Refusal::CodeNeeded) => {
                    self.code_step.set(true);
                    self.frame.say(CODE_PROMPT, false);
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
            _ => focus_soon("#owner-go"),
        }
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
            self.frame.say("You can try again now.", false);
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
            0 if self.waited.get() => "You can try again now.".into(),
            0 => String::new(),
            s => wait_line(s),
        }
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
                {move || if self.busy.get() { "Logging in…" } else { "Log in" }}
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
        <input class="sr" type="text" name="username" autocomplete="username" value="owner" readonly tabindex="-1" aria-hidden="true" />
        <div class="field">
            <label for="owner-pw">{if at_home { "Owner password" } else { "Password" }}</label>
            {(!at_home).then(|| view! { <p class="hint" id="owner-pw-hint">"The one chosen when the cameras were set up. If that wasn't you, ask the person who did."</p> })}
            <div class="pwrow">
                <input id="owner-pw" type=move || if f.shown.get() { "text" } else { "password" } name="password" autocomplete="current-password"
                    autocapitalize="none" spellcheck="false" readonly=move || f.busy.get() aria-invalid=move || f.invalid(false)
                    aria-describedby="owner-pw-hint owner-caps owner-err owner-wait"
                    prop:value=move || f.pw.get() on:input=move |e| f.pw.set(event_target_value(&e))
                    on:keydown=caps on:keyup=caps on:blur=move |_| f.caps.set(false) />
                <button type="button" class="quiet show" aria-pressed=move || if f.shown.get() { "true" } else { "false" } aria-controls="owner-pw"
                    on:click=move |_| f.shown.update(|s| *s = !*s)>{move || if f.shown.get() { "Hide" } else { "Show" }}</button>
            </div>
            <p class="hint" id="owner-caps">{move || if f.caps.get() { "Caps Lock is on." } else { "" }}</p>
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
            <h2>"No owner password yet"</h2>
            <p>"Until it's set, anyone on this Wi-Fi can add a camera, and nobody can change settings."</p>
            {(!here).then(|| view! { <p>"Set it on the home computer itself. In its browser, open "<code>{format!("http://localhost:{port}")}</code>". Then load this page again and log in."</p> })}
            <div class="actions">
                {here.then(|| view! { <a class="button" href="/">"Set it now"</a> })}
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>"Close"</button>
            </div>
        </div>
    }
}

#[component]
fn OwnerForm(keys: Callback<leptos::ev::KeyboardEvent>, on_done: Callback<()>, on_cancel: Callback<()>) -> impl IntoView {
    let f = Form::new(Some(expect_context::<Ctx>()));
    view! {
        <form class="panel login" on:submit=move |e| { e.prevent_default(); f.submit(on_done); } on:keydown=move |e| keys.run(e) novalidate>
            <h2>"Owner log in"</h2>
            <p>"The owner adds cameras, and chooses which videos are kept. Watching at home needs no password."</p>
            {password_field(f)}
            {f.messages()}
            <div class="actions">
                {f.button()}
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>"Cancel"</button>
            </div>
        </form>
    }
}

/// What the login leads to, read from the address: it opens there afterwards.
fn what_for() -> String {
    let path = util::window().location().pathname().unwrap_or_default();
    if matches!(path.trim_end_matches('/'), "/settings" | "/account") {
        return "To open your settings.".into();
    }
    let hash = hash();
    let part = |name: &str| hash.trim_start_matches('#').split('&').find_map(|p| p.strip_prefix(name).and_then(|p| p.strip_prefix('=')).map(String::from));
    let to_day = part("recap").or_else(|| part("day")).and_then(|d| {
        let tz = util::browser_tz();
        day::day_ms(&d, &tz).map(|ms| day_title(ms, &tz, util::now_ms()))
    });
    match (address(), to_day) {
        (Some(w), _) if w.settings => "To open this camera's settings.".into(),
        (Some(w), _) if w.video.is_some() => "To see this video.".into(),
        (Some(_), None) => "To see this camera.".into(),
        (Some(_), Some(d)) => format!("To see this camera, {}.", in_a_sentence(&d)),
        (None, Some(d)) => format!("To see {}.", in_a_sentence(&d)),
        (None, None) => "To see your cameras.".into(),
    }
}

/// "today", "yesterday"; the days keep their capital.
fn in_a_sentence(day: &str) -> String {
    if matches!(day, "Today" | "Yesterday") { day.to_lowercase() } else { day.into() }
}

/// The login page from outside: it stands in for whatever the address asked for. `why`: what
/// happened, when that brought the person here ("You logged out.", or the login ended).
#[component]
pub(super) fn LoginPage(why: Signal<Option<&'static str>>, on_done: Callback<()>) -> impl IntoView {
    if let Some(d) = util::window().document() {
        d.set_title("Log in · Old Phone Home Cam");
    }
    view! {
        <div class="login-page">
            <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
            <h1 id="page-title" tabindex="-1">"Log in"</h1>
            <p id="login-line">{move || why.get().map_or_else(what_for, String::from)}</p>
            <LoginForm on_done=on_done />
            <p class="hint at-home">"At home, on the home Wi-Fi, you can watch without logging in: open the home computer's page there."</p>
        </div>
    }
}

/// The account's login, from outside: the password, and the code where two-step login is on.
#[component]
pub(crate) fn LoginForm(on_done: Callback<()>) -> impl IntoView {
    let f = Form::new(None);
    let forgot = RwSignal::new(false);
    let host = util::window().location().host().unwrap_or_default();
    request_animation_frame(|| {
        focus("#owner-pw");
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
                <label for="owner-code">"Code"</label>
                <p class="hint" id="owner-code-hint">{CODE_PROMPT}</p>
                <input id="owner-code" class="code" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9]*" maxlength="7"
                    readonly=move || f.busy.get() aria-invalid=move || f.invalid(true) aria-describedby="owner-code-hint owner-err owner-wait"
                    prop:value=move || f.code.get() on:input=move |e| f.code.set(event_target_value(&e)) />
            </div>
        }
    };
    view! {
        <form class="login-form" on:submit=move |e| { e.prevent_default(); f.submit(on_done); } novalidate>
            <Show when=move || f.code_step.get() fallback=move || password_field(f)>
                {code_field()}
            </Show>
            {f.messages()}
            {f.button()}
            <Show when=move || f.code_step.get() fallback=move || view! { <p class="hint">{format!("You stay logged in to {host} on this device for 30 days.")}</p> }>
                <button type="button" class="quiet" on:click=back>"Use another password"</button>
            </Show>
        </form>
        <button type="button" class="quiet forgot" aria-expanded=move || if forgot.get() { "true" } else { "false" }
            on:click=move |_| forgot.update(|o| *o = !*o)>"Forgot the password?"</button>
        <Show when=move || forgot.get()>
            <p class="hint">"Whoever set up Old Phone Home Cam can choose a new one."</p>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::Refusal;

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
