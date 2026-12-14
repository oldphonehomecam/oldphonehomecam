//! The homecam web app: pick a home (found on this network, or from a link), then use this
//! device as one of its cameras, or watch.

mod camera;
mod client;
mod key;
mod net;
mod outbox;
mod player;
mod util;
mod watch;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::path;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Found {
    pub id: String,
    pub name: String,
}

/// The home whose agent serves this page (none on the server's page).
pub async fn discover() -> util::Res<Vec<Found>> {
    let t = util::fetch_text("/api/discover", Some("{}")).await?;
    serde_json::from_str(&t).map_err(|e| e.to_string())
}

/// The home this page is about: `?site=` (a link or QR), else the only one found here.
fn use_site() -> (ReadSignal<Option<Found>>, ReadSignal<Vec<Found>>, ReadSignal<String>) {
    let (site, set_site) = signal(util::param("site").map(|id| Found { name: id.clone(), id }));
    let (found, set_found) = signal(Vec::<Found>::new());
    let (note, set_note) = signal("looking for homes on this network…".to_string());
    spawn_local(async move {
        // none on the server's page: homes are reached at their agent's own address
        let list = discover().await.unwrap_or_default();
        set_note.set(if list.is_empty() { "no home here: at home, open the home's agent address on this device (the owner finds it under Health)".into() } else { String::new() });
        if let Some(s) = site.get_untracked() {
            if let Some(f) = list.iter().find(|f| f.id == s.id) {
                set_site.set(Some(f.clone()));
            }
        } else if list.len() == 1 {
            set_site.set(list.first().cloned());
        }
        set_found.set(list);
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
                    // the camera works again; any other line (why Start failed) stays
                    status.state.update(|t| {
                        if t.starts_with("no camera") {
                            t.clear();
                        }
                    });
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
    let start = move |()| {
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
            let stream = match preview.get_value() {
                Some(st) => Ok(st),
                None => camera::open(&lens.get_untracked()).await,
            };
            preview.set_value(None);
            match stream {
                Ok(stream) => match camera::start(s.id, n, v, stream, status).await {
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
        <h1>"Camera" {move || site.get().map(|s| format!(" for {}", s.name))}</h1>
        <Show when=move || site.get().is_none()>
            <p class="note">{note}</p>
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
                <button type="submit" disabled=move || site.get().is_none() || name.get().trim().is_empty() || starting.get()>
                    {move || if starting.get() { "Starting…" } else { "Start camera" }}
                </button>
            </form>
        </Show>
        <p class="note">{move || status.state.get()}</p>
        <Show when=move || on.get()>
            <dl class="status">
                <dt>"Agent"</dt><dd>{move || status.link.get()}</dd>
                <dt>"Video size"</dt><dd>{move || status.video.get()}</dd>
                <dt>"Now"</dt><dd>{move || if status.recording.get() { "movement: recording" } else { "quiet" }} {move || if status.live.get() { ", someone is watching live" } else { "" }}</dd>
                <dt>"Periods"</dt><dd>{move || status.periods.get()}</dd>
                <dt>"Waiting to send"</dt><dd>{move || match status.outbox.get() { (0, 0) => "nothing".to_string(), (0, b) => mb(b), (1, b) => format!("1 file, {}", mb(b)), (n, b) => format!("{n} files, {}", mb(b)) }}</dd>
                <Show when=move || status.power.get() != proto::Power::default()>
                    <dt>"Power"</dt><dd class=move || if status.power.get().low() { "error" } else { "" }>{move || power_line(status.power.get())}</dd>
                </Show>
            </dl>
        </Show>
        <p class="note">"Keep this page open, in front, with the phone plugged in: phones pause pages whose screen is off. On battery it records at lower quality. Recordings wait on this device until the home's agent has them."</p>
    }
}

/// How the top bar's owner control looks; the page that has one sets it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OwnerCtl {
    #[default]
    None,
    /// "Owner log in", its panel open or not
    LogIn { open: bool },
    /// "Owner" and "Log out" (busy: logging out)
    Owner { busy: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Ok,
    Warn,
    Danger,
    /// a note with no dot (surface tone)
    Info,
}

/// The strip under the top bar: connection problems, and a few notes about the session.
#[derive(Clone)]
pub struct Banner {
    pub tone: Tone,
    pub text: String,
    pub more: String,
    /// quiet buttons at its end
    pub actions: Vec<(&'static str, Callback<()>)>,
}

impl Banner {
    pub fn new(tone: Tone, text: impl Into<String>, more: impl Into<String>) -> Self {
        Self { tone, text: text.into(), more: more.into(), actions: vec![] }
    }
}

/// The page frame every screen shares: the top bar's owner control, the banner slot and the
/// screen reader's live regions. A page sets them; the frame shows them.
#[derive(Clone, Copy)]
pub struct Frame {
    pub owner: RwSignal<OwnerCtl>,
    /// what the owner control does when clicked
    pub owner_click: RwSignal<Option<Callback<()>>>,
    pub banner: RwSignal<Option<Banner>>,
    polite: RwSignal<String>,
    assertive: RwSignal<String>,
}

impl Frame {
    /// Tell a screen reader (politely, or at once for errors). Set afresh, so the same words
    /// twice are read twice.
    pub fn say(self, text: impl Into<String>, urgent: bool) {
        let region = if urgent { self.assertive } else { self.polite };
        let text = text.into();
        region.set(String::new());
        set_timeout(move || region.set(text), std::time::Duration::from_millis(50));
    }
}

#[component]
fn TopBar(frame: Frame) -> impl IntoView {
    let click = move |_| {
        if let Some(f) = frame.owner_click.get_untracked() {
            f.run(());
        }
    };
    view! {
        <header class="topbar"><div class="row">
            <A href="/">"homecam"</A>
            <div class="owner-ctl">{move || match frame.owner.get() {
                OwnerCtl::None => None,
                OwnerCtl::LogIn { open } => Some(view! {
                    <button id="owner-btn" class="quiet" aria-expanded=if open { "true" } else { "false" } on:click=click>"Owner log in"</button>
                }.into_any()),
                OwnerCtl::Owner { busy } => Some(view! {
                    <span class="who">"Owner"</span>
                    <button id="owner-btn" class="quiet" disabled=busy aria-busy=if busy { "true" } else { "false" } on:click=click>
                        {if busy { "Logging out…" } else { "Log out" }}
                    </button>
                }.into_any()),
            }}</div>
        </div></header>
        {move || frame.banner.get().map(|b| {
            let (class, dot, role) = match b.tone {
                Tone::Ok => ("banner ok", Some("dot ok"), "status"),
                Tone::Warn => ("banner warn", Some("dot warn"), "status"),
                Tone::Danger => ("banner danger", Some("dot danger"), "alert"),
                Tone::Info => ("banner info", None, "status"),
            };
            view! {
                <div class=class role=role><div class="row">
                    {dot.map(|d| view! { <i class=d aria-hidden="true"></i> })}
                    <div class="text">
                        <p class="l1">{b.text}</p>
                        {(!b.more.is_empty()).then(|| view! { <p class="l2">{b.more}</p> })}
                    </div>
                    {(!b.actions.is_empty()).then(|| view! {
                        <div class="actions">{b.actions.into_iter().map(|(label, f)| view! {
                            <button class="quiet" on:click=move |_| f.run(())>{label}</button>
                        }).collect_view()}</div>
                    })}
                </div></div>
            }
        })}
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| {
        let frame = Frame {
            owner: RwSignal::new(OwnerCtl::None),
            owner_click: RwSignal::new(None),
            banner: RwSignal::new(None),
            polite: RwSignal::new(String::new()),
            assertive: RwSignal::new(String::new()),
        };
        provide_context(frame);
        view! {
            <Router>
                <TopBar frame=frame />
                <main>
                    <Routes fallback=|| "not found">
                        <Route path=path!("/") view=Home/>
                        <Route path=path!("/camera") view=CameraPage/>
                        <Route path=path!("/watch") view=watch::Watch/>
                    </Routes>
                </main>
                <div class="sr" aria-live="polite">{frame.polite}</div>
                <div class="sr" aria-live="assertive">{frame.assertive}</div>
            </Router>
        }
    });
}
