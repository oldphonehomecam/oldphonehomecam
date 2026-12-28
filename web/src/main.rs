//! The homecam web app: pick a home (found on this network, or from a link), then use this
//! device as one of its cameras, or watch.

use crate::locales::w;

mod cache;
mod camera;
mod campage;
mod client;
mod key;
mod layer;
mod locales;
mod net;
mod outbox;
mod player;
mod setup;
mod sound;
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
    /// one of its devices is on this device's network now (our server says so)
    #[serde(default)]
    pub here: bool,
}

/// The home whose home computer serves this page (none on the server's page).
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
struct Homes {
    /// `?home_id=` (a link or QR), else the only one found, or the only one on this Wi-Fi
    chosen: ReadSignal<Option<Found>>,
    /// the homes found (local LAN home computer, or the signed-in account's homes on the cloud server)
    found: ReadSignal<Vec<Found>>,
    /// the search is over
    searched: ReadSignal<bool>,
    /// true when served by a home's LAN home computer (guest mode, no account needed)
    lan: ReadSignal<bool>,
    /// true when signed into the cloud server account
    signed_in: ReadSignal<bool>,
    /// re-check `/api/me` and `/api/discover` (e.g. right after logging in on `/camera`)
    reload: Callback<()>,
}

fn use_home() -> Homes {
    let (chosen, set_chosen) = signal(util::param("home_id").map(|id| Found { name: id.clone(), id, secure: None, secure_ip: None, here: false }));
    let (found, set_found) = signal(Vec::<Found>::new());
    let (searched, set_searched) = signal(false);
    let (lan, set_lan) = signal(false);
    let (signed_in, set_signed_in) = signal(false);
    let load = Callback::new(move |()| {
        set_searched.set(false);
        spawn_local(async move {
            let me = net::me().await;
            let is_lan = me.as_ref().is_ok_and(|m| m["lan"].as_bool() == Some(true));
            let is_signed_in = me.as_ref().is_ok_and(|m| !watch::auth::must_change(m) && (m["owner"].as_bool() == Some(true) || m["authenticated"].as_bool() == Some(true)));
            set_lan.set(is_lan);
            set_signed_in.set(is_signed_in);
            if let Some(frame) = use_context::<Frame>() {
                frame.lan.set(is_lan);
                frame.cloud_signed_in.set(!is_lan && is_signed_in);
            }
            let list = if me.as_ref().is_ok_and(watch::auth::must_change) { vec![] } else { discover().await.unwrap_or_default() };
            if let Some(s) = chosen.get_untracked() {
                if let Some(f) = list.iter().find(|f| f.id == s.id) {
                    set_chosen.set(Some(f.clone()));
                }
            } else {
                let mut here = list.iter().filter(|f| f.here || list.len() == 1);
                set_chosen.set(here.next().filter(|_| here.next().is_none()).cloned());
            }
            set_found.set(list);
            set_searched.set(true);
        });
    });
    load.run(());
    Homes { chosen, found, searched, lan, signed_in, reload: load }
}

/// How the top bar's owner control looks; the page that has one sets it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OwnerCtl {
    #[default]
    None,
    /// "Owner log in", its panel open or not
    LogIn { open: bool },
    /// the owner's here: "Settings", where "Log out" is
    Owner,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Ok,
    Warn,
    Danger,
    /// a note with no dot (surface tone)
    Info,
}

/// The strip under the top bar: connection problems, and a few notes about the login.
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
    /// true when served by a home's LAN home computer
    pub lan: RwSignal<bool>,
    /// true when cloud inside the Android app's embedded `WebView`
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

    /// Run `action` immediately if clean, or ask first in the Unsaved-Changes dialog.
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

/// Large text is measured, not assumed: a phone's text size may enlarge the letters and leave every
/// length as it is. The page then has fewer columns (`data-text` on the root, styles/).
fn measure_text() {
    let Some(doc) = util::window().document() else { return };
    let (Some(root), Some(body)) = (doc.document_element(), doc.body()) else { return };
    let Ok(line) = doc.create_element("i") else { return };
    line.set_text_content(Some("Ag"));
    let _ = line.set_attribute("style", "position:absolute;visibility:hidden;font:16px/1.5 sans-serif;white-space:nowrap");
    let _ = line.set_attribute("aria-hidden", "true");
    let _ = body.append_child(&line);
    let look = move || {
        // 24 px at its normal size; the page's own `rem` grows with the browser's setting
        let rem =
            util::window().get_computed_style(&root).ok().flatten().and_then(|s| s.get_property_value("font-size").ok()).and_then(|v| v.trim_end_matches("px").parse::<f64>().ok()).unwrap_or(16.0)
                / 16.0;
        let by = (line.get_bounding_client_rect().height() / 24.0).max(rem);
        let size = match by {
            b if b >= 1.8 => "huge",
            b if b >= 1.3 => "large",
            _ => "normal",
        };
        let _ = root.set_attribute("data-text", size);
    };
    look();
    let again = look.clone();
    std::mem::forget(window_event_listener(leptos::ev::resize, move |_| again()));
    std::mem::forget(window_event_listener_untyped("visibilitychange", move |_| look()));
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
                    <h2 id="unsaved-title">{w().page.unsaved_changes}</h2>
                    <p>{w().page.your_changes_in_video_kept}</p>
                    <div class="actions">
                        <button type="button" id="unsaved-stay" on:click=move |_| stay()>{w().page.stay}</button>
                        <button type="button" class="danger-secondary" on:click=leave>{w().page.leave_without_saving}</button>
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
    // the homes' pages have a header of their own
    let path = use_location().pathname;
    // the camera's page while it's on: leaving it stops the camera
    let filming = move || path.get().trim_end_matches('/') == "/camera" && campage::is_on();
    let name = || view! { <img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam" };
    let show_header = move || !frame.embedded && !matches!(path.get().trim_end_matches('/'), "/watch" | "/settings" | "/account" | "/reset");
    view! {
        <Show when=show_header>
            <header class="topbar" class:embedded=frame.embedded><div class="row">
                {if frame.embedded {
                    view! {
                        <span class="wifi-pill"><i class="dot ok" aria-hidden="true"></i>{w().page.home_wi_fi}</span>
                    }.into_any()
                } else {
                    (move || if filming() {
                        view! { <span class="name">{name()}</span> }.into_any()
                    } else {
                        view! { <A href="/" on:click=nav_guarded("/")>{name()}</A> }.into_any()
                    }).into_any()
                }}
                <div class="owner-ctl">
                    // the app has its own tab for the account's, but none on the home Wi-Fi
                    <Show when=move || !filming() && if frame.lan.get() { frame.owner.get() == OwnerCtl::Owner } else { !frame.embedded && frame.cloud_signed_in.get() }>
                        <A href="/settings" attr:class="nav-link" on:click=nav_guarded("/settings")>{w().settings.title}</A>
                    </Show>
                    {move || match frame.owner.get() {
                    OwnerCtl::None | OwnerCtl::Owner => None,
                    OwnerCtl::LogIn { open } => Some(view! {
                        <button id="owner-btn" class="quiet" aria-expanded=if open { "true" } else { "false" } on:click=click>{w().page.owner_log_in}</button>
                    }),
                }}</div>
            </div></header>
        </Show>
        {move || frame.banner.get().map(|b| {
            let (class, sign, role) = match b.tone {
                Tone::Ok => ("banner ok", Some(watch::icon::fine().into_any()), "status"),
                Tone::Warn => ("banner warn", Some(watch::icon::unknown().into_any()), "status"),
                Tone::Danger => ("banner danger", Some(watch::icon::offline().into_any()), "alert"),
                Tone::Info => ("banner info", None, "status"),
            };
            view! {
                <div class=class role=role><div class="row">
                    {sign}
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
    locales::init();
    console_error_panic_hook::set_once();
    layer::listen();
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
        // here, not in a page: going to Settings and back keeps the connection and what it brought
        provide_context(watch::Watching::new(frame));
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
                let signed = !watch::auth::must_change(&m) && (m["owner"].as_bool() == Some(true) || m["authenticated"].as_bool() == Some(true));
                frame.lan.set(is_lan);
                frame.cloud_signed_in.set(!is_lan && signed);
            }
        });
        measure_text();
        view! {
            <Router>
                <RouteSync />
                <TopBar frame=frame />
                <main>
                    <Routes fallback=|| w().page.route_not_found>
                        <Route path=path!("/") view=start::Start/>
                        <Route path=path!("/camera") view=campage::CameraPage/>
                        <Route path=path!("/reset") view=watch::auth::ResetPage/>
                        <Route path=path!("/watch") view=watch::Watch/>
                        <Route path=path!("/settings") view=watch::SettingsPage/>
                        // what the Android app's tab opens, and older links
                        <Route path=path!("/account") view=watch::SettingsPage/>
                    </Routes>
                </main>
                <UnsavedDialog frame=frame />
                <div class="sr" aria-live="polite">{frame.polite}</div>
                <div class="sr" aria-live="assertive">{frame.assertive}</div>
            </Router>
        }
    });
}
