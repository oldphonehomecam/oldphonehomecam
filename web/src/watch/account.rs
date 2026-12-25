//! The account's part of Settings: the plan and what it has used, the password, the other
//! devices, another home, and the person's own data.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::prefs::{Fold, Op, Zones};
use super::time::gb;
use super::{Connection, Ctx, focus_soon, reason};
use crate::util;

const fn plan_badge(plan: &str) -> (&'static str, &'static str) {
    match plan.as_bytes() {
        b"plus" => ("Plus", "badge ok"),
        b"basic" => ("Basic", "badge ok"),
        b"read_only" => ("Read-only", "badge warn"),
        _ => ("Free", "badge neutral"),
    }
}

/// How much of a limit is used.
fn meter(label: &'static str, used: u64, limit: u64) -> impl IntoView {
    let p = if limit == 0 { 0.0 } else { (used as f64 / limit as f64 * 100.0).clamp(0.0, 100.0) };
    let words = if limit == 0 { format!("{} used", gb(used)) } else { format!("{} of {}", gb(used), gb(limit)) };
    let class = if p >= 90.0 {
        "meter-fill danger"
    } else if p >= 75.0 {
        "meter-fill warn"
    } else {
        "meter-fill"
    };
    view! {
        <div class="meter-row">
            <div class="meter-head"><span class="meter-label">{label}</span><span class="hint">{words}</span></div>
            <div class="meter" role="progressbar" aria-label=label aria-valuenow=format!("{p:.0}") aria-valuemin="0" aria-valuemax="100">
                <div class=class style=format!("width: {p:.1}%")></div>
            </div>
        </div>
    }
}

/// Who this is, the plan, what it used, and the ways in.
#[component]
pub(super) fn AccountPart(conn: Connection) -> impl IntoView {
    let ctx = conn.ctx;
    // only a server that can change it says so
    let has_password = Memo::new(move |_| ctx.account.with(|a| a.has_password));
    let head = move || {
        let a = ctx.account.get();
        let (plan, badge) = plan_badge(&a.plan);
        let keeps = match (a.is_read_only(), a.retention_days) {
            (true, _) => "Saved cloud video stays for 30 days after the plan ends.".into(),
            (_, 0) => "No cloud video on this plan.".into(),
            (_, d) => format!("Cloud video is kept for up to {d} days."),
        };
        let email = if a.email.is_empty() { "Owner".into() } else { a.email.clone() };
        view! {
            <p class="acc-email"><strong>{email}</strong><span class=badge>{plan}</span></p>
            <p class="hint">{keeps}</p>
            {meter("Cloud storage", a.storage_used, a.storage_bytes)}
            {meter("Watched this month", a.egress_used, a.egress_bytes)}
        }
    };
    view! {
        <section class="set-part">
            <h2>"Account"</h2>
            <div class="panel">{head}</div>
            <Show when=move || has_password.get()>
                <PasswordRow />
                <OtherDevices />
            </Show>
            <LogOut conn=conn />
        </section>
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
                    err.try_set(format!("⚠ Couldn't log out: {}. Try again.", reason(&e)));
                }
                busy.try_set(false);
            });
        });
    };
    view! {
        <div class="set-row">
            <span class="text">
                <span class="title">"This device"</span>
                <span class="sub">{move || if ctx.lan.get() { "Logged in as the owner." } else { "Stays logged in for 30 days." }}</span>
                <span class="field-error" role="alert">{err}</span>
            </span>
            <button type="button" class="secondary" disabled=busy aria-busy=move || busy.get().to_string() on:click=click>
                {move || if busy.get() { "Logging out…" } else { "Log out" }}
            </button>
        </div>
    }
}

/// What a reply says of the other logins it ended (each login counts, not each device).
fn logged_out(body: &str) -> &'static str {
    let n = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v["logged_out"].as_u64());
    if n == Some(0) { "No other device was logged in." } else { "Every other device is logged out now." }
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
            return fail("pw-now", "⚠ Type the password you use now.".into());
        }
        if next.chars().count() < 8 {
            return fail("pw-new", "⚠ Use 8 characters or more.".into());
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
                    done.set(format!("✓ Password changed. {}", logged_out(&body)));
                    ctx.frame.say("Password changed.", false);
                }
                Ok((401, why)) if why.starts_with("wrong password") => fail("pw-now", "⚠ That isn't the password you use now.".into()),
                Ok((_, why)) | Err(why) => fail("pw-new", format!("⚠ Couldn't change it: {}. Try again.", reason(why.trim()))),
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
    let line = Signal::derive(move || if done.with(String::is_empty) { "For this account, and for the owner on the home Wi-Fi.".to_string() } else { done.get() });
    view! {
        <Fold title="Password" line=line open=open>
            <form novalidate on:submit=submit>
                <input class="sr" type="text" name="username" autocomplete="username" value="owner" readonly tabindex="-1" aria-hidden="true" />
                {input("pw-now", "Password now", "current-password", now)}
                {input("pw-new", "New password", "new-password", new)}
                <label class="check"><input type="checkbox" prop:checked=shown on:change=move |e| shown.set(event_target_checked(&e)) />"Show passwords"</label>
                <p class="hint">"Every other device is logged out. Cameras keep recording."</p>
                <div class="actions">
                    <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { "Changing…" } else { "Change password" }}</button>
                    <button type="button" class="quiet" on:click=move |_| open.set(false)>"Cancel"</button>
                </div>
            </form>
        </Fold>
    }
}

#[component]
fn OtherDevices() -> impl IntoView {
    let op = Op::new();
    let done = RwSignal::new(String::new());
    let click = move |_| {
        op.run("log them out", util::fetch_method("POST", "/api/me/logout-others", None), move |body| done.set(format!("✓ {}", logged_out(&body))));
    };
    view! {
        <div class="set-row">
            <span class="text">
                <span class="title">"Other devices"</span>
                <span class="sub" role="status">{move || if done.with(String::is_empty) { "Phones and browsers where this account is open. Cameras keep recording.".to_string() } else { done.get() }}</span>
                {op.error()}
            </span>
            <button type="button" class="secondary" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=click>
                {move || if op.busy.get() { "Logging out…" } else { "Log out others" }}
            </button>
        </div>
    }
}

/// "Add another home" (`first`: there is none yet, so its form is open).
#[component]
pub(super) fn AddHome(first: bool, on_created: Callback<(String, String)>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (name, tz) = (RwSignal::new(String::new()), RwSignal::new(util::browser_tz()));
    let op = Op::new();
    let allowed = Memo::new(move |_| ctx.account.with(|a| a.cloud_enabled) && !ctx.is_read_only());
    let open = RwSignal::new(first && allowed.get_untracked());
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            op.err.set("⚠ Type a name for the home.".into());
            return focus_soon("#add-home-name");
        }
        let body = serde_json::json!({ "name": n, "tz": tz.get_untracked(), "mode": "hosted" }).to_string();
        op.run("create the home", async move { util::fetch_method("POST", "/api/homes", Some(&body)).await }, move |body| {
            let id = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["id"].as_str().map(String::from)).unwrap_or_default();
            name.set(String::new());
            open.set(false);
            on_created.run((id, n));
        });
    };
    let title = if first { "Add a home" } else { "Add another home" };
    view! {
        <Fold title=title line="With its own cameras, videos and daily recap." verb="Add" open=open>
            <form novalidate on:submit=submit>
                {move || (!allowed.get()).then(|| view! {
                    <p class="hint">{util::or_in_app("Your plan doesn't include cloud homes.", "This account can't create cloud homes.")}</p>
                })}
                <fieldset class="all" disabled=move || !allowed.get() || op.busy.get()>
                    <div class="field">
                        <label for="add-home-name">"Home name"</label>
                        <input id="add-home-name" type="text" maxlength="64" placeholder="e.g. Apartment, Office, Cabin"
                            prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) />
                    </div>
                    <Zones id="add-home-tz" value=tz />
                    {op.error()}
                    <div class="actions">
                        <button type="submit" aria-busy=move || op.busy.get().to_string()>{move || if op.busy.get() { "Creating…" } else { "Create home" }}</button>
                    </div>
                </fieldset>
            </form>
        </Fold>
    }
}

/// A copy of the person's data, the policies, and deleting it all.
#[component]
pub(super) fn DataPart(conn: Connection, deleted: RwSignal<Option<String>>) -> impl IntoView {
    let (export, erase) = (Op::new(), Op::new());
    let open = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    let sure = Memo::new(move |_| typed.with(|t| t.trim() == "DELETE"));
    let download = move |_| {
        export.run("download it", util::fetch_method("GET", "/api/me/export", None), |body| util::download_json("oldphonehomecam-account-export.json", &body));
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if !sure.get_untracked() {
            return;
        }
        erase.run("delete the account", util::fetch_method("DELETE", "/api/me", None), move |body| {
            let bill = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["billing_notice"].as_str().map(String::from));
            deleted.set(Some(bill.unwrap_or_else(|| "Your homes, recordings and account details are gone.".into())));
            conn.signed_out(None);
        });
    };
    view! {
        <section class="set-part">
            <h2>"Your data"</h2>
            <div class="set-row">
                <span class="text">
                    <span class="title">"Download my data"</span>
                    <span class="sub">"Your account, plan, usage and homes, as one file. Videos are downloaded from each camera."</span>
                    {export.error()}
                </span>
                <button type="button" class="secondary" disabled=export.busy aria-busy=move || export.busy.get().to_string() on:click=download>
                    {move || if export.busy.get() { "Downloading…" } else { "Download" }}
                </button>
            </div>
            <Fold title="Delete my account" line="With every home and recording in it." verb="Delete" open=open>
                <form novalidate on:submit=submit>
                    <p><strong>"Delete the account, all its homes and all their recordings? It can't be undone."</strong></p>
                    <div class="field">
                        <label for="erase-word">"Type DELETE to confirm"</label>
                        <input id="erase-word" type="text" autocomplete="off" autocapitalize="characters" prop:value=move || typed.get() on:input=move |e| typed.set(event_target_value(&e)) />
                    </div>
                    {erase.error()}
                    <div class="actions">
                        <button type="submit" class="danger" disabled=move || !sure.get() || erase.busy.get() aria-busy=move || erase.busy.get().to_string()>
                            {move || if erase.busy.get() { "Deleting…" } else { "Delete account" }}
                        </button>
                        <button type="button" class="quiet" on:click=move |_| { typed.set(String::new()); open.set(false); }>"Cancel"</button>
                    </div>
                </form>
            </Fold>
            <p class="hint set-legal">
                <a href="https://oldphonehomecam.com/privacy" target="_blank" rel="noopener">"Privacy policy"</a>
                <a href="https://oldphonehomecam.com/terms" target="_blank" rel="noopener">"Terms"</a>
            </p>
        </section>
    }
}
