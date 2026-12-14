//! Watching: on the home network straight from the agent (anyone may watch; changes need the
//! owner password), from anywhere else through the server (the owner, logged in).
//! The home overview (each home's status, its cameras, the owner's jobs), and a camera's view.

use std::collections::HashMap;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Health, Ms, Query, SiteInfo};
use wasm_bindgen::{JsCast, JsValue};

mod cam;
mod health;
mod settings;
mod time;
mod view;

use crate::client::Client;
use crate::net::Link;
use crate::util;
use crate::{Banner, Frame, OwnerCtl, Tone};

use self::cam::CamTile;
use self::health::StatusCard;
use self::settings::{CamDraft, VideoKept};
use self::view::{CamView, Nav};

pub(super) fn blob_url(bytes: &[u8], mime: &str) -> Option<String> {
    let arr = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let o = web_sys::BlobPropertyBag::new();
    o.set_type(mime);
    let b = web_sys::Blob::new_with_u8_array_sequence_and_options(&arr, &o).ok()?;
    web_sys::Url::create_object_url_with_blob(&b).ok()
}

/// The page's session with its store (none until connected).
pub(super) type ClientSig = RwSignal<Option<Rc<Client>>, LocalStorage>;

/// Pictures by hash, as object URLs, and each camera's newest one (its card's).
#[derive(Clone, Copy)]
pub(super) struct Pics {
    by_hash: StoredValue<HashMap<String, String>, LocalStorage>,
    /// by camera id
    pub latest: RwSignal<HashMap<String, String>>,
}

impl Pics {
    fn new() -> Self {
        Self { by_hash: StoredValue::new_local(HashMap::new()), latest: RwSignal::new(HashMap::new()) }
    }

    pub(super) async fn url(self, c: &Client, hash: &str) -> Option<String> {
        if let Some(u) = self.by_hash.with_value(|m| m.get(hash).cloned()) {
            return Some(u);
        }
        let b = c.fetch(hash).await.ok()?;
        let u = blob_url(&b, "image/jpeg")?;
        self.by_hash.update_value(|m| {
            m.insert(hash.into(), u.clone());
        });
        Some(u)
    }
}

/// A status dot (always next to words).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Dot {
    Ok,
    Warn,
    Danger,
    Off,
    /// not known right now: an empty ring
    Unknown,
}

impl Dot {
    pub(super) const fn class(self) -> &'static str {
        match self {
            Self::Ok => "dot ok",
            Self::Warn => "dot warn",
            Self::Danger => "dot danger",
            Self::Off => "dot off",
            Self::Unknown => "dot unknown",
        }
    }
}

/// What the whole overview shares: the session, the homes, and the page's state.
#[derive(Clone, Copy)]
pub(super) struct Ctx {
    pub client: ClientSig,
    pub pics: Pics,
    pub frame: Frame,
    pub owner: RwSignal<bool>,
    /// watching on the home Wi-Fi (the agent's own page), not through the server
    pub lan: RwSignal<bool>,
    /// the page's connection is up; when it isn't, what shows is the last we saw
    pub connected: RwSignal<bool>,
    pub sites: RwSignal<Vec<SiteInfo>>,
    /// the list was read at least once
    pub loaded: RwSignal<bool>,
    /// list reads so far (cards fetch newer pictures on each)
    pub listed: RwSignal<u32>,
    /// when the list was last read
    pub listed_at: RwSignal<Ms>,
    /// connections made so far (a reconnect reloads each home's health)
    pub connects: RwSignal<u32>,
    /// ticks every 30 s: relative times follow it
    pub now: RwSignal<Ms>,
    /// camera settings edited and not saved yet, by camera id (kept while the page lives)
    drafts: RwSignal<HashMap<String, CamDraft>>,
}

impl Ctx {
    /// Read the homes and cameras again; false if that failed.
    pub(super) async fn reload(self) -> bool {
        let Some(c) = self.client.get_untracked() else { return false };
        let Ok(mut list) = c.query::<Vec<SiteInfo>>(Query::Sites).await else { return false };
        list.sort_by_key(|s| s.name.to_lowercase());
        self.sites.set(list);
        self.listed_at.set(util::now_ms());
        self.listed.update(|n| *n += 1);
        self.loaded.set(true);
        true
    }

    pub(super) fn refresh(self) {
        spawn_local(async move {
            self.reload().await;
        });
    }

    /// [`time::ago`], kept current.
    pub(super) fn ago(self, ms: Ms, tz: &str) -> String {
        self.now.track();
        time::ago(ms, tz)
    }
}

/// One home as its parts see it: its listing (kept current) and its health.
#[derive(Clone, Copy)]
pub(super) struct HomeCtx {
    pub site: Memo<SiteInfo>,
    pub health: RwSignal<Option<Health>>,
    /// a health reload is on its way
    pub checking: RwSignal<bool>,
    /// the last health reload failed
    pub check_failed: RwSignal<bool>,
}

impl HomeCtx {
    pub(super) fn load_health(self, ctx: Ctx) {
        let Some(c) = ctx.client.get_untracked() else { return };
        if !ctx.connected.get_untracked() {
            return;
        }
        let site = self.site.with_untracked(|s| s.id.clone());
        self.checking.set(true);
        spawn_local(async move {
            match c.query::<Health>(Query::Health { site }).await {
                Ok(h) => {
                    self.health.try_set(Some(h));
                    self.check_failed.try_set(false);
                }
                Err(_) => {
                    self.check_failed.try_set(true);
                }
            }
            self.checking.try_set(false);
        });
    }

    pub(super) fn tz(self) -> String {
        self.site.with(|s| s.tz.clone())
    }

    /// Seen from outside, the home computer is offline (the server's last word).
    pub(super) fn offline(self) -> bool {
        self.health.with(|h| h.as_ref().is_some_and(|h| !h.agent_online))
    }

    /// Why an owner action can't be done now, if it can't: (not connected, home offline).
    pub(super) fn blocked(self, ctx: Ctx) -> Option<bool> {
        if !ctx.connected.get() {
            Some(true)
        } else if self.offline() {
            Some(false)
        } else {
            None
        }
    }
}

/// A reply's error, as the end of "Couldn't approve: …".
pub(super) fn reason(e: &str) -> String {
    let l = e.to_lowercase();
    if l.contains("offline") && (l.contains("agent") || l.contains("home")) {
        "the home is offline".into()
    } else if l == "disconnected" {
        "the connection was lost".into()
    } else if l.contains("owner password") || l.contains("owner session") || l.contains("log in") {
        "your owner login has ended; log in again".into()
    } else {
        let mut c = e.trim_end_matches('.').chars();
        c.next().map_or_default(|f| f.to_lowercase().chain(c).collect())
    }
}

/// Focus what `sel` finds on the page, without scrolling; false if nothing matched.
pub(super) fn focus(sel: &str) -> bool {
    let found = util::window().document().and_then(|d| d.query_selector(sel).ok().flatten()).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
    let Some(e) = found else { return false };
    let o = web_sys::FocusOptions::new();
    o.set_prevent_scroll(true);
    let _ = e.focus_with_options(&o);
    true
}

/// What finds a camera's card (the button that opens it).
pub(super) fn card_sel(id: &str) -> String {
    format!("button.cam[data-cam=\"{id}\"]")
}

/// The page matches this media query.
pub(super) fn mq(q: &str) -> bool {
    util::window().match_media(q).ok().flatten().is_some_and(|m| m.matches())
}

/// The person asked for less motion.
pub(super) fn calm() -> bool {
    mq("(prefers-reduced-motion: reduce)")
}

/// The page is in view (not a hidden tab or a locked phone).
pub(super) fn visible() -> bool {
    util::window().document().is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Visible)
}

/// This address in place of the page's own, without a new history entry.
pub(super) fn replace_url(url: &str) {
    let _ = util::window().history().and_then(|h| h.replace_state_with_url(&JsValue::NULL, "", Some(url)));
}

fn push_url(url: &str) {
    let _ = util::window().history().and_then(|h| h.push_state_with_url(&JsValue::NULL, "", Some(url)));
}

/// Back (or forward) this many history entries.
fn history_go(delta: i32) {
    let _ = util::window().history().and_then(|h| h.go_with_delta(delta));
}

/// The address's `#…` part.
fn hash() -> String {
    util::window().location().hash().unwrap_or_default()
}

/// A page notice (SYSTEM §16): its tone ("ok", "info", "warn", "danger"), line 1, line 2, and
/// a button.
pub(super) fn notice(tone: &'static str, title: String, line: impl Into<String>, action: Option<(&'static str, Callback<()>)>) -> impl IntoView {
    let line = line.into();
    view! {
        <div class=format!("notice {tone}")>
            <div class="text">
                <p class="l1">{title}</p>
                {(!line.is_empty()).then(|| view! { " "<p class="l2">{line}</p> })}
            </div>
            {action.map(|(label, f)| view! { <button class="quiet" on:click=move |_| f.run(())>{label}</button> })}
        </div>
    }
}

/// [`focus`], once the page has drawn its latest change.
pub(super) fn focus_soon(sel: impl Into<String>) {
    let sel = sel.into();
    request_animation_frame(move || {
        focus(&sel);
    });
}

/// Connect to whoever serves this page: the home's agent (no login to watch), or the server (the
/// owner's login). On failure: whether this is the agent's page (when known), and why.
async fn connect() -> Result<(Rc<Client>, bool), (Option<bool>, String)> {
    let me = util::fetch_text("/api/me", None).await.map_err(|e| (None, e))?;
    let me: serde_json::Value = serde_json::from_str(&me).map_err(|e| (None, e.to_string()))?;
    // a page served by the agent itself (LAN, no server): its socket, no login needed to watch
    let lan = me["lan"].as_bool().unwrap_or(false);
    if !lan && !me["owner"].as_bool().unwrap_or(false) {
        return Err((Some(false), "login".into()));
    }
    let (link, inc) = Link::server().await.map_err(|e| (Some(lan), e))?;
    Ok((Client::start(link, inc, "").await.map_err(|e| (Some(lan), e))?, lan))
}

#[component]
pub fn Watch() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let ctx = Ctx {
        client: RwSignal::new_local(None),
        pics: Pics::new(),
        frame,
        owner: RwSignal::new(false),
        lan: RwSignal::new(false),
        connected: RwSignal::new(false),
        sites: RwSignal::new(vec![]),
        loaded: RwSignal::new(false),
        listed: RwSignal::new(0),
        listed_at: RwSignal::new(0),
        connects: RwSignal::new(0),
        now: RwSignal::new(util::now_ms()),
        drafts: RwSignal::new(HashMap::new()),
    };
    provide_context(ctx);
    let need_login = RwSignal::new(false);
    // the first connection is taking a while
    let slow = RwSignal::new(false);
    let conn = Connection { ctx, need_login, generation: StoredValue::new(0), lan_page: StoredValue::new(None), open_panel: StoredValue::new(None) };
    conn.start();
    spawn_local(async move {
        util::sleep(1000).await;
        slow.try_set(true);
    });
    let ticker = util::Interval::new(30_000, move || {
        ctx.now.try_set(util::now_ms());
    });
    let ticker = StoredValue::new_local(Some(ticker));
    let panel = owner_control(ctx, &conn);
    on_cleanup(move || {
        frame.banner.set(None);
        ticker.set_value(None);
        conn.stop();
        if let Some(d) = util::window().document() {
            d.set_title("homecam");
        }
    });
    let screen = Screen::new(ctx, need_login);
    home_title(ctx, screen.open);
    let open = Callback::new(move |pick: Pick| screen.open(pick));
    let show = Callback::new(move |(home, w): (HomeCtx, Wanted)| screen.show(home, w));
    let nav = screen.nav();
    let several = Memo::new(move |_| ctx.sites.with(Vec::len) != 1);
    let logged_in = Callback::new(move |()| {
        panel.set(false);
        ctx.owner.set(true);
        frame.banner.update(|b| {
            if b.as_ref().is_some_and(|b| b.tone == Tone::Info) {
                *b = None;
            }
        });
        frame.say("Logged in as the owner.", false);
        focus_soon(if screen.open.with_untracked(Option::is_some) { "#cam-title" } else { "#page-title" });
    });
    let close_panel = Callback::new(move |()| {
        panel.set(false);
        focus_soon("#owner-btn");
    });
    let close_notice = Callback::new(move |()| {
        screen.notice.set(None);
        focus_soon("#page-title");
    });
    view! {
        // the owner's log-in panel, above whichever screen shows
        <Show when=move || panel.get() && !ctx.owner.get()>
            <Login lan=true on_done=logged_in on_cancel=close_panel />
        </Show>
        <div class="overview" style:display=move || if screen.open.with(Option::is_some) { "none" } else { "" }>
            <Show when=move || need_login.get()>
                <Login lan=false on_done=Callback::new(move |()| conn.start()) />
            </Show>
            <Show when=move || !need_login.get() && !ctx.loaded.get()>
                <Skeleton connecting=Signal::derive(move || slow.get() && frame.banner.with(Option::is_none)) />
            </Show>
            <Show when=move || ctx.loaded.get() && several.get()>
                <h1 id="page-title" tabindex="-1">"Your homes"</h1>
            </Show>
            {move || screen.notice.get().map(|(tone, l1, l2)| notice(tone, l1, l2, Some(("OK", close_notice))))}
            <Show when=move || ctx.loaded.get() && ctx.sites.with(Vec::is_empty)>
                <div class="empty">
                    <h2>"No home linked yet"</h2>
                    <p>"Install the homecam program on a computer at home and link it to this server. Its cameras will show here."</p>
                </div>
            </Show>
            <For each=move || ctx.sites.get() key=|s| s.id.clone() let:site>
                <Home site=site several=several open=open wanted=screen.wanted show=show />
            </For>
        </div>
        {move || screen.open.get().map(|(home, id, day)| view! { <CamView home=home id=id day=day nav=nav /> })}
    }
}

/// The top bar's owner control: "Owner log in" opens the log-in panel (its state is returned),
/// "Log out" ends the owner's session.
fn owner_control(ctx: Ctx, conn: &Connection) -> RwSignal<bool> {
    let conn = *conn;
    let (frame, need_login) = (ctx.frame, conn.need_login);
    let panel = RwSignal::new(false);
    let logging_out = RwSignal::new(false);
    Effect::new(move |_| {
        let ctl = if need_login.get() || !ctx.loaded.get() {
            OwnerCtl::None
        } else if ctx.owner.get() {
            OwnerCtl::Owner { busy: logging_out.get() }
        } else if ctx.lan.get() {
            OwnerCtl::LogIn { open: panel.get() }
        } else {
            OwnerCtl::None
        };
        frame.owner.set(ctl);
    });
    let log_out = move || {
        if ctx.lan.get_untracked() {
            if let Some(c) = ctx.client.get_untracked() {
                util::local_set(&lan_session_key(&c), "");
            }
            ctx.owner.set(false);
            frame.say("Logged out.", false);
            focus_soon("#owner-btn");
            // a new session, without the owner's
            conn.restart();
            return;
        }
        logging_out.set(true);
        spawn_local(async move {
            match util::fetch_text("/api/logout", Some("{}")).await {
                Ok(_) => {
                    conn.stop();
                    ctx.owner.set(false);
                    ctx.loaded.set(false);
                    ctx.sites.set(vec![]);
                    need_login.set(true);
                    frame.banner.set(None);
                    frame.say("Logged out.", false);
                }
                Err(e) => frame.banner.set(Some(Banner::new(Tone::Danger, format!("⚠ Couldn't log out: {}. Try again.", reason(&e)), ""))),
            }
            logging_out.try_set(false);
        });
    };
    frame.owner_click.set(Some(Callback::new(move |()| {
        if ctx.owner.get_untracked() {
            log_out();
        } else {
            panel.update(|o| *o = !*o);
            if panel.get_untracked() {
                util::window().scroll_to_with_x_and_y(0.0, 0.0);
            }
        }
    })));
    // "Your owner login has ended": its Log in opens the panel
    conn.open_panel.set_value(Some(Callback::new(move |()| {
        frame.banner.set(None);
        panel.set(true);
    })));
    on_cleanup(move || {
        frame.owner.set(OwnerCtl::None);
        frame.owner_click.set(None);
    });
    panel
}

/// A camera, with its home.
pub(super) type Pick = (HomeCtx, String);

/// What the address asks for: `#camera=<id>[&day=YYYY-MM-DD][&settings]`: (id, day, settings).
type Wanted = (String, Option<String>, bool);

fn address() -> Option<Wanted> {
    let hash = hash();
    let (mut id, mut day, mut settings) = (None, None, false);
    for part in hash.trim_start_matches('#').split('&') {
        match part.split_once('=') {
            Some(("camera", v)) if !v.is_empty() => id = Some(v.to_string()),
            Some(("day", v)) => day = Some(v.to_string()),
            None if part == "settings" => settings = true,
            _ => {}
        }
    }
    Some((id?, day, settings))
}

/// The tab's title: the home's name, while no camera is open (the camera view sets its own, and
/// the camera list's refresh must not undo it).
fn home_title(ctx: Ctx, open: RwSignal<Option<(HomeCtx, String, Option<String>)>>) {
    Effect::new(move |_| {
        if open.with(Option::is_some) {
            return;
        }
        let t = ctx.sites.with(|s| match s.as_slice() {
            [one] => format!("{} · homecam", one.name),
            [] => "homecam".into(),
            _ => "Your homes · homecam".into(),
        });
        if let Some(d) = util::window().document() {
            d.set_title(&t);
        }
    });
}

/// The camera screens over the overview: a camera's view, and its settings in front of it. Each
/// has its address and history entry: the phone's back gesture (and the browser's back button)
/// goes back a screen, and a reload or a link opens the same one.
#[derive(Clone, Copy)]
struct Screen {
    ctx: Ctx,
    /// the camera shown: its home, id, and the day the address asked for
    open: RwSignal<Option<(HomeCtx, String, Option<String>)>>,
    settings: RwSignal<bool>,
    /// history entries this page pushed under the overview's: (the camera's, its settings')
    pushed: StoredValue<(bool, bool)>,
    /// the overview's scroll, and the camera opened from it
    came_from: StoredValue<(f64, String)>,
    /// a camera the address asked for, until its home shows (Home opens it)
    wanted: RwSignal<Option<Wanted>>,
    /// the overview's page notice: (tone, line 1, line 2)
    notice: RwSignal<Option<(&'static str, String, String)>>,
}

impl Screen {
    fn new(ctx: Ctx, need_login: RwSignal<bool>) -> Self {
        let s = Self {
            ctx,
            open: RwSignal::new(None),
            settings: RwSignal::new(false),
            pushed: StoredValue::new((false, false)),
            came_from: StoredValue::new((0.0, String::new())),
            wanted: RwSignal::new(address()),
            notice: RwSignal::new(None),
        };
        // back and forward: the screens follow the address
        let popped = window_event_listener(leptos::ev::popstate, move |_| match address() {
            None if s.open.with_untracked(Option::is_some) => s.close(),
            None => {}
            Some((id, _, set)) if s.open.with_untracked(|o| o.as_ref().is_some_and(|o| o.1 == id)) => {
                s.pushed.update_value(|p| p.1 = set);
                s.settings.set(set && ctx.owner.get_untracked());
            }
            Some(w) => {
                s.pushed.set_value((true, w.2));
                s.wanted.set(Some(w));
            }
        });
        on_cleanup(move || popped.remove());
        // a camera the address asked for that no home has
        Effect::new(move |_| {
            let Some(id) = s.wanted.with(|w| w.as_ref().map(|w| w.0.clone())) else { return };
            if !ctx.loaded.get() {
                return;
            }
            if !ctx.sites.with(|v| v.iter().any(|h| h.cameras.iter().any(|c| c.id == id && !c.pending))) {
                s.wanted.set(None);
                replace_url("/watch");
                s.notice.set(Some(("info", "That camera isn't in this home any more.".into(), String::new())));
            }
        });
        // logged out from outside: the login replaces every screen
        Effect::new(move |_| {
            if need_login.get() && s.open.with_untracked(Option::is_some) {
                s.open.set(None);
                s.settings.set(false);
                s.pushed.set_value((false, false));
                replace_url("/watch");
            }
        });
        // the owner's login gone: the settings screen closes
        Effect::new(move |_| {
            if !ctx.owner.get() && s.settings.get_untracked() {
                s.close_settings();
            }
        });
        s
    }

    /// What the camera view calls to move between screens.
    fn nav(self) -> Nav {
        Nav {
            settings: self.settings,
            back: Callback::new(move |()| self.back()),
            open_settings: Callback::new(move |()| self.open_settings()),
            close_settings: Callback::new(move |()| self.close_settings()),
            removed: Callback::new(move |name: String| self.removed(&name)),
        }
    }

    /// From a card.
    fn open(self, (home, id): Pick) {
        self.came_from.set_value((util::window().scroll_y().unwrap_or(0.0), id.clone()));
        push_url(&format!("#camera={id}"));
        self.pushed.set_value((true, false));
        self.notice.set(None);
        self.settings.set(false);
        self.open.set(Some((home, id, None)));
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    /// What the address asked for, once its home shows.
    fn show(self, home: HomeCtx, (id, day, set): Wanted) {
        let set = set && self.ctx.owner.get_untracked();
        if !set {
            let day = day.as_ref().map_or_default(|d| format!("&day={d}"));
            replace_url(&format!("#camera={id}{day}"));
        }
        self.notice.set(None);
        self.settings.set(set);
        self.open.set(Some((home, id, day)));
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    /// Back to the overview, where it was.
    fn close(self) {
        self.open.set(None);
        self.settings.set(false);
        self.pushed.set_value((false, false));
        let (y, id) = self.came_from.get_value();
        self.came_from.set_value((0.0, String::new()));
        request_animation_frame(move || {
            util::window().scroll_to_with_x_and_y(0.0, y);
            if !focus(&card_sel(&id)) && !focus("button.cam, .cam.waiting .approve") {
                focus("#page-title");
            }
        });
        // a rename made in the camera's settings shows at once
        self.ctx.refresh();
    }

    /// "‹ Cameras"
    fn back(self) {
        if self.pushed.get_value().0 {
            history_go(-1);
        } else {
            replace_url("/watch");
            self.close();
        }
    }

    fn open_settings(self) {
        push_url(&format!("{}&settings", hash()));
        self.pushed.update_value(|p| p.1 = true);
        self.settings.set(true);
    }

    fn close_settings(self) {
        if self.pushed.get_value().1 {
            history_go(-1);
        } else {
            replace_url(&hash().replace("&settings", ""));
            self.settings.set(false);
        }
    }

    /// The camera was removed from its settings: the overview says so.
    fn removed(self, name: &str) {
        self.ctx.frame.say(format!("{name} removed."), false);
        self.came_from.update_value(|c| c.1.clear());
        let (cam, set) = self.pushed.get_value();
        if cam {
            history_go(-1 - i32::from(set));
        } else {
            replace_url("/watch");
            self.close();
        }
        self.notice.set(Some(("ok", format!("{name} was removed."), "To bring it back, approve it again when it asks to join.".into())));
    }
}

/// The page while it first connects: the layout's shapes, pulsing.
#[component]
fn Skeleton(connecting: Signal<bool>) -> impl IntoView {
    view! {
        <div class="skeleton" aria-hidden="true">
            <div class="sk sk-title"></div>
            <p class="hint connecting" class:hidden=move || !connecting.get()>"Connecting…"</p>
            <div class="sk sk-status"></div>
            <div class="cams">
                {(0..3).map(|i| view! {
                    <div class="sk-card" class:third=i == 2>
                        <div class="sk sk-pic"></div>
                        <div class="sk sk-line"></div>
                        <div class="sk sk-line short"></div>
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}

/// One home: its name, its status, a camera waiting to join, the cameras, the owner's settings.
#[component]
fn Home(site: SiteInfo, several: Memo<bool>, open: Callback<Pick>, wanted: RwSignal<Option<Wanted>>, show: Callback<(HomeCtx, Wanted)>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = site.id.clone();
    let site = Memo::new(move |prev: Option<&SiteInfo>| ctx.sites.with(|v| v.iter().find(|s| s.id == id).cloned()).or_else(|| prev.cloned()).unwrap_or_else(|| site.clone()));
    let home = HomeCtx { site, health: RwSignal::new(None), checking: RwSignal::new(false), check_failed: RwSignal::new(false) };
    // a camera of this home the address asked for opens
    Effect::new(move |_| {
        let Some(w) = wanted.get() else { return };
        if site.with(|s| s.cameras.iter().any(|c| c.id == w.0 && !c.pending)) {
            wanted.set(None);
            show.run((home, w));
        }
    });
    // health: on each connect, then every minute while the page is in view
    Effect::new(move |_| {
        ctx.connects.track();
        home.load_health(ctx);
    });
    let timer = util::Interval::new(60_000, move || {
        if visible() {
            home.load_health(ctx);
        }
    });
    let timer = StoredValue::new_local(Some(timer));
    on_cleanup(move || timer.set_value(None));

    // approved cameras online, then offline (by name), then the ones waiting to join
    let order = Memo::new(move |_| {
        site.with(|s| {
            let mut v: Vec<_> = s.cameras.iter().map(|c| ((c.pending, !c.online, c.name.to_lowercase()), c.id.clone())).collect();
            v.sort();
            v.into_iter().map(|(_, id)| id).collect::<Vec<_>>()
        })
    });
    let waiting = Memo::new(move |_| site.with(|s| s.cameras.iter().filter(|c| c.pending).map(|c| c.name.clone()).collect::<Vec<_>>()));
    let section = NodeRef::<leptos::html::Section>::new();
    let review = move |_| {
        let Some(s) = section.get_untracked() else { return };
        let Ok(Some(card)) = s.query_selector(".cam.waiting") else { return };
        let o = web_sys::ScrollIntoViewOptions::new();
        o.set_block(web_sys::ScrollLogicalPosition::Center);
        o.set_behavior(if calm() { web_sys::ScrollBehavior::Auto } else { web_sys::ScrollBehavior::Smooth });
        card.scroll_into_view_with_scroll_into_view_options(&o);
        if let Ok(Some(b)) = card.query_selector(".approve")
            && let Ok(b) = b.dyn_into::<web_sys::HtmlElement>()
        {
            let f = web_sys::FocusOptions::new();
            f.set_prevent_scroll(true);
            let _ = b.focus_with_options(&f);
        }
    };
    view! {
        <section class="home" node_ref=section>
            {move || if several.get() {
                view! { <h2 class="home-name">{move || site.with(|s| s.name.clone())}</h2> }.into_any()
            } else {
                view! { <h1 id="page-title" tabindex="-1">{move || site.with(|s| s.name.clone())}</h1> }.into_any()
            }}
            <StatusCard home=home />
            {move || (ctx.owner.get() && !waiting.with(Vec::is_empty)).then(|| view! {
                <div class="notice warn">
                    <div class="text">
                        <p class="l1">{move || match waiting.get().as_slice() {
                            [one] => format!("{one} wants to join."),
                            all => format!("{} new cameras want to join.", all.len()),
                        }}</p>
                        " "
                        <p class="l2">"Only approve a camera you just set up."</p>
                    </div>
                    <button class="secondary" on:click=review>"Review"</button>
                </div>
            })}
            <div class="cams">
                <For each=move || order.get() key=Clone::clone let:id>
                    <CamTile home=home id=id open=open />
                </For>
            </div>
            <Show when=move || site.with(|s| s.cameras.is_empty())>
                <div class="empty">
                    <h2>"No cameras yet"</h2>
                    <p>"Turn an old phone or laptop into a camera: open this app on it, at home, and choose “Use this device as a camera”."</p>
                    <a class="button secondary" href="/camera">"Use this device as a camera"</a>
                </div>
            </Show>
            <Show when=move || ctx.owner.get()>
                <div class="home-settings">
                    <h2>"Home settings"</h2>
                    <VideoKept home=home />
                </div>
            </Show>
        </section>
    }
}

/// The page's connection to its store, kept up: connect, follow the cameras, reconnect, and say
/// in the banner what goes wrong.
#[derive(Clone, Copy)]
struct Connection {
    ctx: Ctx,
    need_login: RwSignal<bool>,
    /// a newer connection loop ends an older one (and leaving the page ends both)
    generation: StoredValue<u32>,
    /// whether the agent serves this page, once known
    lan_page: StoredValue<Option<bool>>,
    open_panel: StoredValue<Option<Callback<()>>>,
}

impl Connection {
    fn start(self) {
        self.generation.update_value(|g| *g += 1);
        spawn_local(self.run(self.generation.get_value()));
    }

    fn stop(self) {
        self.generation.update_value(|g| *g += 1);
        if let Some(c) = self.ctx.client.try_get_untracked().flatten() {
            c.close();
        }
        self.ctx.client.try_set(None);
        self.ctx.connected.try_set(false);
    }

    /// A new session in place of this one, quietly (what shows stays).
    fn restart(self) {
        let old = self.ctx.client.get_untracked();
        self.start();
        if let Some(c) = old {
            c.close();
        }
    }

    fn banner(self, b: Option<Banner>) {
        self.ctx.frame.banner.try_set(b);
    }

    async fn run(self, mine: u32) {
        let current = move || self.generation.try_get_value() == Some(mine);
        let ctx = self.ctx;
        let (mut backoff, mut had_lan, mut lost) = (2_000, false, false);
        while current() {
            match connect().await {
                Ok((c, lan)) => {
                    if !current() {
                        c.close();
                        return;
                    }
                    backoff = 2_000;
                    had_lan |= lan;
                    self.lan_page.set_value(Some(lan));
                    let (owner, ended) = is_owner(&c).await;
                    ctx.lan.set(lan);
                    ctx.owner.set(owner);
                    self.need_login.set(false);
                    ctx.client.set(Some(c.clone()));
                    ctx.connected.set(true);
                    if ended {
                        let mut b = Banner::new(Tone::Info, "Your owner login has ended. Log in again to make changes.", "");
                        let ok = Callback::new(move |()| ctx.frame.banner.set(None));
                        if let Some(open) = self.open_panel.get_value() {
                            b.actions.push(("Log in", open));
                        }
                        b.actions.push(("OK", ok));
                        self.banner(Some(b));
                    } else if lost {
                        self.banner(Some(Banner::new(Tone::Ok, "Connected again.", "")));
                        spawn_local(async move {
                            util::sleep(3_000).await;
                            ctx.frame.banner.try_update(|b| {
                                if b.as_ref().is_some_and(|b| b.tone == Tone::Ok) {
                                    *b = None;
                                }
                            });
                        });
                    } else if ctx.frame.banner.with_untracked(|b| b.as_ref().is_some_and(|b| b.tone != Tone::Info)) {
                        self.banner(None);
                    }
                    // homes already shown reload their health; new ones load it as they come
                    ctx.connects.update(|n| *n += 1);
                    ctx.reload().await;
                    // cameras come and go: the list follows
                    let mut n = 0;
                    while current() && !c.closed.get() {
                        util::sleep(1_000).await;
                        n += 1;
                        if n % 20 == 0 {
                            ctx.refresh();
                        }
                    }
                    if current() {
                        lost = true;
                        ctx.connected.set(false);
                        self.banner(Some(Banner::new(Tone::Warn, "Connection lost. Reconnecting…", "")));
                    }
                }
                Err((_, e)) if e == "login" && !had_lan => {
                    self.banner(None);
                    self.need_login.set(true);
                    return;
                }
                Err((lan, e)) => {
                    // the home's agent is gone for now: keep trying it often (where the server
                    // answers, the owner can also log in to watch through it)
                    self.need_login.set(e == "login");
                    let lan = lan.or_else(|| self.lan_page.get_value()).unwrap_or(false);
                    self.banner(Some(if lan {
                        let more = if lost { "Check that it's on. This page updates by itself when it's back." } else { "Check that it's on and connected to the Wi-Fi. This page updates by itself." };
                        Banner::new(Tone::Danger, "The home computer isn't answering. Trying again…", more)
                    } else {
                        leptos::logging::log!("connect: {e}");
                        Banner::new(Tone::Warn, "Can't reach homecam right now. Trying again…", "Check your internet. This page updates by itself.")
                    }));
                    util::sleep(backoff).await;
                    backoff = (backoff * 2).min(if lan { 10_000 } else { 30_000 });
                }
            }
        }
    }
}

/// Is this session the owner's? Through the server, its login; on the agent's page, the owner
/// session this browser kept (forgotten once it no longer works: then the second answer is
/// true, the login has ended).
async fn is_owner(c: &Client) -> (bool, bool) {
    if matches!(&*c.welcome.borrow(), Some(proto::Msg::Welcome { owner: true, .. })) {
        return (true, false);
    }
    if !c.is_lan() {
        return (false, false);
    }
    let Some(token) = util::local_get(&lan_session_key(c)).filter(|t| !t.is_empty()) else { return (false, false) };
    let ok = c.act(Action::Resume { token }).await.is_ok();
    if !ok {
        util::local_set(&lan_session_key(c), "");
    }
    (ok, !ok)
}

/// The owner's password: on the home Wi-Fi a panel opened from the top bar (`lan`), from
/// outside the page itself (with the code, if two-step login is on).
#[component]
fn Login(lan: bool, on_done: Callback<()>, #[prop(optional)] on_cancel: Option<Callback<()>>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (pw, set_pw) = signal(String::new());
    let (code, set_code) = signal(String::new());
    let (err, set_err) = signal(String::new());
    let busy = RwSignal::new(false);
    let input = NodeRef::<leptos::html::Input>::new();
    if lan {
        // opened from the top bar: straight to the password
        request_animation_frame(move || {
            if let Some(i) = input.get_untracked() {
                let _ = i.focus();
            }
        });
    }
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let r = if lan {
                match ctx.client.get_untracked() {
                    Some(c) => c.act_for(Action::Login { password: pw.get_untracked() }).await.map(|token| {
                        if let Some(t) = token.as_str() {
                            util::local_set(&lan_session_key(&c), t);
                        }
                    }),
                    None => Err("disconnected".into()),
                }
            } else {
                let body = serde_json::json!({ "password": pw.get_untracked(), "code": code.get_untracked() }).to_string();
                util::fetch_text("/api/login", Some(&body)).await.map(|_| ())
            };
            busy.try_set(false);
            match r {
                Ok(()) => {
                    set_err.set(String::new());
                    set_pw.set(String::new());
                    on_done.run(());
                }
                Err(e) => {
                    let wrong = e.starts_with("wrong password");
                    set_err.set(if let Some(wait) = e.strip_prefix("too many wrong tries: wait ") {
                        format!("⚠ Too many wrong tries. Wait {wait}, then try again.")
                    } else if !wrong {
                        format!("⚠ Couldn't log in: {}. Try again.", reason(&e))
                    } else if lan {
                        "⚠ That password didn't work. After 5 wrong tries, wait a few minutes before trying again.".into()
                    } else {
                        "⚠ That password or code didn't work. After 5 wrong tries, wait a few minutes before trying again.".into()
                    });
                    if wrong {
                        set_pw.set(String::new());
                        if let Some(i) = input.get_untracked() {
                            let _ = i.focus();
                        }
                    }
                }
            }
        });
    };
    let cancel = move || {
        set_pw.set(String::new());
        set_err.set(String::new());
        if let Some(f) = on_cancel {
            f.run(());
        }
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" && on_cancel.is_some() {
            cancel();
        }
    };
    let invalid = move || if err.with(String::is_empty) { "false" } else { "true" };
    view! {
        <form class="panel login" on:submit=submit on:keydown=keys novalidate>
            <h2>"Owner log in"</h2>
            <p class="hint">{if lan { "The owner can approve new cameras and choose where video is kept." } else { "Log in to watch your home from anywhere." }}</p>
            <div class="field">
                <label for="owner-pw">"Owner password"</label>
                <input id="owner-pw" node_ref=input type="password" autocomplete="current-password" aria-invalid=invalid aria-describedby="owner-err"
                    prop:value=pw on:input=move |e| set_pw.set(event_target_value(&e)) />
            </div>
            {(!lan).then(|| view! {
                <div class="field">
                    <label for="owner-code">"Code"</label>
                    <input id="owner-code" inputmode="numeric" autocomplete="one-time-code" aria-describedby="owner-code-hint"
                        prop:value=code on:input=move |e| set_code.set(event_target_value(&e)) />
                    <p class="hint" id="owner-code-hint">"Only if two-step login is on."</p>
                </div>
            })}
            <p class="field-error" id="owner-err" role="alert">{err}</p>
            <div class="actions">
                <button type="submit" disabled=busy aria-busy=move || if busy.get() { "true" } else { "false" }>{move || if busy.get() { "Logging in…" } else { "Log in" }}</button>
                {on_cancel.map(|_| view! { <button type="button" class="quiet" on:click=move |_| cancel()>"Cancel"</button> })}
            </div>
        </form>
    }
}

/// Where this browser keeps its owner session with a home's agent.
fn lan_session_key(c: &Client) -> String {
    format!("hc_owner:{}", c.site())
}
