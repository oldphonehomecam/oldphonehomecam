//! The homecam web app: pick a home (found on this network, or from a link), then use this
//! device as one of its cameras, or watch.

mod camera;
mod campage;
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

/// Which home a page is about.
#[derive(Clone, Copy)]
struct Sites {
    /// `?site=` (a link or QR), else the only one found here
    site: ReadSignal<Option<Found>>,
    /// the homes found on this network
    found: ReadSignal<Vec<Found>>,
    /// a line about the search
    note: ReadSignal<String>,
    /// the search is over
    searched: ReadSignal<bool>,
}

fn use_site() -> Sites {
    let (site, set_site) = signal(util::param("site").map(|id| Found { name: id.clone(), id }));
    let (found, set_found) = signal(Vec::<Found>::new());
    let (note, set_note) = signal("looking for homes on this network…".to_string());
    let (searched, set_searched) = signal(false);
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
        set_searched.set(true);
    });
    Sites { site, found, note, searched }
}

#[component]
fn Home() -> impl IntoView {
    let Sites { found, note, .. } = use_site();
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
                        <Route path=path!("/camera") view=campage::CameraPage/>
                        <Route path=path!("/watch") view=watch::Watch/>
                    </Routes>
                </main>
                <div class="sr" aria-live="polite">{frame.polite}</div>
                <div class="sr" aria-live="assertive">{frame.assertive}</div>
            </Router>
        }
    });
}
