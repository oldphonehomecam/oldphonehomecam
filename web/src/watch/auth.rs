//! The cloud account's ways in besides the login form: choosing a password after a temporary one,
//! and a new one from the emailed link (`/reset#t=…`). Cloud only: a home computer has no email.

use super::login::{EmailPanel, EmailPanelKind, LoginPage};
use super::{focus_soon, replace_url};
use crate::locales::{fill, w};
use crate::{Frame, util};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::{NavigateOptions, hooks::use_navigate};
use serde_json::{Value, json};

/// The server's limits on a password's length, in characters.
pub(super) const MIN_PASSWORD: usize = 10;
pub(super) const MAX_PASSWORD: usize = 256;

/// This cloud login was made with the temporary password: nothing else works until the person
/// chooses their own.
pub(crate) fn must_change(me: &Value) -> bool {
    me["lan"].as_bool() != Some(true) && me["must_change_password"].as_bool() == Some(true)
}

/// A refusal from the server: its status (0: no answer) and its words, for the console only. The
/// page says its own sentence for each.
pub(super) struct Refusal {
    pub status: u16,
    pub body: String,
}

impl Refusal {
    /// The sentence for a refusal nothing more specific fits.
    pub(super) fn line(&self) -> &'static str {
        match self.status {
            0 => w().login.cant_connect_right_now_check,
            503 => w().auth.email_unavailable,
            _ => w().login.something_went_wrong_try_again,
        }
    }

    /// The password's length is wrong ("the new password must have …").
    pub(super) fn bad_length(&self) -> bool {
        self.status == 400 && self.body.trim().starts_with("the new password must have")
    }
}

/// Ask the server; anything but 200 is a refusal, logged with its words.
pub(super) async fn request(method: &str, url: &str, body: Option<Value>) -> Result<String, Refusal> {
    let body = body.map(|b| b.to_string());
    match util::fetch_method(method, url, body.as_deref()).await {
        Ok((200, text)) => Ok(text),
        Ok((status, text)) => {
            leptos::logging::log!("{method} {url}: {status} {text}");
            Err(Refusal { status, body: text })
        }
        Err(e) => {
            leptos::logging::log!("{method} {url}: {e}");
            Err(Refusal { status: 0, body: e })
        }
    }
}

/// What the new password replaces.
#[derive(Clone)]
pub(crate) enum NewPassword {
    /// the temporary password just used to log in, kept in memory from the form
    Temporary(String),
    /// the token of the emailed link
    Reset(String),
}

/// "Choose your password" / "Choose a new password": the password twice, then Save. `page`: it is
/// the page's heading (h1), else a part of another page (h2). `on_log_in`: the new password is
/// saved but the account has a 6-digit code, so the person logs in with both (a reset link never
/// stands for the code); without it, `on_done`.
#[component]
pub(super) fn ChoosePassword(kind: NewPassword, page: bool, on_done: Callback<()>, #[prop(optional)] on_log_in: Option<Callback<()>>) -> impl IntoView {
    let reset = matches!(kind, NewPassword::Reset(_));
    let title = if reset { w().auth.choose_new_password } else { w().auth.choose_password };
    if page && let Some(d) = util::window().document() {
        d.set_title(w().auth.title_choose_password);
    }
    let kind = StoredValue::new(kind);
    let (next, again, shown) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(false));
    let busy = RwSignal::new(false);
    // the link is no good: say so, and offer a new one
    let expired = RwSignal::new(kind.with_value(|k| matches!(k, NewPassword::Reset(t) if t.is_empty())));
    // which field is wrong (or the button, when it's not about a field), and why
    let bad = RwSignal::new(None::<(&'static str, String)>);
    focus_soon(if expired.get_untracked() { "#pw-expired" } else { "#pw-choose" });
    let fail = move |at: &'static str, why: String| {
        bad.set(Some((at, why)));
        focus_soon(format!("#{at}"));
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let password = next.get_untracked();
        let n = password.chars().count();
        if n < MIN_PASSWORD {
            return fail("pw-choose", w().setup.use_at_least_10_characters.into());
        }
        if n > MAX_PASSWORD {
            return fail("pw-choose", fill(w().auth.password_too_long, &[("max", &MAX_PASSWORD)]));
        }
        if password != again.get_untracked() {
            return fail("pw-again", w().setup.the_two_passwords_differ.into());
        }
        bad.set(None);
        shown.set(false);
        busy.set(true);
        let (url, body) = kind.with_value(|k| match k {
            NewPassword::Temporary(current) => ("/api/me/password", json!({ "current": current, "new": password })),
            NewPassword::Reset(token) => ("/api/password/reset", json!({ "token": token, "password": password })),
        });
        spawn_local(async move {
            let r = request("POST", url, Some(body)).await;
            // the page may have gone meanwhile
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(body) => {
                    next.set(String::new());
                    again.set(String::new());
                    match on_log_in {
                        Some(log_in) if !logged_in(&body) => log_in.run(()),
                        _ => on_done.run(()),
                    }
                }
                Err(e) if e.bad_length() => fail("pw-choose", fill(w().auth.password_too_long, &[("max", &MAX_PASSWORD)])),
                Err(e) if reset && e.status == 400 => {
                    expired.set(true);
                    focus_soon("#pw-expired");
                }
                Err(e) => fail("pw-save", e.line().into()),
            }
        });
    };
    let error = move |at: &'static str| {
        let id = format!("{at}-err");
        move || view! { <p class="field-error" id=id.clone() role="alert">{move || bad.with(|b| b.as_ref().filter(|b| b.0 == at).map(|b| b.1.clone()))}</p> }
    };
    let field = move |id: &'static str, label: &'static str, value: RwSignal<String>, described: &'static str| {
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <input id=id type=move || if shown.get() { "text" } else { "password" } autocomplete="new-password" autocapitalize="none" spellcheck="false"
                    readonly=busy aria-describedby=described aria-invalid=move || bad.with(|b| b.as_ref().is_some_and(|b| b.0 == id)).to_string()
                    prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) />
                {error(id)()}
            </div>
        }
    };
    view! {
        {if page {
            view! { <h1 id="page-title" tabindex="-1">{title}</h1> }.into_any()
        } else {
            view! { <h2 id="pw-title" tabindex="-1">{title}</h2> }.into_any()
        }}
        <Show when=move || expired.get() fallback=move || view! {
            {(!reset).then(|| view! { <p class="lead" id="pw-line">{w().auth.temporary_once}</p> })}
            <form class="login-form" novalidate on:submit=submit>
                {field("pw-choose", w().account.new_password, next, "pw-line pw-hint pw-choose-err")}
                <p class="hint" id="pw-hint">{w().auth.password_hint}</p>
                {field("pw-again", w().setup.the_same_password_again, again, "pw-again-err")}
                <label class="check"><input type="checkbox" prop:checked=shown on:change=move |e| shown.set(event_target_checked(&e)) />{w().account.show_passwords}</label>
                {error("pw-save")()}
                <div class="actions">
                    <button type="submit" id="pw-save" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { w().settings.saving } else { w().shared.save }}</button>
                </div>
            </form>
        }>
            <ExpiredLink />
        </Show>
    }
}

/// The emailed link is no good: say so, and offer to send a new one, right here.
#[component]
fn ExpiredLink() -> impl IntoView {
    let asking = RwSignal::new(false);
    let ask = move |_| {
        asking.update(|a| *a = !*a);
        if asking.get_untracked() {
            focus_soon("#recovery-email");
        }
    };
    view! {
        <p class="field-error" role="alert">{w().auth.reset_expired}</p>
        <div class="login-foot">
            <button type="button" class="quiet" id="pw-expired" aria-expanded=move || asking.get().to_string() on:click=ask>{w().auth.send_new_link}</button>
            <Show when=move || asking.get()>
                <EmailPanel kind=EmailPanelKind::Forgot email=String::new() />
            </Show>
        </div>
    }
}

/// Whether a reset's answer logged this browser in (`{"authenticated": false}`: the account has a
/// 6-digit code, so it logs in with the new password and the code).
fn logged_in(body: &str) -> bool {
    serde_json::from_str::<Value>(body).map_or(true, |v| v["authenticated"].as_bool() != Some(false))
}

/// The emailed link's token, from the address's fragment (`#t=…`): browsers send a fragment
/// nowhere, not even to the server, nor in a `Referer`.
fn link_token(hash: &str) -> Option<String> {
    let fragment = hash.strip_prefix('#').unwrap_or(hash);
    fragment.split('&').find_map(|pair| pair.strip_prefix("t=")).filter(|t| !t.is_empty()).map(String::from)
}

/// `/reset#t=…`, the emailed link: a new password, then logged in and on to `/watch`; or, for an
/// account with a 6-digit code, the login page with a word that the password is saved.
#[component]
pub(crate) fn ResetPage() -> impl IntoView {
    let token = link_token(&util::window().location().hash().unwrap_or_default()).unwrap_or_default();
    // the token is for this visit only: out of the address bar, the history and any screenshot
    replace_url("/reset");
    let frame = expect_context::<Frame>();
    let navigate = StoredValue::new(use_navigate());
    // a home computer's own page has no accounts (an unreachable server: the form says so on Save)
    let cloud = RwSignal::new(None::<bool>);
    spawn_local(async move {
        let lan = crate::net::me().await.is_ok_and(|m| m["lan"].as_bool() == Some(true));
        cloud.try_set(Some(!lan));
    });
    let done = Callback::new(move |()| {
        frame.cloud_signed_in.set(true);
        frame.say(w().shared.logged_in, false);
        navigate.with_value(|go| go("/watch", NavigateOptions { replace: true, ..NavigateOptions::default() }));
    });
    // saved, and the person logs in with it and the code, right here; a reload finds the login
    let log_in = RwSignal::new(false);
    let to_log_in = Callback::new(move |()| {
        replace_url("/watch");
        log_in.set(true);
        frame.say(w().auth.reset_log_in_with_code, false);
    });
    move || match (cloud.get(), log_in.get()) {
        (Some(true), true) => view! { <LoginPage why=Signal::stored(Some(w().auth.reset_log_in_with_code)) on_done=done /> }.into_any(),
        (Some(true), false) => view! {
            <div class="login-page">
                <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
                <ChoosePassword kind=NewPassword::Reset(token.clone()) page=true on_done=done on_log_in=to_log_in />
            </div>
        }
        .into_any(),
        (Some(false), _) => w().page.route_not_found.into_any(),
        (None, _) => ().into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::{link_token, logged_in, must_change};
    use serde_json::json;

    #[test]
    fn the_links_token_is_in_its_fragment() {
        assert_eq!(link_token("#t=abc-_123").as_deref(), Some("abc-_123"));
        assert_eq!(link_token("#x=1&t=abc").as_deref(), Some("abc"));
        assert_eq!(link_token(""), None);
        assert_eq!(link_token("#t="), None);
    }

    #[test]
    fn a_reset_of_an_account_with_a_code_doesnt_log_in() {
        assert!(!logged_in(r#"{"authenticated":false}"#));
        assert!(logged_in(r#"{"authenticated":true,"account_id":"u-1"}"#));
        assert!(logged_in(r#"{"logged_out":1}"#), "a change of the temporary password");
    }

    #[test]
    fn only_a_cloud_login_with_the_temporary_password_must_change() {
        assert!(must_change(&json!({ "authenticated": true, "must_change_password": true })));
        assert!(!must_change(&json!({ "authenticated": true, "must_change_password": false })));
        assert!(!must_change(&json!({ "authenticated": true })));
        assert!(!must_change(&json!({ "lan": true, "must_change_password": true })));
    }
}
