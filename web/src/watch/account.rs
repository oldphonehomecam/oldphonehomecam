//! The account's rows in Settings: who it is, the password, the other devices, the space it uses,
//! and the person's own data.

use crate::words::{fill, w};

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::parts::Ask;
use super::prefs::Op;
use super::settings::{Fold, Switch};
use super::time::{gb, use_clock};
use super::{Connection, Ctx, focus_soon, reason};
use crate::util;

/// How much of a limit is used: words, and a bar.
fn meter(label: &'static str, used: u64, limit: u64) -> impl IntoView {
    let p = if limit == 0 { 0.0 } else { (used as f64 / limit as f64 * 100.0).clamp(0.0, 100.0) };
    let words = if limit == 0 { fill(w().account_used, &[("size", &gb(used))]) } else { fill(w().account_of, &[("size", &gb(used)), ("size2", &gb(limit))]) };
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
            {(a.storage_bytes > 0 || a.storage_used > 0).then(|| meter(w().account_space, a.storage_used, a.storage_bytes))}
            {(a.egress_bytes > 0 || a.egress_used > 0).then(|| meter(w().account_watched_from_outside_this_month, a.egress_used, a.egress_bytes))}
        }
    }
}

/// Who this is, the password, the other devices, and logging out.
#[component]
pub(super) fn AccountRows(conn: Connection) -> impl IntoView {
    let ctx = conn.ctx;
    // only a server that can change it says so
    let has_password = Memo::new(move |_| ctx.account.with(|a| a.has_password));
    let who = move || {
        let a = ctx.account.get();
        let email = if a.email.is_empty() { w().account_owner.into() } else { a.email.clone() };
        // no plans in the app
        let plan = (!util::in_app() && !a.plan.is_empty()).then(|| a.plan_title().to_string());
        view! { <li><div class="srow"><span class="text"><span class="title">{email}</span>{plan.map(|p| view! { <span class="sub">{p}</span> })}</span></div></li> }
    };
    view! {
        <ul class="set-list">
            {who}
            <Show when=move || has_password.get()>
                <PasswordRow />
                <OtherDevices />
            </Show>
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
        op.run(w().settings_change_failed, async move { util::fetch_method("PUT", "/api/me/clock", Some(&body)).await }, move |_| {
            ctx.account.update(|a| a.hour12 = Some(want));
            use_clock(want);
            ctx.frame.say(if want { w().account_12_hour_clock_on } else { w().account_12_hour_clock_off }, false);
            // what is kept for the next visit says so too
            ctx.refresh();
        });
    });
    let line = Signal::derive(move || if on.get() == Some(true) { w().account_times_show_as_2_05.to_string() } else { w().account_times_show_as_14_05.to_string() });
    view! {
        <Show when=move || on.with(Option::is_some)>
            <li>
                <Switch id="clock12" title=Signal::stored(w().account_12_hour_clock.to_string()) line=line on=Signal::derive(move || on.get() == Some(true)) off=op.busy set=set />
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
                    err.try_set(fill(w().account_couldnt_log_out_try_again, &[("value", &reason(&e))]));
                }
                busy.try_set(false);
            });
        });
    };
    view! {
        <button type="button" class="bare srow" disabled=busy aria-busy=move || busy.get().to_string() on:click=click>
            <span class="text">
                <span class="title">{move || if busy.get() { w().account_logging_out } else { w().account_log_out }}</span>
                <span class="sub">{move || if ctx.lan.get() { w().account_of_the_owners_things_on } else { w().account_of_this_device }}</span>
            </span>
        </button>
        <p class="field-error" role="alert">{err}</p>
    }
}

/// What a reply says of the other logins it ended (each login counts, not each device).
fn logged_out(body: &str) -> &'static str {
    let n = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v["logged_out"].as_u64());
    if n == Some(0) { w().account_no_other_device_was_logged } else { w().account_every_other_device_is_logged }
}

#[component]
fn PasswordRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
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
        let (current, next) = (now.get_untracked(), new.get_untracked());
        bad.set(None);
        if current.is_empty() {
            return fail("pw-now", w().account_type_the_password_you_use.into());
        }
        if next.chars().count() < 8 {
            return fail("pw-new", w().account_use_8_characters_or_more.into());
        }
        busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "current": current, "new": next }).to_string();
            let r = util::fetch_method("POST", "/api/me/password", Some(&body)).await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok((200, body)) => {
                    now.set(String::new());
                    new.set(String::new());
                    shown.set(false);
                    open.set(false);
                    done.set(fill(w().account_password_changed, &[("value", &logged_out(&body))]));
                    ctx.frame.say(w().account_password_changed_2, false);
                }
                Ok((401, why)) if why.starts_with("wrong password") => fail("pw-now", w().account_that_isnt_the_password_you.into()),
                Ok((_, why)) | Err(why) => fail("pw-new", fill(w().account_couldnt_change_it_try_again, &[("value", &reason(why.trim()))])),
            }
        });
    };
    let error = move |field: &'static str| move || bad.get().filter(|b| b.0 == field).map(|b| view! { <p class="field-error" role="alert" id=format!("{field}-err")>{b.1}</p> });
    let input = move |id: &'static str, label: &'static str, complete: &'static str, v: RwSignal<String>| {
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <input id=id type=move || if shown.get() { "text" } else { "password" } autocomplete=complete autocapitalize="none" spellcheck="false"
                    aria-describedby=format!("{id}-err") aria-invalid=move || bad.with(|b| b.as_ref().is_some_and(|b| b.0 == id)).to_string()
                    prop:value=move || v.get() on:input=move |e| v.set(event_target_value(&e)) />
                {error(id)}
            </div>
        }
    };
    let line = Signal::derive(move || if done.with(String::is_empty) { w().account_for_this_account_and_for.to_string() } else { done.get() });
    view! {
        <li><Fold title=Signal::stored(w().password.to_string()) line=line open=open>
            <form novalidate on:submit=submit>
                <input class="sr" type="text" name="username" autocomplete="username" value="owner" readonly tabindex="-1" aria-hidden="true" />
                {input("pw-now", w().account_password_now, "current-password", now)}
                {input("pw-new", w().account_new_password, "new-password", new)}
                <label class="check"><input type="checkbox" prop:checked=shown on:change=move |e| shown.set(event_target_checked(&e)) />{w().account_show_passwords}</label>
                <p class="hint">{w().account_every_other_device_is_logged_2}</p>
                <div class="actions">
                    <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { w().account_changing } else { w().account_change_password }}</button>
                </div>
            </form>
        </Fold></li>
    }
}

#[component]
fn OtherDevices() -> impl IntoView {
    let op = Op::new();
    let done = RwSignal::new(String::new());
    let click = move |_| {
        op.run(w().settings_logout_others_failed, util::fetch_method("POST", "/api/me/logout-others", None), move |body| done.set(logged_out(&body).to_string()));
    };
    view! {
        <li>
            <button type="button" class="bare srow" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=click>
                <span class="text">
                    <span class="title">{move || if op.busy.get() { w().account_logging_out } else { w().account_log_out_other_devices }}</span>
                    <span class="sub" role="status">{move || if done.with(String::is_empty) { w().account_phones_and_browsers_where_this.to_string() } else { done.get() }}</span>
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
        export.run(w().settings_download_failed, util::fetch_method("GET", "/api/me/export", None), |body| util::download_json("oldphonehomecam-account-export.json", &body));
    };
    let act = Callback::new(move |()| {
        erase.run(w().settings_delete_account_failed, util::fetch_method("DELETE", "/api/me", None), move |body| {
            let bill = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["billing_notice"].as_str().map(String::from));
            deleted.set(Some(bill.unwrap_or_else(|| w().account_your_homes_videos_and_account.into())));
            conn.signed_out(None);
        });
    });
    let question = Signal::derive(move || {
        let paid = ctx.account.with(|a| matches!(a.plan.as_str(), "basic" | "plus"));
        if paid && !util::in_app() { w().account_erase_with_plan } else { w().account_erase }.to_string()
    });
    view! {
        <li>
            <button type="button" class="bare srow" disabled=export.busy aria-busy=move || export.busy.get().to_string() on:click=download>
                <span class="text">
                    <span class="title">{move || if export.busy.get() { w().account_downloading } else { w().account_download_my_data }}</span>
                    <span class="sub">{w().account_your_account_plan_usage_and}</span>
                </span>
            </button>
            {export.error()}
        </li>
        <li>
            <Fold title=Signal::stored(w().account_delete_my_account.to_string()) line=Signal::stored(w().account_with_every_camera_and_video.to_string()) open=open>
                <Ask question=question keep=w().keep_it act=w().delete acting=w().account_deleting busy=erase.busy.into() error=erase.err on_keep=Callback::new(move |()| open.set(false)) on_act=act />
            </Fold>
        </li>
        <li class="set-legal">
            <a href="https://oldphonehomecam.com/privacy" target="_blank" rel="noopener">{w().account_privacy_policy}</a>
            <a href="https://oldphonehomecam.com/terms" target="_blank" rel="noopener">{w().account_terms}</a>
        </li>
    }
}
