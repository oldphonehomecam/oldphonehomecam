//! The homecam web app: pick a home (found on this network, or from a link), then use this
//! device as one of its cameras, or watch.

mod camera;
mod key;
mod client;
mod net;
mod outbox;
mod player;
mod util;
mod watch;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{Route, Router, Routes, A};
use leptos_router::path;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Found {
    pub id: String,
    pub name: String,
}

/// Homes whose agent shares this network's public address. Proofs of our IPv4 and IPv6
/// addresses come from the server's `v4.` and `v6.` names (when it has them).
pub async fn discover() -> util::Res<Vec<Found>> {
    let loc = util::window().location();
    let host = loc.hostname().unwrap_or_default();
    let mut proofs = vec![];
    if host.contains('.') && host.parse::<std::net::IpAddr>().is_err() {
        let proto = loc.protocol().unwrap_or_default();
        let port = loc.port().unwrap_or_default();
        let port = if port.is_empty() { String::new() } else { format!(":{port}") };
        for v in ["v4", "v6"] {
            if let Ok(t) = util::fetch_text(&format!("{proto}//{v}.{host}{port}/api/whoami"), None).await {
                if let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) {
                    proofs.extend(j["proof"].as_str().map(String::from));
                }
            }
        }
    }
    let body = serde_json::json!({ "proofs": proofs }).to_string();
    let t = util::fetch_text("/api/discover", Some(&body)).await?;
    serde_json::from_str(&t).map_err(|e| e.to_string())
}

/// The home this page is about: `?site=` (a link or QR), else the only one found here.
fn use_site() -> (ReadSignal<Option<Found>>, ReadSignal<Vec<Found>>, ReadSignal<String>) {
    let (site, set_site) = signal(util::param("site").map(|id| Found { name: id.clone(), id }));
    let (found, set_found) = signal(Vec::<Found>::new());
    let (note, set_note) = signal("looking for homes on this network…".to_string());
    spawn_local(async move {
        match discover().await {
            Ok(list) => {
                set_note.set(if list.is_empty() { "no home found on this network: open the link or QR code from the owner".into() } else { String::new() });
                if let Some(s) = site.get_untracked() {
                    if let Some(f) = list.iter().find(|f| f.id == s.id) {
                        set_site.set(Some(f.clone()));
                    }
                } else if list.len() == 1 {
                    set_site.set(list.first().cloned());
                }
                set_found.set(list);
            }
            Err(e) => set_note.set(format!("could not ask the server: {e}")),
        }
    });
    (site, found, note)
}

#[component]
fn Home() -> impl IntoView {
    let (_, found, note) = use_site();
    view! {
        <h1>"homecam"</h1>
        <p class="note">{note}</p>
        <ul class="sites">
            <For each=move || found.get() key=|f| f.id.clone() let:f>
                <li>
                    <span>"Home found on this network: " <b>{f.name.clone()}</b></span>
                    <A href=format!("/watch?site={}", f.id)>"Watch its cameras"</A>
                    <A href=format!("/camera?site={}", f.id)>"Use this device as a camera"</A>
                </li>
            </For>
        </ul>
        <p class="note"><A href="/watch">"Owner: watch from anywhere"</A></p>
    }
}

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1e6)
}

#[component]
fn CameraPage() -> impl IntoView {
    let (site, _, note) = use_site();
    let status = camera::Status::new();
    let video = NodeRef::<leptos::html::Video>::new();
    let (name, set_name) = signal(util::local_get("hc_camera_name").unwrap_or_default());
    let running = StoredValue::new_local(None::<camera::Running>);
    // off, starting, on
    let (on, set_on) = signal(false);
    let (starting, set_starting) = signal(false);
    let start = move |_| {
        let Some(s) = site.get_untracked() else { return };
        let Some(v) = video.get_untracked() else { return };
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() || starting.get_untracked() {
            return;
        }
        util::local_set("hc_camera_name", &n);
        set_starting.set(true);
        status.reset();
        spawn_local(async move {
            match camera::start(s.id, n, v, status).await {
                Ok(r) => {
                    running.set_value(Some(r));
                    set_on.set(true);
                }
                Err(e) => status.state.set(format!("could not start: {e}")),
            }
            set_starting.set(false);
        });
    };
    let let_go = move || {
        running.set_value(None);
        set_on.set(false);
        status.reset();
    };
    let stop = move |_| {
        let_go();
        status.state.set("stopped".into());
    };
    // stopped by itself (camera gone, replaced): its state line says why
    Effect::new(move |_| {
        if status.failed.get() {
            let_go();
        }
    });
    view! {
        <h1>"Camera" {move || site.get().map(|s| format!(" for {}", s.name))}</h1>
        <Show when=move || site.get().is_none()>
            <p class="note">{note}</p>
        </Show>
        <video node_ref=video class="preview" autoplay muted playsinline></video>
        <Show when=move || !on.get() fallback=move || view! { <button on:click=stop>"Stop"</button> }>
            <label>"Where is this camera? " <input placeholder="e.g. Front door" maxlength="60" prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) /></label>
            <button on:click=start disabled=move || site.get().is_none() || name.get().trim().is_empty() || starting.get()>
                {move || if starting.get() { "Starting…" } else { "Start camera" }}
            </button>
        </Show>
        <dl class="status">
            <dt>"State"</dt><dd>{move || status.state.get()}</dd>
            <dt>"Agent"</dt><dd>{move || status.link.get()}</dd>
            <dt>"Video size"</dt><dd>{move || status.video.get()}</dd>
            <dt>"Now"</dt><dd>{move || if status.recording.get() { "movement: recording" } else { "quiet" }} {move || if status.live.get() { ", someone is watching live" } else { "" }}</dd>
            <dt>"Periods"</dt><dd>{move || status.periods.get()}</dd>
            <dt>"Waiting to send"</dt><dd>{move || match status.outbox.get() { (0, 0) => "nothing".to_string(), (0, b) => mb(b), (1, b) => format!("1 file, {}", mb(b)), (n, b) => format!("{n} files, {}", mb(b)) }}</dd>
        </dl>
        <p class="note">"Keep this page open, in front, with the phone plugged in: phones pause pages whose screen is off. Recordings wait on this device until the home's agent has them."</p>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| {
        view! {
            <Router>
                <nav><A href="/">"homecam"</A></nav>
                <main>
                    <Routes fallback=|| "not found">
                        <Route path=path!("/") view=Home/>
                        <Route path=path!("/camera") view=CameraPage/>
                        <Route path=path!("/watch") view=watch::Watch/>
                    </Routes>
                </main>
            </Router>
        }
    })
}
