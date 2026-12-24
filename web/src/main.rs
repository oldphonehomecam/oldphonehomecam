//! The homecam web app: pick a home (found on this network, or from a link), then use this
//! device as one of its cameras, or watch.

mod account;
mod cache;
mod camera;
mod campage;
mod client;
mod key;
mod net;
mod outbox;
mod player;
mod start;
mod util;
mod watch;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;
use serde::Deserialize;
use wasm_bindgen::JsValue;

#[derive(Deserialize, Clone, Debug)]
pub struct Found {
    pub id: String,
    pub name: String,
    /// the home computer's HTTPS address, where a browser may use the camera: by the home's
    /// name (a real certificate) when it has one
    #[serde(default)]
    pub secure: Option<String>,
    /// the same by its address (self-signed: browsers warn once), for when the name doesn't
    /// resolve (a router that blocks public names pointing to home addresses)
    #[serde(default)]
    pub secure_ip: Option<String>,
}

/// The home whose agent serves this page (none on the server's page).
pub async fn discover() -> util::Res<Vec<Found>> {
    let t = util::fetch_text("/api/discover", Some("{}")).await?;
    let mut list: Vec<Found> = serde_json::from_str(&t).map_err(|e| e.to_string())?;
    for f in &mut list {
        if let (Some(name), Some(ip)) = (&f.secure, &f.secure_ip)
            && name != ip
            && !util::reachable(name).await
        {
            f.secure = Some(ip.clone());
        }
    }
    Ok(list)
}

/// Which home a page is about.
#[derive(Clone, Copy)]
struct Sites {
    /// `?site=` (a link or QR), else the only one found here
    site: ReadSignal<Option<Found>>,
    /// the homes found (local LAN agent, or the signed-in account's homes on the cloud server)
    found: ReadSignal<Vec<Found>>,
    /// the search is over
    searched: ReadSignal<bool>,
    /// true when served by a home's LAN agent (guest mode, no account needed)
    lan: ReadSignal<bool>,
    /// true when signed into the cloud server account
    signed_in: ReadSignal<bool>,
    /// re-check `/api/me` and `/api/discover` (e.g. right after logging in on `/camera`)
    reload: Callback<()>,
}

fn use_site() -> Sites {
    let (site, set_site) = signal(util::param("site").map(|id| Found { name: id.clone(), id, secure: None, secure_ip: None }));
    let (found, set_found) = signal(Vec::<Found>::new());
    let (searched, set_searched) = signal(false);
    let (lan, set_lan) = signal(false);
    let (signed_in, set_signed_in) = signal(false);
    let load = Callback::new(move |()| {
        set_searched.set(false);
        spawn_local(async move {
            let me = net::me().await;
            let is_lan = me.as_ref().is_ok_and(|m| m["lan"].as_bool() == Some(true));
            let is_signed_in = me.as_ref().is_ok_and(|m| m["owner"].as_bool() == Some(true) || m["authenticated"].as_bool() == Some(true));
            set_lan.set(is_lan);
            set_signed_in.set(is_signed_in);
            if let Some(frame) = use_context::<Frame>() {
                frame.lan.set(is_lan);
                frame.cloud_signed_in.set(!is_lan && is_signed_in);
            }
            let list = discover().await.unwrap_or_default();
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
    });
    load.run(());
    Sites { site, found, searched, lan, signed_in, reload: load }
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

/// The page frame every screen shares: the top bar's owner control, the banner slot, unsaved-draft
/// guard, embedded Android shell detection, and the screen reader's live regions.
#[derive(Clone, Copy)]
pub struct Frame {
    pub owner: RwSignal<OwnerCtl>,
    /// what the owner control does when clicked
    pub owner_click: RwSignal<Option<Callback<()>>>,
    /// true when signed into the cloud server (never set on LAN guest mode)
    pub cloud_signed_in: RwSignal<bool>,
    /// true when served by a home's LAN agent
    pub lan: RwSignal<bool>,
    /// true when hosted inside the Android app's embedded `WebView`
    pub embedded: bool,
    /// number of active forms with unsaved edits (e.g. Video kept)
    pub dirty_count: RwSignal<u32>,
    /// pending navigation/action waiting on the "Unsaved changes" dialog
    pub pending_leave: RwSignal<Option<Callback<()>>>,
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

    pub fn is_dirty(self) -> bool {
        self.dirty_count.get_untracked() > 0
    }

    /// Run `action` immediately if clean, or prompt the user via the Unsaved-Changes dialog.
    pub fn guard(self, action: impl Fn() + Send + Sync + 'static) {
        if self.is_dirty() {
            self.pending_leave.set(Some(Callback::new(move |()| action())));
        } else {
            action();
        }
    }
}

#[component]
fn RouteSync() -> impl IntoView {
    let loc = use_location();
    Effect::new(move |_| {
        let path = loc.pathname.get();
        util::android_route_changed(&path);
    });
}

#[component]
fn UnsavedDialog(frame: Frame) -> impl IntoView {
    let stay = move || {
        frame.pending_leave.set(None);
    };
    let leave = move |_| {
        if let Some(cb) = frame.pending_leave.get_untracked() {
            frame.dirty_count.set(0);
            frame.pending_leave.set(None);
            cb.run(());
        }
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            stay();
        }
    };
    Effect::new(move |_| {
        if frame.pending_leave.with(Option::is_some) {
            watch::focus_soon("#unsaved-stay");
        }
    });
    view! {
        <Show when=move || frame.pending_leave.with(Option::is_some)>
            <div class="modal-backdrop" on:click=move |_| stay() on:keydown=keys>
                <div class="modal" role="alertdialog" aria-modal="true" aria-labelledby="unsaved-title" on:click=|e| e.stop_propagation()>
                    <h2 id="unsaved-title">"Unsaved changes"</h2>
                    <p>"Your changes in Video kept haven't been saved yet."</p>
                    <div class="actions">
                        <button type="button" id="unsaved-stay" on:click=move |_| stay()>"Stay"</button>
                        <button type="button" class="danger-secondary" on:click=leave>"Leave without saving"</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
fn TopBar(frame: Frame) -> impl IntoView {
    let navigate = StoredValue::new(use_navigate());
    let click = move |_| {
        if let Some(f) = frame.owner_click.get_untracked() {
            f.run(());
        }
    };
    let nav_guarded = move |href: &'static str| {
        move |e: leptos::ev::MouseEvent| {
            if frame.is_dirty() {
                e.prevent_default();
                frame.guard(move || {
                    navigate.with_value(|nav| nav(href, leptos_router::NavigateOptions::default()));
                });
            }
        }
    };
    let show_header = move || {
        if !frame.embedded {
            return true;
        }
        frame.lan.get() && frame.owner.get() != OwnerCtl::None
    };
    view! {
        <Show when=show_header>
            <header class="topbar" class:embedded=frame.embedded><div class="row">
                {if frame.embedded {
                    view! {
                        <span class="wifi-pill"><i class="dot ok" aria-hidden="true"></i>"Home Wi-Fi"</span>
                    }.into_any()
                } else {
                    view! {
                        <A href="/" on:click=nav_guarded("/")>"Old Phone Home Cam"</A>
                    }.into_any()
                }}
                <div class="owner-ctl">
                    <Show when=move || !frame.embedded && frame.cloud_signed_in.get()>
                        <A href="/account" attr:class="nav-link" on:click=nav_guarded("/account")>"Account"</A>
                    </Show>
                    {move || match frame.owner.get() {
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
        </Show>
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
    // the placeholder the page came with
    if let Some(e) = util::window().document().and_then(|d| d.get_element_by_id("boot")) {
        e.remove();
    }
    mount_to_body(|| {
        let embedded = util::is_android_embedded();
        let frame = Frame {
            owner: RwSignal::new(OwnerCtl::None),
            owner_click: RwSignal::new(None),
            cloud_signed_in: RwSignal::new(false),
            lan: RwSignal::new(false),
            embedded,
            dirty_count: RwSignal::new(0),
            pending_leave: RwSignal::new(None),
            banner: RwSignal::new(None),
            polite: RwSignal::new(String::new()),
            assertive: RwSignal::new(String::new()),
        };
        provide_context(frame);
        // here, not in a page: going to Account and back keeps the connection and what it brought
        provide_context(watch::Session::new(frame));
        let unload = window_event_listener_untyped("beforeunload", move |e| {
            if frame.is_dirty() {
                e.prevent_default();
                util::set(&e.into(), "returnValue", JsValue::from_str(""));
            }
        });
        on_cleanup(move || unload.remove());
        spawn_local(async move {
            if let Ok(m) = net::me().await {
                let is_lan = m["lan"].as_bool() == Some(true);
                let signed = m["owner"].as_bool() == Some(true) || m["authenticated"].as_bool() == Some(true);
                frame.lan.set(is_lan);
                frame.cloud_signed_in.set(!is_lan && signed);
            }
        });
        view! {
            <Router>
                <RouteSync />
                <TopBar frame=frame />
                <main>
                    <Routes fallback=|| "not found">
                        <Route path=path!("/") view=start::Start/>
                        <Route path=path!("/camera") view=campage::CameraPage/>
                        <Route path=path!("/watch") view=watch::Watch/>
                        <Route path=path!("/account") view=account::AccountPage/>
                    </Routes>
                </main>
                <UnsavedDialog frame=frame />
                <div class="sr" aria-live="polite">{frame.polite}</div>
                <div class="sr" aria-live="assertive">{frame.assertive}</div>
            </Router>
        }
    });
}
