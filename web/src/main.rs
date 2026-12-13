//! The homecam web app: pick a home (found on this network, or from a link) or a folder, then
//! use this device as one of its cameras, or watch.

mod camera;
mod key;
mod client;
mod net;
mod folder;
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
            // a page from our public site or a plain file server has nothing to ask
            Err(_) => set_note.set("no home found on this network: open the link or QR code from the owner".into()),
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
        <Show when=folder::supported>
            <p class="note"><A href="/camera">"No agent? Use this computer as a camera, saving into a folder"</A></p>
        </Show>
        <p class="note"><A href="/watch">"Owner: watch from anywhere"</A></p>
    }
}

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1e6)
}

/// The camera's battery and heat, in words.
fn power_line(p: proto::Power) -> String {
    let mut v = vec![];
    match (p.battery, p.charging) {
        (Some(b), Some(true)) => v.push(format!("battery {b}%, charging")),
        (Some(b), _) if p.low() => v.push(format!("battery {b}%: plug the phone in")),
        (Some(b), _) => v.push(format!("battery {b}%")),
        _ => {}
    }
    if p.hot {
        v.push("hot".into());
    }
    if p.saver {
        v.push("saving power (720p, 10 fps)".into());
    }
    v.join(" · ")
}

#[component]
fn CameraPage() -> impl IntoView {
    let (site, _, note) = use_site();
    let status = camera::Status::new();
    let video = NodeRef::<leptos::html::Video>::new();
    let (name, set_name) = signal(util::local_get("hc_camera_name").unwrap_or_default());
    let running = StoredValue::new_local(None::<camera::Running>);
    // the preview before recording starts (the recording then takes it over)
    let preview = StoredValue::new_local(None::<web_sys::MediaStream>);
    let (lens, set_lens) = signal(camera::facing());
    let (lenses, set_lenses) = signal(0usize);
    let (on, set_on) = signal(false);
    let (starting, set_starting) = signal(false);
    // a home folder this browser writes itself (no agent); `again`: one picked before, whose
    // permission the browser asks for again (that needs a click)
    let folder = RwSignal::new_local(None::<folder::Folder>);
    let again = RwSignal::new_local(None::<web_sys::FileSystemDirectoryHandle>);
    let use_folder = move |dir| {
        spawn_local(async move {
            match folder::Folder::open(dir).await {
                Ok(f) => {
                    again.set(None);
                    folder.set(Some(f));
                }
                Err(e) => status.state.set(format!("cannot use that folder: {e}")),
            }
        })
    };
    if util::param("site").is_none() && folder::supported() {
        spawn_local(async move {
            if let Some(dir) = folder::saved().await {
                if folder::allowed(&dir, false).await {
                    use_folder(dir);
                } else {
                    again.set(Some(dir));
                }
            }
        });
    }
    let pick = move |_| {
        spawn_local(async move {
            match folder::pick().await {
                Ok(dir) => use_folder(dir),
                Err(e) => status.state.set(format!("no folder: {e}")),
            }
        })
    };
    let allow = move |_| {
        let Some(dir) = again.get_untracked() else { return };
        spawn_local(async move {
            if folder::allowed(&dir, true).await {
                use_folder(dir);
            }
        })
    };
    let unuse = move |_| {
        folder.set(None);
        spawn_local(folder::forget());
    };
    let show = move || {
        let facing = lens.get_untracked();
        spawn_local(async move {
            if let Some(old) = preview.get_value() {
                camera::close(&old);
            }
            match camera::open(&facing).await {
                Ok(s) => {
                    if let Some(v) = video.get_untracked() {
                        v.set_src_object(Some(&s));
                    }
                    preview.set_value(Some(s));
                    status.state.set(String::new());
                    set_lenses.set(camera::camera_count().await);
                }
                Err(e) => status.state.set(format!("no camera: {e}")),
            }
        });
    };
    Effect::new(move |_| {
        if video.get().is_some() {
            show();
        }
    });
    on_cleanup(move || {
        if let Some(s) = preview.try_get_value().flatten() {
            camera::close(&s);
        }
    });
    let switch = move |_| {
        let other = if lens.get_untracked() == "user" { "environment" } else { "user" };
        util::local_set("hc_facing", other);
        set_lens.set(other.into());
        show();
    };
    let start = move |_| {
        let dest = match (folder.get_untracked(), site.get_untracked()) {
            (Some(f), _) => camera::Dest::Folder(f),
            (None, Some(s)) => camera::Dest::Agent(s.id),
            (None, None) => return,
        };
        let Some(v) = video.get_untracked() else { return };
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() || starting.get_untracked() {
            return;
        }
        util::local_set("hc_camera_name", &n);
        set_starting.set(true);
        status.reset();
        spawn_local(async move {
            let stream = match preview.get_value() {
                Some(st) => Ok(st),
                None => camera::open(&lens.get_untracked()).await,
            };
            preview.set_value(None);
            match stream {
                Ok(stream) => match camera::start(dest, n, v, stream, status).await {
                    Ok(r) => {
                        running.set_value(Some(r));
                        set_on.set(true);
                    }
                    Err(e) => {
                        status.state.set(format!("could not start: {e}"));
                        show();
                    }
                },
                Err(e) => status.state.set(format!("no camera: {e}")),
            }
            set_starting.set(false);
        });
    };
    let let_go = move || {
        running.set_value(None);
        set_on.set(false);
        status.reset();
        show();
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
        <h1>"Camera" {move || match (folder.get(), site.get()) {
            (Some(f), _) => format!(" saving into {}", f.name),
            (None, Some(s)) => format!(" for {}", s.name),
            _ => String::new(),
        }}</h1>
        <Show when=move || site.get().is_none() && folder.get().is_none()>
            <p class="note">{note}</p>
        </Show>
        <Show when=move || !on.get()>
            {move || match (folder.get(), again.get()) {
                (Some(f), _) => view! {
                    <p class="note">"Recordings go into the folder " <b>{f.name}</b> ". " <button class="plain" on:click=unuse>"Stop using it"</button></p>
                }.into_any(),
                (None, Some(d)) => view! {
                    <p class="note"><button on:click=allow>{format!("Save into the folder {} again", d.name())}</button></p>
                }.into_any(),
                (None, None) if folder::supported() => view! {
                    <p class="note">"No agent? " <button class="plain" on:click=pick>"Save into a folder on this computer"</button> " (a LAN share mapped as a drive works too)."</p>
                }.into_any(),
                _ => ().into_any(),
            }}
        </Show>
        <div class="preview">
            <video node_ref=video class=move || if lens.get() == "user" { "preview mirror" } else { "preview" } autoplay muted playsinline></video>
            <Show when=move || { lenses.get() > 1 && !on.get() }>
                <button class="plain flip" on:click=switch title="Switch camera">{move || if lens.get() == "user" { "Use back camera" } else { "Use front camera" }}</button>
            </Show>
        </div>
        <Show when=move || !on.get() fallback=move || view! { <button on:click=stop>"Stop"</button> }>
            <form class="start" on:submit=move |e: leptos::ev::SubmitEvent| { e.prevent_default(); start(()) }>
                <label for="cam-name">"Where is this camera?"</label>
                <input id="cam-name" placeholder="e.g. Front door" maxlength="60" prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) />
                <button type="submit" disabled=move || (site.get().is_none() && folder.get().is_none()) || name.get().trim().is_empty() || starting.get()>
                    {move || if starting.get() { "Starting…" } else { "Start camera" }}
                </button>
            </form>
        </Show>
        <p class="note">{move || status.state.get()}</p>
        <Show when=move || on.get()>
            <dl class="status">
                <dt>"Saving to"</dt><dd>{move || status.link.get()}</dd>
                <dt>"Video size"</dt><dd>{move || status.video.get()}</dd>
                <dt>"Now"</dt><dd>{move || if status.recording.get() { "movement: recording" } else { "quiet" }} {move || if status.live.get() { ", someone is watching live" } else { "" }}</dd>
                <dt>"Periods"</dt><dd>{move || status.periods.get()}</dd>
                <dt>"Waiting to send"</dt><dd>{move || match status.outbox.get() { (0, 0) => "nothing".to_string(), (0, b) => mb(b), (1, b) => format!("1 file, {}", mb(b)), (n, b) => format!("{n} files, {}", mb(b)) }}</dd>
                <Show when=move || status.power.get() != proto::Power::default()>
                    <dt>"Power"</dt><dd class=move || if status.power.get().low() { "error" } else { "" }>{move || power_line(status.power.get())}</dd>
                </Show>
            </dl>
        </Show>
        <p class="note">"Keep this page open, in front, with the phone plugged in: phones pause pages whose screen is off. On battery it records at lower quality. Recordings wait on this device until the home's agent or folder has them."</p>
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
