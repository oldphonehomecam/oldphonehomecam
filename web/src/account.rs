//! Cloud account & home management page (`/account`): plan/usage meters, full home lifecycle
//! (create, rename, rotate agent token, delete), GDPR/LGPD JSON export, and self-service erasure.
//! Hidden on local LAN agent pages (guest mode).

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

use crate::start::set_title;
use crate::watch::Session;
use crate::{Frame, cache, net, util};

#[derive(Deserialize, Clone, Debug, Default, PartialEq, Eq)]
struct PlanLimits {
    storage_bytes: u64,
    egress_bytes: u64,
    retention_days: u32,
    cloud_enabled: bool,
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq, Eq)]
struct Usage {
    storage_bytes: u64,
    egress_bytes: u64,
    egress_month: String,
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq, Eq)]
struct MeInfo {
    #[serde(default)]
    authenticated: bool,
    #[serde(default)]
    owner: bool,
    #[serde(default)]
    lan: bool,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    plan: Option<String>,
    #[serde(default)]
    limits: Option<PlanLimits>,
    #[serde(default)]
    usage: Option<Usage>,
}

impl MeInfo {
    /// Logged in on the server (never on a home computer's own page).
    const fn signed_in(&self) -> bool {
        !self.lan && (self.authenticated || self.owner)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct HomeRow {
    id: String,
    name: String,
    tz: String,
    mode: String,
    #[serde(default)]
    agent_online: bool,
    /// where its daily recap is emailed; none when the server sends none
    #[serde(default)]
    recap_email: Option<String>,
    #[serde(default)]
    recap_email_on: bool,
}

#[derive(Clone, Debug)]
struct TokenNotice {
    site_id: String,
    site_name: String,
    agent_token: String,
    rotated: bool,
}

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct QrPair {
    pub(crate) site: String,
    pub(crate) site_name: String,
    #[serde(default)]
    pub(crate) expires_at: u64,
    pub(crate) qr_size: usize,
    pub(crate) qr_rows: Vec<String>,
}

pub(crate) fn qr_path(rows: &[String]) -> String {
    use std::fmt::Write as _;
    let mut d = String::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch == b'1' {
                let _ = write!(d, "M{x},{y}h1v1h-1z");
            }
        }
    }
    d
}

pub(crate) fn qr_panel(qr: QrPair, on_refresh: Callback<String>, on_dismiss: Callback<()>) -> impl IntoView {
    let size = qr.qr_size;
    let vb = format!("-4 -4 {} {}", size + 8, size + 8);
    let path = qr_path(&qr.qr_rows);
    let site_for_refresh = qr.site.clone();
    view! {
        <div class="panel qr-box">
            <div class="home-head">
                <div>
                    <strong>"Pair a phone to " {qr.site_name}</strong>
                    <p class="hint">"Open Old Phone Home Cam on the Android phone and tap Scan QR code."</p>
                </div>
                <button type="button" class="quiet small" on:click=move |_| on_dismiss.run(())>"Dismiss"</button>
            </div>
            <div class="qr-wrap">
                <svg class="qr-svg" viewBox=vb role="img" aria-label="Phone pairing QR code">
                    <rect x="-4" y="-4" width=size + 8 height=size + 8 fill="#ffffff" />
                    <path d=path fill="#000000" />
                </svg>
            </div>
            <div class="actions">
                <button type="button" class="secondary small-btn" on:click=move |_| on_refresh.run(site_for_refresh.clone())>"Generate new QR"</button>
                <span class="hint">"Single-use · valid for 5 minutes · no password typed on the phone"</span>
            </div>
        </div>
    }
}

fn fmt_bytes(b: u64) -> String {
    const GIB: f64 = 1_073_741_824.0;
    const MIB: f64 = 1_048_576.0;
    if b >= 1 << 30 {
        format!("{:.2} GiB", b as f64 / GIB)
    } else if b >= 1 << 20 {
        format!("{:.1} MiB", b as f64 / MIB)
    } else if b >= 1024 {
        format!("{} KiB", b / 1024)
    } else {
        format!("{b} B")
    }
}

fn plan_label(plan: Option<&str>) -> (&'static str, &'static str) {
    match plan.unwrap_or("free") {
        "plus" => ("Plus", "badge ok"),
        "basic" => ("Basic", "badge ok"),
        "read_only" => ("Read-only grace", "badge warn"),
        _ => ("Free", "badge neutral"),
    }
}

fn pct(used: u64, limit: u64) -> f64 {
    if limit == 0 { 0.0 } else { ((used as f64 / limit as f64) * 100.0).clamp(0.0, 100.0) }
}

fn origin() -> String {
    util::window().location().origin().unwrap_or_else(|_| "https://api.oldphonehomecam.com".into())
}

fn usage_bar(label: &'static str, sub: String, used: u64, limit: u64) -> impl IntoView {
    let p = pct(used, limit);
    let summary = if limit == 0 { format!("{} used · no cloud quota on this plan", fmt_bytes(used)) } else { format!("{} / {} ({:.0}%)", fmt_bytes(used), fmt_bytes(limit), p) };
    let bar_class = if p >= 90.0 {
        "meter-fill danger"
    } else if p >= 75.0 {
        "meter-fill warn"
    } else {
        "meter-fill"
    };
    view! {
        <div class="meter-row">
            <div class="meter-head">
                <span class="meter-label">{label}{(!sub.is_empty()).then(|| view! { <span class="hint">" · " {sub}</span> })}</span>
                <span class="hint">{summary}</span>
            </div>
            <div class="meter" role="progressbar" aria-valuenow=format!("{p:.0}") aria-valuemin="0" aria-valuemax="100">
                <div class=bar_class style=format!("width: {p:.1}%")></div>
            </div>
        </div>
    }
}

fn token_banner(tok: &TokenNotice, dismiss: Callback<()>) -> impl IntoView + use<> {
    let snippet = format!("SERVER_URL={}\nSITE={}\nAGENT_TOKEN={}", origin(), tok.site_id, tok.agent_token);
    let snippet_copy = snippet.clone();
    let copied = RwSignal::new(false);
    let rotated = tok.rotated;
    let cam_href = format!("/camera?site={}", tok.site_id);
    let heading = if tok.rotated { format!("New agent token for {}", tok.site_name) } else { format!("Home \"{}\" created", tok.site_name) };
    view! {
        <div class="panel token-box">
            <div class="home-head">
                <strong>{heading}</strong>
                <button type="button" class="quiet small" on:click=move |_| dismiss.run(())>"Dismiss"</button>
            </div>
            {(!rotated).then(|| view! {
                <p class="hint">"You can pair a phone or browser camera right away — no home computer needed."</p>
                <div class="actions">
                    <a class="button" href=cam_href>"Use this device as a camera"</a>
                </div>
            })}
            <details open=rotated class="agent-fold">
                <summary>"Optional: Link a home computer (agent)"</summary>
                <p class="hint">"Shown once — paste into ~/.config/homecam/agent.env on your home Linux machine:"</p>
                <pre class="code-box">{snippet}</pre>
                <div class="actions">
                    <button type="button" class="secondary small" on:click=move |_| {
                        util::copy_text(&snippet_copy);
                        copied.set(true);
                    }>{move || if copied.get() { "Copied" } else { "Copy agent.env" }}</button>
                </div>
            </details>
        </div>
    }
}

fn account_login(reload: Callback<()>) -> impl IntoView {
    let pw = RwSignal::new(String::new());
    let code = RwSignal::new(String::new());
    let code_step = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let err = RwSignal::new(Option::<String>::None);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let p = pw.get_untracked();
        if p.is_empty() {
            err.set(Some("⚠ Type the owner password.".into()));
            return;
        }
        let c = code.get_untracked();
        busy.set(true);
        err.set(None);
        spawn_local(async move {
            let body = serde_json::json!({ "password": p, "code": c }).to_string();
            match util::fetch_status("/api/login", Some(&body)).await {
                Ok((200, _)) => reload.run(()),
                Ok((401, why)) if why.trim() == "code needed" => {
                    code_step.set(true);
                    err.set(Some("Enter the 6-digit code from your authenticator app.".into()));
                }
                Ok((401 | 429, why)) => err.set(Some(format!("⚠ {}", why.trim()))),
                Ok((status, why)) => err.set(Some(format!("⚠ Login failed ({status}): {why}"))),
                Err(e) => err.set(Some(format!("⚠ Couldn't reach the server: {e}"))),
            }
            busy.set(false);
        });
    };
    view! {
        <div class="empty">
            <h2>"Log in to manage your account"</h2>
            <form novalidate on:submit=submit>
                <div class="field">
                    <label for="acc-login-pw">"Owner password"</label>
                    <input id="acc-login-pw" type="password" autocomplete="current-password"
                        prop:value=move || pw.get() on:input=move |e| pw.set(event_target_value(&e)) />
                </div>
                <Show when=move || code_step.get()>
                    <div class="field">
                        <label for="acc-login-code">"Authenticator code"</label>
                        <input id="acc-login-code" type="text" inputmode="numeric" autocomplete="one-time-code" maxlength="6"
                            prop:value=move || code.get() on:input=move |e| code.set(event_target_value(&e)) />
                    </div>
                </Show>
                <p class="field-error" role="alert">{move || err.get()}</p>
                <div class="actions">
                    <button type="submit" disabled=move || busy.get()>
                        {move || if busy.get() { "Logging in…" } else { "Log in" }}
                    </button>
                </div>
            </form>
        </div>
    }
}

#[component]
fn HomeCard(home: HomeRow, cloud_enabled: bool, on_changed: Callback<()>, on_token: Callback<TokenNotice>, on_pair_qr: Callback<String>, on_err: Callback<String>) -> impl IntoView {
    let editing = RwSignal::new(false);
    let confirming_delete = RwSignal::new(false);
    let confirming_rotate = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let edit_name = RwSignal::new(home.name.clone());
    let edit_tz = RwSignal::new(home.tz.clone());

    let id_rename = home.id.clone();
    let save_rename = Callback::new(move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let name = edit_name.get_untracked().trim().to_string();
        let tz = edit_tz.get_untracked().trim().to_string();
        if name.is_empty() {
            on_err.run("Home name cannot be empty.".into());
            return;
        }
        let id = id_rename.clone();
        busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "name": name, "tz": tz }).to_string();
            match util::fetch_method("PATCH", &format!("/api/homes/{id}"), Some(&body)).await {
                Ok((200, _)) => {
                    editing.set(false);
                    on_changed.run(());
                }
                Ok((_, why)) => on_err.run(format!("Couldn't rename home: {why}")),
                Err(e) => on_err.run(format!("Couldn't reach server: {e}")),
            }
            busy.set(false);
        });
    });

    let id_rot = home.id.clone();
    let name_rot = home.name.clone();
    let do_rotate = Callback::new(move |()| {
        let id = id_rot.clone();
        let name = name_rot.clone();
        busy.set(true);
        spawn_local(async move {
            match util::fetch_method("POST", &format!("/api/homes/{id}/token"), None).await {
                Ok((200, body)) => {
                    confirming_rotate.set(false);
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body)
                        && let Some(tok) = v["agent_token"].as_str()
                    {
                        on_token.run(TokenNotice { site_id: id, site_name: name, agent_token: tok.to_string(), rotated: true });
                    }
                }
                Ok((_, why)) => on_err.run(format!("Couldn't rotate token: {why}")),
                Err(e) => on_err.run(format!("Couldn't reach server: {e}")),
            }
            busy.set(false);
        });
    });

    let id_del = home.id.clone();
    let do_delete = Callback::new(move |()| {
        let id = id_del.clone();
        busy.set(true);
        spawn_local(async move {
            match util::fetch_method("DELETE", &format!("/api/homes/{id}"), None).await {
                Ok((200, _)) => on_changed.run(()),
                Ok((_, why)) => on_err.run(format!("Couldn't delete home: {why}")),
                Err(e) => on_err.run(format!("Couldn't reach server: {e}")),
            }
            busy.set(false);
        });
    });

    // the daily recap by email: the words follow the switch once the server took it
    let recap_on = RwSignal::new(home.recap_email_on);
    let id_recap = StoredValue::new(home.id.clone());
    let switch_recap = move |_| {
        let on = !recap_on.get_untracked();
        busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "on": on }).to_string();
            match util::fetch_method("PUT", &format!("/api/homes/{}/recap-email", id_recap.get_value()), Some(&body)).await {
                Ok((200, _)) => recap_on.set(on),
                Ok((_, why)) => on_err.run(format!("Couldn't change the daily recap: {why}")),
                Err(e) => on_err.run(format!("Couldn't reach server: {e}")),
            }
            busy.set(false);
        });
    };

    let id_qr = home.id.clone();
    let dot_class = if home.agent_online { "dot ok" } else { "dot" };
    let watch_href = format!("/watch?site={}", home.id);
    let cam_href = format!("/camera?site={}", home.id);
    let status_label = if home.agent_online { "Online" } else { "Offline" };

    view! {
        <li class="home-card">
            <div class="home-head">
                <div class="home-title">
                    <i class=dot_class aria-hidden="true"></i>
                    <div>
                        <strong>{home.name}</strong>
                        <p class="hint"><code>{home.id}</code>" · " {home.tz} " · " {status_label}</p>
                    </div>
                </div>
                <div class="home-links">
                    <a class="button secondary small-btn" href=watch_href>"Watch"</a>
                    <a class="button secondary small-btn" href=cam_href>"Browser camera"</a>
                    {cloud_enabled.then(move || {
                        let id = id_qr.clone();
                        view! {
                            <button type="button" class="small-btn" on:click=move |_| on_pair_qr.run(id.clone())>"Pair phone (QR)"</button>
                        }
                    })}
                </div>
            </div>

            {home.recap_email.map(|to| view! {
                <div class="recap-mail">
                    <p class="hint">
                        {move || if recap_on.get() { format!("Daily recap by email: on. Sent to {to} at 8:00.") } else { "Daily recap by email: off.".to_string() }}
                    </p>
                    <button type="button" class="quiet small" disabled=move || busy.get() on:click=switch_recap>
                        {move || if recap_on.get() { "Turn off daily recap" } else { "Turn on daily recap" }}
                    </button>
                </div>
            })}

            <div class="actions home-ops">
                <button type="button" class="quiet small" disabled=move || busy.get() on:click=move |_| {
                    confirming_delete.set(false);
                    confirming_rotate.set(false);
                    editing.update(|v| *v = !*v);
                }>{move || if editing.get() { "Cancel rename" } else { "Rename" }}</button>
                {cloud_enabled.then(|| view! {
                    <button type="button" class="quiet small" disabled=move || busy.get() on:click=move |_| {
                        editing.set(false);
                        confirming_delete.set(false);
                        confirming_rotate.update(|v| *v = !*v);
                    }>"Rotate agent token"</button>
                })}
                <button type="button" class="small danger" disabled=move || busy.get() on:click=move |_| {
                    editing.set(false);
                    confirming_rotate.set(false);
                    confirming_delete.update(|v| *v = !*v);
                }>"Delete"</button>
            </div>

            <Show when=move || editing.get()>
                <form class="inline-panel" on:submit=move |e| save_rename.run(e)>
                    <div class="field">
                        <label>"Home name"</label>
                        <input type="text" maxlength="80" prop:value=move || edit_name.get() on:input=move |e| edit_name.set(event_target_value(&e)) />
                    </div>
                    <div class="field">
                        <label>"Time zone"</label>
                        <input type="text" prop:value=move || edit_tz.get() on:input=move |e| edit_tz.set(event_target_value(&e)) />
                    </div>
                    <div class="actions">
                        <button type="submit" disabled=move || busy.get()>"Save"</button>
                        <button type="button" class="secondary" on:click=move |_| editing.set(false)>"Cancel"</button>
                    </div>
                </form>
            </Show>

            <Show when=move || confirming_rotate.get()>
                <div class="inline-panel">
                    <p class="hint">"Generating a new agent token immediately disconnects any home computer using the old token."</p>
                    <div class="actions">
                        <button type="button" disabled=move || busy.get() on:click=move |_| do_rotate.run(())>"Generate new token"</button>
                        <button type="button" class="secondary" on:click=move |_| confirming_rotate.set(false)>"Cancel"</button>
                    </div>
                </div>
            </Show>

            <Show when=move || confirming_delete.get()>
                <div class="inline-panel danger-panel">
                    <p><strong>"Delete this home and all its recordings?"</strong></p>
                    <p class="hint">"This permanently erases its clips from cloud storage and cannot be undone."</p>
                    <div class="actions">
                        <button type="button" class="danger" disabled=move || busy.get() on:click=move |_| do_delete.run(())>"Yes, delete home"</button>
                        <button type="button" class="secondary" on:click=move |_| confirming_delete.set(false)>"Cancel"</button>
                    </div>
                </div>
            </Show>
        </li>
    }
}

#[component]
fn AddHomeForm(cloud_enabled: bool, on_created: Callback<TokenNotice>, on_err: Callback<String>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let tz = RwSignal::new(util::browser_tz());
    let busy = RwSignal::new(false);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let n = name.get_untracked().trim().to_string();
        let z = tz.get_untracked().trim().to_string();
        if n.is_empty() {
            on_err.run("Type a name for your home.".into());
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "name": n, "tz": if z.is_empty() { "UTC" } else { &z }, "mode": "hosted" }).to_string();
            match util::fetch_method("POST", "/api/homes", Some(&body)).await {
                Ok((201, resp)) => {
                    name.set(String::new());
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&resp) {
                        on_created.run(TokenNotice {
                            site_id: v["id"].as_str().unwrap_or_default().to_string(),
                            site_name: v["name"].as_str().unwrap_or(&n).to_string(),
                            agent_token: v["agent_token"].as_str().unwrap_or_default().to_string(),
                            rotated: false,
                        });
                    }
                }
                Ok((_, why)) => on_err.run(format!("Couldn't create home: {why}")),
                Err(e) => on_err.run(format!("Couldn't reach server: {e}")),
            }
            busy.set(false);
        });
    };
    view! {
        <form class="panel add-home" on:submit=submit>
            <h3>"Add a home"</h3>
            {(!cloud_enabled).then(|| view! {
                <p class="hint">{util::or_in_app("Upgrade your plan to Basic or Plus to create cloud homes.", "This account can't create cloud homes.")}</p>
            })}
            <div class="field">
                <label for="new-home-name">"Home name"</label>
                <input id="new-home-name" type="text" maxlength="80" placeholder="e.g. Apartment, Office, Cabin"
                    disabled=!cloud_enabled prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) />
            </div>
            <div class="field">
                <label for="new-home-tz">"Time zone"</label>
                <input id="new-home-tz" type="text" disabled=!cloud_enabled
                    prop:value=move || tz.get() on:input=move |e| tz.set(event_target_value(&e)) />
            </div>
            <div class="actions">
                <button type="submit" disabled=move || !cloud_enabled || busy.get()>
                    {move || if busy.get() { "Creating…" } else { "Create home" }}
                </button>
            </div>
        </form>
    }
}

#[component]
fn PrivacySection(on_deleted: Callback<Option<String>>, on_err: Callback<String>) -> impl IntoView {
    let show_delete = RwSignal::new(false);
    let confirm_text = RwSignal::new(String::new());
    let busy_export = RwSignal::new(false);
    let busy_delete = RwSignal::new(false);

    let do_export = move |_| {
        busy_export.set(true);
        spawn_local(async move {
            match util::fetch_method("GET", "/api/me/export", None).await {
                Ok((200, body)) => util::download_json("oldphonehomecam-account-export.json", &body),
                Ok((_, why)) => on_err.run(format!("Export failed: {why}")),
                Err(e) => on_err.run(format!("Couldn't reach server: {e}")),
            }
            busy_export.set(false);
        });
    };

    let do_delete = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if confirm_text.get_untracked().trim() != "DELETE" || busy_delete.get_untracked() {
            return;
        }
        busy_delete.set(true);
        spawn_local(async move {
            match util::fetch_method("DELETE", "/api/me", None).await {
                Ok((200, body)) => {
                    let notice = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["billing_notice"].as_str().map(ToString::to_string));
                    on_deleted.run(notice);
                }
                Ok((_, why)) => on_err.run(format!("Couldn't delete account: {why}")),
                Err(e) => on_err.run(format!("Couldn't reach server: {e}")),
            }
            busy_delete.set(false);
        });
    };

    view! {
        <section class="acc-section">
            <h2>"Privacy & data"</h2>
            <div class="panel">
                <p class="hint">"Download a portable JSON copy of your account, plan, usage, and homes, or permanently erase your account and all cloud footage."</p>
                <div class="actions">
                    <button type="button" class="secondary" disabled=move || busy_export.get() on:click=do_export>
                        {move || if busy_export.get() { "Downloading…" } else { "Download my data (JSON)" }}
                    </button>
                    <button type="button" class="danger-secondary" on:click=move |_| show_delete.update(|v| *v = !*v)>
                        {move || if show_delete.get() { "Cancel" } else { "Delete my account" }}
                    </button>
                </div>
                <Show when=move || show_delete.get()>
                    <form class="inline-panel danger-panel" on:submit=do_delete>
                        <p><strong>"Permanently delete your account?"</strong></p>
                        <p class="hint">"This erases all homes, recordings in cloud storage, sessions, and account metadata immediately. Type DELETE to confirm."</p>
                        <div class="field">
                            <input type="text" placeholder="Type DELETE" autocomplete="off"
                                prop:value=move || confirm_text.get() on:input=move |e| confirm_text.set(event_target_value(&e)) />
                        </div>
                        <div class="actions">
                            <button type="submit" class="danger" disabled=move || confirm_text.get().trim() != "DELETE" || busy_delete.get()>
                                {move || if busy_delete.get() { "Deleting…" } else { "Permanently delete account" }}
                            </button>
                        </div>
                    </form>
                </Show>
            </div>
        </section>
    }
}

#[allow(clippy::too_many_lines, reason = "account page: signals, loading states and layout in one place")]
#[component]
pub fn AccountPage() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let session = expect_context::<Session>();
    // what this browser saw last time shows while it's read again
    let me = RwSignal::new(cache::get::<MeInfo>("me").map(|m| m.1));
    let homes = RwSignal::new(cache::get::<Vec<HomeRow>>("homes").map_or_default(|h| h.1));
    let loading = RwSignal::new(me.with_untracked(Option::is_none));
    let err = RwSignal::new(Option::<String>::None);
    let token_notice = RwSignal::new(Option::<TokenNotice>::None);
    let qr_notice = RwSignal::new(Option::<QrPair>::None);
    let deleted_notice = RwSignal::new(Option::<String>::None);
    let logging_out = RwSignal::new(false);

    Effect::new(move |_| set_title("Account · Old Phone Home Cam"));

    let reload = Callback::new(move |()| {
        err.set(None);
        spawn_local(async move {
            let known = me.with_untracked(|m| m.as_ref().is_some_and(MeInfo::signed_in));
            // both at once for one who was logged in: most likely still is
            let ask_homes = || util::fetch_method("GET", "/api/homes", None);
            let (got, early) = if known {
                let (m, h) = futures::future::join(net::me(), ask_homes()).await;
                (m, Some(h))
            } else {
                (net::me().await, None)
            };
            let raw = match got {
                Ok(v) => v,
                Err(e) => {
                    err.try_set(Some(format!("Couldn't reach server: {e}")));
                    loading.try_set(false);
                    return;
                }
            };
            let info: MeInfo = serde_json::from_value(raw.clone()).unwrap_or_default();
            frame.cloud_signed_in.set(info.signed_in());
            if info.signed_in() {
                cache::put("me", &raw);
                let rows = match early {
                    Some(h) => h,
                    None => ask_homes().await,
                };
                match rows {
                    Ok((200, body)) => {
                        let rows: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                        cache::put("homes", &rows);
                        let rows: Vec<HomeRow> = serde_json::from_value(rows).unwrap_or_default();
                        // the same as shown stays: a rename being typed isn't lost
                        if homes.try_with_untracked(|h| *h != rows) == Some(true) {
                            homes.set(rows);
                        }
                    }
                    Ok((_, why)) => _ = err.try_set(Some(format!("Couldn't load homes: {why}"))),
                    Err(e) => _ = err.try_set(Some(format!("Couldn't reach server: {e}"))),
                }
            } else {
                if !info.lan {
                    session.signed_out();
                }
                homes.try_set(vec![]);
            }
            if me.try_with_untracked(|m| m.as_ref() != Some(&info)) == Some(true) {
                me.set(Some(info));
            }
            loading.try_set(false);
        });
    });
    reload.run(());

    let do_logout = move |_| {
        logging_out.set(true);
        spawn_local(async move {
            let _ = util::fetch_status("/api/logout", Some("{}")).await;
            token_notice.set(None);
            logging_out.set(false);
            reload.run(());
        });
    };

    let on_err = Callback::new(move |e: String| err.set(Some(e)));
    let on_pair_qr = Callback::new(move |site_id: String| {
        err.set(None);
        spawn_local(async move {
            match util::fetch_method("POST", &format!("/api/homes/{site_id}/pair"), None).await {
                Ok((200, body)) => match serde_json::from_str::<QrPair>(&body) {
                    Ok(q) => qr_notice.set(Some(q)),
                    Err(e) => err.set(Some(format!("Bad QR response: {e}"))),
                },
                Ok((_, why)) => err.set(Some(format!("Couldn't create pairing QR: {why}"))),
                Err(e) => err.set(Some(format!("Couldn't reach server: {e}"))),
            }
        });
    });
    let on_token = Callback::new(move |t: TokenNotice| {
        token_notice.set(Some(t));
        reload.run(());
    });
    let on_deleted = Callback::new(move |notice: Option<String>| {
        deleted_notice.set(Some(notice.unwrap_or_else(|| "Your account and all cloud footage have been permanently deleted.".into())));
        token_notice.set(None);
        reload.run(());
    });

    view! {
        <div class="acc-page">
            <h1>"Account & homes"</h1>
            {move || deleted_notice.get().map(|n| view! { <div class="panel"><p><strong>{n}</strong></p></div> })}
            {move || err.get().map(|e| view! { <p class="field-error" role="alert">{e}</p> })}
            {move || {
                if loading.get() {
                    return view! {
                        <div class="acc-wait" role="status" aria-label="Loading account…">
                            <div class="sk"></div>
                            <div class="sk"></div>
                        </div>
                    }.into_any();
                }
                let Some(info) = me.get() else { return ().into_any() };
                if info.lan {
                    return view! {
                        <div class="empty">
                            <h2>"Local home Wi-Fi mode"</h2>
                            <p>"You're on your home computer's local page — no cloud account is needed here."</p>
                            <div class="actions"><a class="button" href="/">"Back to home"</a></div>
                        </div>
                    }.into_any();
                }
                if !info.authenticated && !info.owner {
                    return account_login(reload).into_any();
                }
                let (plan_name, badge_cls) = plan_label(info.plan.as_deref());
                let lim = info.limits.clone().unwrap_or_default();
                let usage = info.usage.clone().unwrap_or_default();
                let retention = match (info.plan.as_deref(), lim.retention_days) {
                    (Some("read_only"), _) => "Paused during 30-day grace window".to_string(),
                    (_, 0) => "None (no cloud storage)".to_string(),
                    (_, d) => format!("{d} days"),
                };
                let email = info.email.clone().unwrap_or_else(|| "Owner".into());
                view! {
                    <section class="acc-section">
                        <div class="panel">
                            <div class="home-head">
                                <div>
                                    <p class="acc-email"><strong>{email}</strong> " " <span class=badge_cls>{plan_name}</span></p>
                                    <p class="hint">"Video retention: " {retention}</p>
                                </div>
                                <button type="button" class="secondary small-btn" disabled=move || logging_out.get() on:click=do_logout>
                                    {move || if logging_out.get() { "Logging out…" } else { "Log out" }}
                                </button>
                            </div>
                            {usage_bar("Cloud storage", String::new(), usage.storage_bytes, lim.storage_bytes)}
                            {usage_bar("Monthly streaming & downloads", usage.egress_month, usage.egress_bytes, lim.egress_bytes)}
                        </div>
                    </section>

                    {move || token_notice.get().map(|t| token_banner(&t, Callback::new(move |()| token_notice.set(None))))}
                    {move || qr_notice.get().map(|q| qr_panel(q, on_pair_qr, Callback::new(move |()| qr_notice.set(None))))}

                    <section class="acc-section">
                        <h2>"Your homes"</h2>
                        {move || {
                            let list = homes.get();
                            if list.is_empty() {
                                view! { <p class="hint">"No homes yet. Create one below to connect cameras."</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="home-list">
                                        {list.into_iter().map(|h| view! {
                                            <HomeCard home=h cloud_enabled=lim.cloud_enabled on_changed=reload on_token=on_token on_pair_qr=on_pair_qr on_err=on_err />
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }
                        }}
                        <AddHomeForm cloud_enabled=lim.cloud_enabled on_created=on_token on_err=on_err />
                    </section>

                    <PrivacySection on_deleted=on_deleted on_err=on_err />
                }.into_any()
            }}
        </div>
    }
}
