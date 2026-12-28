//! The account's rows in Settings: who it is, the password, the other devices, the space it uses,
//! and the person's own data.

use crate::locales::{fill, w};

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::auth;
use super::parts::Ask;
use super::passkeys;
use super::prefs::Op;
use super::settings::{Fold, Switch};
use super::time::{day_label, gb, use_clock};
use super::{Connection, Ctx, focus_soon, reason};
use crate::util;

/// How much of a limit is used: words, and a bar.
fn meter(label: &'static str, used: u64, limit: u64) -> impl IntoView {
    let p = if limit == 0 { 0.0 } else { (used as f64 / limit as f64 * 100.0).clamp(0.0, 100.0) };
    let words = if limit == 0 { fill(w().account.used, &[("size", &gb(used))]) } else { fill(w().account.of, &[("size", &gb(used)), ("size2", &gb(limit))]) };
    let full = p >= 90.0;
    view! {
        <li>
            <div class="srow meter-row">
                <span class="text"><span class="title">{label}</span><span class="sub">{words}</span></span>
                <div class="meter" role="progressbar" aria-label=label aria-valuenow=format!("{p:.0}") aria-valuemin="0" aria-valuemax="100">
                    <div class="meter-fill" class:bad=full style=format!("width: {p:.1}%")></div>
                </div>
            </div>
        </li>
    }
}

/// The cloud's space, and what was watched from outside this month.
#[component]
pub(super) fn SpaceRows() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let a = ctx.account.get();
        view! {
            {(a.storage_bytes > 0 || a.storage_used > 0).then(|| meter(w().account.space, a.storage_used, a.storage_bytes))}
            {(a.egress_bytes > 0 || a.egress_used > 0).then(|| meter(w().account.watched_from_outside_this_month, a.egress_used, a.egress_bytes))}
        }
    }
}

/// Who this is, the password, the other devices, and logging out.
#[component]
pub(super) fn AccountRows(conn: Connection) -> impl IntoView {
    let ctx = conn.ctx;
    let who = move || {
        let a = ctx.account.get();
        let email = if a.email.is_empty() { w().account.owner.into() } else { a.email.clone() };
        // no plans in the app
        let plan = (!util::in_app() && !a.plan.is_empty()).then(|| a.plan_title().to_string());
        view! { <li><div class="srow"><span class="text"><span class="title">{email}</span>{plan.map(|p| view! { <span class="sub">{p}</span> })}</span></div></li> }
    };
    view! {
        <ul class="set-list">
            {who}
            <PasswordRow />
            <PasskeyRow />
            <OtherDevices />
            <li><LogOut conn=conn /></li>
        </ul>
    }
}

/// How times are written, everywhere: here, on the home's own page, in the recap and its email.
#[component]
pub(super) fn ClockRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let on = Memo::new(move |_| ctx.account.with(|a| a.hour12));
    let set = Callback::new(move |want: bool| {
        let body = serde_json::json!({ "hour12": want }).to_string();
        op.run(w().settings.change_failed, async move { util::fetch_method("PUT", "/api/me/clock", Some(&body)).await }, move |_| {
            ctx.account.update(|a| a.hour12 = Some(want));
            use_clock(want);
            ctx.frame.say(if want { w().account.account_12_hour_clock_on } else { w().account.account_12_hour_clock_off }, false);
            // what is kept for the next visit says so too
            ctx.refresh();
        });
    });
    let line = Signal::derive(move || if on.get() == Some(true) { w().account.times_show_as_2_05.to_string() } else { w().account.times_show_as_14_05.to_string() });
    view! {
        <Show when=move || on.with(Option::is_some)>
            <li>
                <Switch id="clock12" title=Signal::stored(w().account.account_12_hour_clock.to_string()) line=line on=Signal::derive(move || on.get() == Some(true)) off=op.busy set=set />
                {op.error()}
            </li>
        </Show>
    }
}

/// "Log out", of the account, or of the owner's things on the home Wi-Fi.
#[component]
pub(super) fn LogOut(conn: Connection) -> impl IntoView {
    let ctx = conn.ctx;
    let (busy, err) = (RwSignal::new(false), RwSignal::new(String::new()));
    let click = move |_| {
        ctx.frame.guard(move || {
            busy.set(true);
            err.set(String::new());
            spawn_local(async move {
                if let Err(e) = conn.log_out().await {
                    err.try_set(fill(w().account.couldnt_log_out_try_again, &[("value", &reason(&e))]));
                }
                busy.try_set(false);
            });
        });
    };
    view! {
        <button type="button" class="bare srow" disabled=busy aria-busy=move || busy.get().to_string() on:click=click>
            <span class="text">
                <span class="title">{move || if busy.get() { w().account.logging_out } else { w().account.log_out }}</span>
                <span class="sub">{move || if ctx.lan.get() { w().account.of_the_owners_things_on } else { w().account.of_this_device }}</span>
            </span>
        </button>
        <p class="field-error" role="alert">{err}</p>
    }
}

/// What a reply says of the other logins it ended (each login counts, not each device).
fn logged_out(body: &str) -> &'static str {
    let n = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v["logged_out"].as_u64());
    if n == Some(0) { w().account.no_other_device_was_logged } else { w().account.every_other_device_is_logged }
}

#[component]
fn PasswordRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let adding = move || !ctx.account.with(|a| a.has_password);
    let (now, new, shown) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(false));
    let (open, done) = (RwSignal::new(false), RwSignal::new(String::new()));
    // which field is wrong, and why
    let bad = RwSignal::new(Option::<(&'static str, String)>::None);
    let busy = RwSignal::new(false);
    let fail = move |field: &'static str, why: String| {
        bad.set(Some((field, why)));
        focus_soon(format!("#{field}"));
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let add = !ctx.account.with_untracked(|a| a.has_password);
        let current = if add { String::new() } else { now.get_untracked() };
        let next = new.get_untracked();
        bad.set(None);
        if !add && current.is_empty() {
            return fail("pw-now", w().account.type_the_password_you_use.into());
        }
        match next.chars().count() {
            n if n < auth::MIN_PASSWORD => return fail("pw-new", w().account.use_10_characters_or_more.into()),
            n if n > auth::MAX_PASSWORD => return fail("pw-new", fill(w().auth.account_use_at_most, &[("max", &auth::MAX_PASSWORD)])),
            _ => {}
        }
        busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "current": current, "new": next });
            let r = auth::request("POST", "/api/me/password", Some(body)).await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(body) => {
                    ctx.account.update(|a| a.has_password = true);
                    now.set(String::new());
                    new.set(String::new());
                    shown.set(false);
                    open.set(false);
                    if add {
                        done.set(w().auth.password_added.into());
                        ctx.frame.say(w().auth.password_added, false);
                    } else {
                        done.set(fill(w().account.password_changed, &[("value", &logged_out(&body))]));
                        ctx.frame.say(w().account.password_changed_2, false);
                    }
                    // the form closed under the focus: back to its row
                    focus_soon("#account-password");
                }
                // adding one is allowed only for a while after logging in
                Err(e) if add && e.status == 401 => fail("pw-submit", w().auth.log_in_again_to_add.into()),
                Err(e) if e.status == 401 && e.body.starts_with("wrong password") => fail("pw-now", w().account.that_isnt_the_password_you.into()),
                Err(e) if e.bad_length() => fail("pw-new", fill(w().auth.account_use_at_most, &[("max", &auth::MAX_PASSWORD)])),
                Err(e) => fail("pw-submit", e.line().into()),
            }
        });
    };
    let error = move |field: &'static str| move || bad.get().filter(|b| b.0 == field).map(|b| view! { <p class="field-error" role="alert" id=format!("{field}-err")>{b.1}</p> });
    let input = move |id: &'static str, label: &'static str, complete: &'static str, v: RwSignal<String>| {
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <input id=id type=move || if shown.get() { "text" } else { "password" } autocomplete=complete autocapitalize="none" spellcheck="false"
                    readonly=busy aria-describedby=format!("{id}-err") aria-invalid=move || bad.with(|b| b.as_ref().is_some_and(|b| b.0 == id)).to_string()
                    prop:value=move || v.get() on:input=move |e| v.set(event_target_value(&e)) />
                {error(id)}
            </div>
        }
    };
    let line = Signal::derive(move || if done.with(String::is_empty) { if adding() { String::new() } else { w().account.for_this_account_and_for.to_string() } } else { done.get() });
    let title = Signal::derive(move || if adding() { w().auth.add_password } else { w().shared.password }.to_string());
    view! {
        <li><Fold id="account-password" title=title line=line open=open>
            <form novalidate on:submit=submit>
                <input class="sr" type="text" name="username" autocomplete="username" value=move || ctx.account.with(|a| a.email.clone()) readonly tabindex="-1" aria-hidden="true" />
                {move || (!adding()).then(|| input("pw-now", w().account.password_now, "current-password", now))}
                {input("pw-new", w().account.new_password, "new-password", new)}
                <label class="check"><input type="checkbox" prop:checked=shown on:change=move |e| shown.set(event_target_checked(&e)) />{w().account.show_passwords}</label>
                <p class="hint">{w().account.every_other_device_is_logged_2}</p>
                {error("pw-submit")()}
                <div class="actions">
                    <button type="submit" id="pw-submit" disabled=busy aria-busy=move || busy.get().to_string()>
                        {move || match (busy.get(), adding()) { (true, true) => w().auth.adding, (true, false) => w().account.changing, (false, true) => w().auth.add_password, (false, false) => w().account.change_password }}
                    </button>
                </div>
            </form>
        </Fold></li>
    }
}

/// A passkey of the account, as `GET /api/passkeys` lists it (times in unix seconds).
#[derive(Clone, serde::Deserialize)]
struct Passkey {
    id: String,
    name: String,
    created_at: i64,
    last_used_at: Option<i64>,
}

/// The sentence for a refusal: no answer, or `other`.
fn refused(e: &auth::Refusal, other: &'static str) -> &'static str {
    if e.status == 0 { w().login.cant_connect_right_now_check } else { other }
}

/// Adding or removing a passkey takes a login of the last 10 minutes: this one is older.
fn login_too_old(e: &auth::Refusal) -> bool {
    e.status == 401 && e.body.trim() == "log in again first"
}

async fn load_passkeys() -> Result<Vec<Passkey>, &'static str> {
    let body = auth::request("GET", "/api/passkeys", None).await.map_err(|e| refused(&e, w().auth.passkey_list_failed))?;
    serde_json::from_str(&body).map_err(|e| {
        leptos::logging::log!("passkeys: {e}");
        w().auth.passkey_list_failed
    })
}

/// The account's passkeys: each with when it was added and last used, and Remove; and "Add a
/// passkey" where the browser can make one.
#[component]
fn PasskeyRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, busy) = (RwSignal::new(false), RwSignal::new(false));
    let list = RwSignal::new(Vec::<Passkey>::new());
    // the one whose Remove was asked
    let asked = RwSignal::new(None::<String>);
    let err = RwSignal::new("");
    let load = move || {
        busy.set(true);
        spawn_local(async move {
            let r = load_passkeys().await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(keys) => list.set(keys),
                Err(why) => err.set(why),
            }
        });
    };
    // asked each time the row opens
    Effect::new(move |_| {
        if open.get() {
            err.set("");
            load();
        }
    });
    // asking to remove one clears what an earlier add said
    Effect::new(move |_| {
        if asked.with(Option::is_some) {
            err.set("");
        }
    });
    let add = move |_| {
        if busy.get_untracked() {
            return;
        }
        asked.set(None);
        err.set("");
        busy.set(true);
        spawn_local(async move {
            let r = passkeys::add().await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(()) => {
                    ctx.frame.say(w().auth.passkey_added, false);
                    load();
                }
                Err(passkeys::Error::Cancelled) => {}
                Err(passkeys::Error::Exists) => err.set(w().auth.passkey_exists),
                Err(passkeys::Error::Browser) => err.set(w().auth.passkey_add_failed),
                Err(passkeys::Error::Server(e)) if login_too_old(&e) => err.set(w().auth.passkey_log_in_again_to_add),
                Err(passkeys::Error::Server(e)) => err.set(refused(&e, w().auth.passkey_add_failed)),
            }
            focus_soon("#passkey-add");
        });
    };
    view! {
        <li><Fold id="account-passkeys" title=Signal::stored(w().auth.passkeys.to_string()) line=Signal::stored(w().auth.passkey_intro.to_string()) open=open>
            <ul class="set-list" aria-busy=move || busy.get().to_string()>
                <For each=move || list.get() key=|k| (k.id.clone(), k.last_used_at) let:key>
                    <PasskeyItem key=key list=list asked=asked />
                </For>
            </ul>
            <p class="field-error" role="alert">{err}</p>
            {passkeys::supported().then(|| view! {
                <div class="actions">
                    <button type="button" class="secondary" id="passkey-add" disabled=busy aria-busy=move || busy.get().to_string() on:click=add>
                        {move || if busy.get() { w().auth.adding } else { w().auth.passkey_add }}
                    </button>
                </div>
            })}
        </Fold></li>
    }
}

/// One passkey: its name, when it was added and last used, and Remove (asked first).
#[component]
fn PasskeyItem(key: Passkey, list: RwSignal<Vec<Passkey>>, asked: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let Passkey { id, name, created_at, last_used_at } = key;
    let date = |s: i64| day_label(s.saturating_mul(1000), &util::browser_tz(), util::now_ms(), true);
    let added = fill(w().auth.passkey_added_on, &[("date", &date(created_at))]);
    let used = last_used_at.map_or_else(|| w().auth.passkey_never_used.into(), |s| fill(w().auth.passkey_used_on, &[("date", &date(s))]));
    let question = fill(w().auth.passkey_remove_question, &[("name", &name)]);
    let button = format!("passkey-{}", util::random_id(6));
    let opener = format!("#{button}");
    let id = StoredValue::new(id);
    let (busy, err) = (RwSignal::new(false), RwSignal::new(String::new()));
    let here = Memo::new(move |_| asked.with(|a| a.as_ref().is_some_and(|a| id.with_value(|id| a == id))));
    let keep = Callback::new(move |()| {
        asked.set(None);
        focus_soon(opener.clone());
    });
    let act = Callback::new(move |()| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        err.set(String::new());
        let id = id.get_value();
        spawn_local(async move {
            let r = auth::request("DELETE", &format!("/api/passkeys/{}", js_sys::encode_uri_component(&id)), None).await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                // already gone counts as removed
                Ok(_) | Err(auth::Refusal { status: 404, .. }) => {
                    asked.set(None);
                    list.update(|l| l.retain(|k| k.id != id));
                    ctx.frame.say(w().auth.passkey_removed, false);
                    focus_soon("#account-passkeys");
                }
                Err(e) => {
                    err.set(
                        if e.status == 409 {
                            w().auth.passkey_only_way
                        } else if login_too_old(&e) {
                            w().auth.passkey_log_in_again_to_remove
                        } else {
                            refused(&e, w().auth.passkey_remove_failed)
                        }
                        .into(),
                    );
                    focus_soon(".askbox .keep");
                }
            }
        });
    });
    view! {
        <li>
            <div class="srow">
                <span class="text">
                    <span class="title">{name}</span>
                    <span class="sub">{added}</span>
                    <span class="sub">{used}</span>
                </span>
                <button type="button" class="quiet" id=button disabled=move || asked.with(Option::is_some)
                    on:click=move |_| asked.set(Some(id.get_value()))>{w().camera_settings.remove}</button>
            </div>
            <Show when=move || here.get()>
                <Ask question=question.clone() keep=w().shared.keep_it act=w().camera_settings.remove acting=w().camera_settings.removing busy=busy.into() error=err on_keep=keep on_act=act />
            </Show>
        </li>
    }
}

#[component]
fn OtherDevices() -> impl IntoView {
    let op = Op::new();
    let done = RwSignal::new(String::new());
    let click = move |_| {
        op.run(w().settings.logout_others_failed, util::fetch_method("POST", "/api/me/logout-others", None), move |body| done.set(logged_out(&body).to_string()));
    };
    view! {
        <li>
            <button type="button" class="bare srow" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=click>
                <span class="text">
                    <span class="title">{move || if op.busy.get() { w().account.logging_out } else { w().account.log_out_other_devices }}</span>
                    <span class="sub" role="status">{move || if done.with(String::is_empty) { w().account.phones_and_browsers_where_this.to_string() } else { done.get() }}</span>
                </span>
            </button>
            {op.error()}
        </li>
    }
}

/// A copy of the person's data, deleting it all, and the policies.
#[component]
pub(super) fn DataRows(conn: Connection, deleted: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = conn.ctx;
    let (export, erase) = (Op::new(), Op::new());
    let open = RwSignal::new(false);
    let download = move |_| {
        export.run(w().settings.download_failed, util::fetch_method("GET", "/api/me/export", None), |body| util::download_json("oldphonehomecam-account-export.json", &body));
    };
    let act = Callback::new(move |()| {
        erase.run(w().settings.delete_account_failed, util::fetch_method("DELETE", "/api/me", None), move |body| {
            let bill = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["billing_notice"].as_str().map(String::from));
            deleted.set(Some(bill.unwrap_or_else(|| w().account.your_homes_videos_and_account.into())));
            conn.signed_out(None);
        });
    });
    let question = Signal::derive(move || {
        let paid = ctx.account.with(|a| matches!(a.plan.as_str(), "basic" | "plus"));
        if paid && !util::in_app() { w().account.erase_with_plan } else { w().account.erase }.to_string()
    });
    view! {
        <li>
            <button type="button" class="bare srow" disabled=export.busy aria-busy=move || export.busy.get().to_string() on:click=download>
                <span class="text">
                    <span class="title">{move || if export.busy.get() { w().account.downloading } else { w().account.download_my_data }}</span>
                    <span class="sub">{w().account.your_account_plan_usage_and}</span>
                </span>
            </button>
            {export.error()}
        </li>
        <li>
            <Fold title=Signal::stored(w().account.delete_my_account.to_string()) line=Signal::stored(w().account.with_every_camera_and_video.to_string()) open=open>
                <Ask question=question keep=w().shared.keep_it act=w().shared.delete acting=w().account.deleting busy=erase.busy.into() error=erase.err on_keep=Callback::new(move |()| open.set(false)) on_act=act />
            </Fold>
        </li>
        <li class="set-legal">
            <a href="https://oldphonehomecam.com/privacy" target="_blank" rel="noopener">{w().account.privacy_policy}</a>
            <a href="https://oldphonehomecam.com/terms" target="_blank" rel="noopener">{w().account.terms}</a>
        </li>
    }
}
