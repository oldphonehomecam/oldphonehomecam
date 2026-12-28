//! Watching: on the home network straight from the home computer (anyone may watch; changes need the
//! owner password), from anywhere else through the server (the owner, logged in).
//! The home overview (each home's status, its cameras, the owner's jobs), and a camera's view.

#![allow(clippy::large_types_passed_by_value, reason = "Ctx is a Copy handle of signals, moved into each closure")]

use crate::locales::{fill, w};

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use domain::{Health, HomeInfo, Ms};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use protocol::{Action, Query};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};

mod account;
pub(crate) mod auth;
mod camera;
mod computers;
mod day;
mod health;
pub(crate) mod icon;
pub(crate) mod login;
mod pair;
mod parts;
mod passkeys;
mod place;
mod playbar;
mod prefs;
mod recap;
mod saved;
mod settings;
mod talk;
mod time;
mod view;
mod wifi;

use crate::cache;
use crate::client::Client;
use crate::layer::Layer;
use crate::net::{self, Link};
use crate::util::{self, Res};
use crate::{Banner, Frame, OwnerCtl, Tone};

pub use self::prefs::SettingsPage;

use self::camera::{JoinRequests, Tile};
use self::computers::ComputerAsks;
use self::day::{DayStrip, DayVideos, Hours, Vid, Videos};
use self::health::{Checks, ChecksSheet, Sentence};
use self::login::{LoginPage, OwnerPanel};
use self::pair::{AddCameraModal, FirstCamera};
use self::parts::{Header, HomeControl, day_title};
use self::place::PlaceQuestions;
use self::recap::{DayPage, RecapLine, Recaps};
use self::settings::Gone;
use self::time::{DAY, midnight, stamp};
use self::view::{CameraView, Nav};

pub(super) const READ_ONLY_GRACE_SECS: u64 = 30 * 86_400;

pub(super) fn blob_url(bytes: &[u8], mime: &str) -> Option<String> {
    let arr = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let o = web_sys::BlobPropertyBag::new();
    o.set_type(mime);
    let b = web_sys::Blob::new_with_u8_array_sequence_and_options(&arr, &o).ok()?;
    web_sys::Url::create_object_url_with_blob(&b).ok()
}

/// The page's connection with its store (none until connected).
pub(super) type ClientSig = RwSignal<Option<Rc<Client>>, LocalStorage>;

/// Pictures by hash, as object URLs, and each camera's newest one (its card's).
#[derive(Clone, Copy)]
pub(super) struct Pics {
    by_hash: StoredValue<HashMap<String, String>, LocalStorage>,
    /// newest still hash per camera id (so superseded card blob URLs can be revoked cleanly)
    latest_hash: StoredValue<HashMap<String, String>, LocalStorage>,
    /// by camera id: its URL and when it was taken
    pub latest: RwSignal<HashMap<String, (String, Ms)>>,
}

impl Pics {
    fn new() -> Self {
        Self { by_hash: StoredValue::new_local(HashMap::new()), latest_hash: StoredValue::new_local(HashMap::new()), latest: RwSignal::new(HashMap::new()) }
    }

    pub(super) async fn url_res(self, c: &Client, hash: &str) -> Res<String> {
        if let Some(u) = self.by_hash.with_value(|m| m.get(hash).cloned()) {
            return Ok(u);
        }
        let b = c.fetch(hash).await?;
        let u = blob_url(&b, "image/jpeg").ok_or_else(|| "cannot make image".to_string())?;
        self.by_hash.update_value(|m| {
            m.insert(hash.into(), u.clone());
        });
        Ok(u)
    }

    pub(super) async fn url(self, c: &Client, hash: &str) -> Option<String> {
        self.url_res(c, hash).await.ok()
    }

    /// Record a camera's latest still URL and revoke any superseded still URL for that camera.
    pub(super) fn replace_latest(self, camera_id: &str, hash: &str, url: &str, at: Ms) {
        let old_hash = self.latest_hash.try_update_value(|m| {
            let prev = m.insert(camera_id.to_string(), hash.to_string());
            prev.filter(|p| p != hash)
        });
        self.latest.try_update(|m| {
            m.insert(camera_id.to_string(), (url.to_string(), at));
        });
        if let Some(Some(prev_h)) = old_hash {
            let still_used = self.latest_hash.try_with_value(|m| m.values().any(|v| v == &prev_h)).unwrap_or(false);
            if !still_used && let Some(Some(old_url)) = self.by_hash.try_update_value(|m| m.remove(&prev_h)) {
                let _ = web_sys::Url::revoke_object_url(&old_url);
            }
        }
    }

    /// Let every picture go (on log-out).
    fn revoke_all(self) {
        self.latest.try_update(HashMap::clear);
        self.latest_hash.try_update_value(HashMap::clear);
        if let Some(map) = self.by_hash.try_update_value(std::mem::take) {
            for (_, u) in map {
                let _ = web_sys::Url::revoke_object_url(&u);
            }
        }
    }
}

/// Cloud account plan & capability flags read from `/api/me`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct AccountInfo {
    pub plan: String,
    pub watch_enabled: bool,
    pub cloud_enabled: bool,
    pub retention_days: u32,
    pub storage_bytes: u64,
    pub read_only_since: Option<u64>,
    pub email: String,
    pub storage_used: u64,
    /// watched and downloaded this month, and the most the plan allows
    pub egress_used: u64,
    pub egress_bytes: u64,
    /// the account has a password (none: it logs in with passkeys only)
    pub has_password: bool,
    /// times as "2:05 PM"; none: this server can't change it
    pub hour12: Option<bool>,
}

impl AccountInfo {
    pub(super) fn from_me(me: &serde_json::Value) -> Self {
        let plan = me["plan"].as_str().unwrap_or("").to_string();
        let limits = &me["limits"];
        let watch_enabled = limits["watch_enabled"].as_bool().unwrap_or(true);
        let cloud_enabled = limits["cloud_enabled"].as_bool().unwrap_or(true);
        let retention_days = limits["retention_days"].as_u64().unwrap_or(0) as u32;
        let storage_bytes = limits["storage_bytes"].as_u64().unwrap_or(0);
        let read_only_since = me["read_only_since"].as_u64();
        let usage = |k: &str| me["usage"][k].as_u64().unwrap_or(0);
        Self {
            plan,
            watch_enabled,
            cloud_enabled,
            retention_days,
            storage_bytes,
            read_only_since,
            email: me["email"].as_str().unwrap_or_default().into(),
            storage_used: usage("storage_bytes"),
            egress_used: usage("egress_bytes"),
            egress_bytes: limits["egress_bytes"].as_u64().unwrap_or(0),
            has_password: me["has_password"].as_bool().unwrap_or(false),
            hour12: me["hour12"].as_bool(),
        }
    }

    pub(super) fn is_read_only(&self) -> bool {
        self.plan == "read_only"
    }

    pub(super) fn plan_title(&self) -> &'static str {
        match self.plan.as_str() {
            "plus" => w().watch.plus,
            "basic" => w().watch.basic,
            "read_only" => w().watch.read_only,
            _ => w().watch.free,
        }
    }
}

/// A camera just added from another Wi-Fi than its home's: is it in another place?
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) struct PlaceAsk {
    pub camera: String,
    pub name: String,
    /// another home on that same Wi-Fi
    #[serde(default)]
    pub like: Option<String>,
}

/// Server-reported home topology metadata from `GET /api/homes`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct HomeMeta {
    pub id: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub has_computer: bool,
    #[serde(default)]
    pub computer_connected: bool,
    #[serde(default)]
    pub direct_cameras_online: usize,
    /// where its daily recap is emailed; none when the server sends none
    #[serde(default)]
    pub recap_email: Option<String>,
    #[serde(default)]
    pub recap_email_on: bool,
    #[serde(default)]
    pub place_asks: Vec<PlaceAsk>,
    /// the cameras that may be moved to another home
    #[serde(default)]
    pub movable: Vec<String>,
}

impl HomeMeta {
    pub(super) fn is_cloud_only(&self) -> bool {
        self.mode == "cloud" && !self.has_computer
    }

    pub(super) fn is_hybrid_partial_offline(&self) -> bool {
        !self.is_cloud_only() && !self.computer_connected && self.direct_cameras_online > 0
    }
}

/// What the whole overview shares: the connection, the homes, and the page's state.
#[derive(Clone, Copy)]
pub(super) struct Ctx {
    pub client: ClientSig,
    pub pics: Pics,
    pub frame: Frame,
    pub owner: RwSignal<bool>,
    /// watching on the home Wi-Fi (the home computer's own page), not through the server
    pub lan: RwSignal<bool>,
    /// cloud plan limits & grace metadata from `/api/me`
    pub account: RwSignal<AccountInfo>,
    /// topology metadata per home id from `GET /api/homes`
    pub home_meta: RwSignal<HashMap<String, HomeMeta>>,
    /// true once a still fetch failed due to monthly viewing limit
    pub quota_hit: RwSignal<bool>,
    /// the page's connection is up; when it isn't, what shows is the last we saw
    pub connected: RwSignal<bool>,
    /// the page is opening: its first connection is on its way, and what shows is from last time
    pub starting: RwSignal<bool>,
    /// the list was read on this connection (not kept from before)
    pub fresh: RwSignal<bool>,
    pub homes: RwSignal<Vec<HomeInfo>>,
    /// the list was read at least once
    pub loaded: RwSignal<bool>,
    /// list reads so far (cards fetch newer pictures on each)
    pub listed: RwSignal<u32>,
    /// when the list was last read
    pub listed_at: RwSignal<Ms>,
    /// connections made so far (a reconnect reloads each home's health)
    pub connects: RwSignal<u32>,
    /// bumped whenever tab returns to visible
    pub vis_tick: RwSignal<u32>,
    /// ticks every 30 s: relative times follow it
    pub now: RwSignal<Ms>,
    /// a home without an owner password (its own page says): any device on the Wi-Fi may join
    pub no_owner: RwSignal<bool>,
    /// cameras let in a moment ago: they come back on their next try
    pub joined: RwSignal<HashSet<String>>,
    /// the cameras this page has seen connected without a break, and since when
    pub there: StoredValue<HashMap<String, Ms>>,
}

impl Ctx {
    pub(super) fn is_read_only(self) -> bool {
        !self.lan.get() && self.account.with(AccountInfo::is_read_only)
    }

    /// Read the homes and cameras again, and Cloud's word on each home, at the same time; false
    /// if that failed.
    pub(super) async fn reload(self) -> bool {
        let Some(c) = self.client.get_untracked() else { return false };
        let lan = self.lan.get_untracked();
        let metas = async { if lan { None } else { util::fetch_text("/api/homes", None).await.ok() } };
        let (list, metas) = futures::future::join(c.homes(), metas).await;
        // the one the account had first comes first
        let Ok(list) = list else { return false };
        cache::put("homes", &list);
        if let Some(rows) = metas.and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
            cache::put("homes", &rows);
            self.home_meta.try_set(home_metas(rows));
        }
        time::use_clock(list.first().is_some_and(|s| s.hour12));
        let now = util::now_ms();
        self.there.try_update_value(|t| {
            let on: HashSet<&String> = list.iter().flat_map(|s| &s.cameras).filter(|c| c.online).map(|c| &c.id).collect();
            t.retain(|id, _| on.contains(id));
            for id in on {
                t.entry(id.clone()).or_insert(now);
            }
        });
        self.homes.try_set(list);
        self.listed_at.try_set(util::now_ms());
        self.listed.try_update(|n| *n += 1);
        self.loaded.try_set(true);
        self.fresh.try_set(true);
        true
    }

    /// What this browser saw last time, until the server answers.
    fn restore(self) {
        let (Some((_, me)), Some((at, homes))) = (cache::get::<serde_json::Value>("me"), cache::get::<Vec<HomeInfo>>("homes")) else { return };
        if homes.is_empty() {
            return;
        }
        let lan = me["lan"].as_bool().unwrap_or(false);
        self.lan.set(lan);
        self.owner.set(!lan);
        self.account.set(AccountInfo::from_me(&me));
        if let Some((_, rows)) = cache::get("homes") {
            self.home_meta.set(home_metas(rows));
        }
        time::use_clock(homes.first().is_some_and(|s| s.hour12));
        self.homes.set(homes);
        self.listed_at.set(at);
        self.loaded.set(true);
    }

    /// Logged out: nothing of the homes stays, here or kept for next time.
    fn forget(self) {
        cache::clear();
        self.loaded.try_set(false);
        self.fresh.try_set(false);
        self.homes.try_set(vec![]);
        self.home_meta.try_set(HashMap::new());
        self.pics.revoke_all();
    }

    /// The connection, waiting for it while the page opens.
    pub(super) async fn client_soon(self) -> Option<Rc<Client>> {
        loop {
            if let Some(c) = self.client.try_get_untracked().flatten() {
                return Some(c);
            }
            if self.starting.try_get_untracked() != Some(true) {
                return None;
            }
            util::sleep(50).await;
        }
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

/// `GET /api/homes`, by home.
fn home_metas(rows: serde_json::Value) -> HashMap<String, HomeMeta> {
    let rows: Vec<HomeMeta> = serde_json::from_value(rows).unwrap_or_default();
    rows.into_iter().map(|r| (r.id.clone(), r)).collect()
}

/// One home as its parts see it: its listing (kept current) and its health.
#[derive(Clone, Copy)]
pub(super) struct HomeCtx {
    pub info: Memo<HomeInfo>,
    pub health: RwSignal<Option<Health>>,
    /// a health reload is on its way
    pub checking: RwSignal<bool>,
    /// the last health reload failed
    pub check_failed: RwSignal<bool>,
}

impl HomeCtx {
    /// The home `id` of the list, its health read on each connect, on coming back to the page,
    /// then every minute while the page is in view.
    pub(super) fn follow(ctx: Ctx, id: String) -> Self {
        let first = ctx.homes.with_untracked(|v| v.iter().find(|s| s.id == id).cloned()).unwrap_or_else(|| HomeInfo {
            id: id.clone(),
            name: String::new(),
            tz: String::new(),
            cameras: vec![],
            codecs: vec![],
            retention: domain::Retention::default(),
            cloud: false,
            hour12: false,
        });
        let info = Memo::new(move |prev: Option<&HomeInfo>| ctx.homes.with(|v| v.iter().find(|s| s.id == id).cloned()).or_else(|| prev.cloned()).unwrap_or_else(|| first.clone()));
        let home = Self { info, health: RwSignal::new(None), checking: RwSignal::new(false), check_failed: RwSignal::new(false) };
        // a camera that came or went shows on its card: the bell says the same
        let online = Memo::new(move |_| info.with(|s| s.cameras.iter().filter(|c| c.online).map(|c| c.id.clone()).collect::<Vec<_>>()));
        Effect::new(move |_| {
            ctx.connects.track();
            // read, not only tracked: a memo nobody read doesn't wake its followers
            online.with(|_| ());
            home.load_health(ctx);
        });
        Effect::new(move |_| {
            let ticks = ctx.vis_tick.get();
            if ticks > 0 && visible() {
                home.load_health(ctx);
            }
        });
        let timer = util::Interval::new(60_000, move || {
            if visible() {
                home.load_health(ctx);
            }
        });
        let timer = StoredValue::new_local(Some(timer));
        on_cleanup(move || timer.set_value(None));
        home
    }

    pub(super) fn load_health(self, ctx: Ctx) {
        let Some(c) = ctx.client.get_untracked() else { return };
        if !ctx.connected.get_untracked() {
            return;
        }
        let home_id = self.info.with_untracked(|s| s.id.clone());
        self.checking.set(true);
        spawn_local(async move {
            match c.query::<Health>(Query::Health { home_id }).await {
                Ok(h) => {
                    if ctx.lan.get_untracked() {
                        util::keep_others(h.computers.iter().flat_map(|c| &c.urls));
                    }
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
        self.info.with(|s| s.tz.clone())
    }

    pub(super) fn meta(self, ctx: Ctx) -> Option<HomeMeta> {
        let id = self.info.with(|s| s.id.clone());
        ctx.home_meta.with(|m| m.get(&id).cloned())
    }

    /// True when this is a cloud-only Cloud home (no home computer linked).
    pub(super) fn is_cloud_only(self, ctx: Ctx) -> bool {
        if ctx.lan.get() {
            return false;
        }
        if let Some(m) = self.meta(ctx) {
            return m.is_cloud_only();
        }
        self.health.with(|h| h.as_ref().is_some_and(|h| h.computer_online && h.computer_started == 0 && h.lan.is_empty()))
    }

    /// Count of online direct cloud cameras when a linked/hybrid home computer is offline.
    pub(super) fn hybrid_offline_cloud_cameras(self, ctx: Ctx) -> usize {
        if ctx.lan.get() || self.is_cloud_only(ctx) {
            return 0;
        }
        self.meta(ctx).map_or(0, |m| if m.is_hybrid_partial_offline() { m.direct_cameras_online } else { 0 })
    }

    /// A home made on the web with a home computer: from outside, our server answers for that computer
    /// and doesn't pass changes on. They are made at home.
    pub(super) fn fixed_from_here(self, ctx: Ctx) -> bool {
        !ctx.lan.get() && self.meta(ctx).is_some_and(|m| m.mode == "cloud" && m.has_computer)
    }

    /// Of a camera: whether that holds for it (those that record straight to the cloud are ours).
    pub(super) fn camera_fixed_from_here(self, ctx: Ctx, camera: &str) -> bool {
        self.fixed_from_here(ctx) && self.meta(ctx).is_none_or(|m| !m.movable.iter().any(|c| c == camera))
    }

    /// Seen from outside, the home computer is offline (the server's last word).
    pub(super) fn offline(self) -> bool {
        self.health.with(|h| h.as_ref().is_some_and(|h| !h.computer_online))
    }

    /// Why an owner action can't be done now, if it can't: (not connected, home offline).
    pub(super) fn blocked(self, ctx: Ctx) -> Option<bool> {
        if !ctx.connected.get() {
            Some(true)
        } else if !self.is_cloud_only(ctx) && self.offline() {
            Some(false)
        } else {
            None
        }
    }
}

/// A reply's error, as the end of "Couldn't approve: …".
pub(super) fn reason(e: &str) -> String {
    reason_words(e, false)
}

pub(super) fn reason_sentence(e: &str) -> String {
    fill(w().errors.sentence, &[("error", &reason_words(e, true))])
}

fn reason_words(e: &str, sentence: bool) -> String {
    // Older other computers send diagnostic text rather than structured error codes.
    let l = e.to_lowercase();
    if e == protocol::voice::BUSY {
        w().talk.already_playing.into()
    } else if e == crate::locales::en::WORDS.talk.sound_its_page_needs_a_tap {
        w().talk.sound_its_page_needs_a_tap.into()
    } else if e == crate::locales::en::WORDS.talk.sound_its_browser_couldnt_play_it {
        w().talk.sound_its_browser_couldnt_play_it.into()
    } else if l.contains("offline") && (l.contains("computer") || l.contains("home")) {
        if sentence { w().errors.home_offline } else { w().watch.the_home_is_offline }.into()
    } else if l == "disconnected" {
        if sentence { w().errors.connection_lost } else { w().watch.the_connection_was_lost }.into()
    } else if l.contains("owner password") || l.contains("owner login") || l.contains("log in") {
        if sentence { w().errors.owner_ended } else { w().watch.your_owner_login_has_ended }.into()
    } else {
        // Preserve the existing display of raw browser and other computer diagnostics.
        let mut c = e.trim_end_matches('.').chars();
        let Some(first) = c.next() else { return String::new() };
        if sentence { first.to_uppercase().chain(c).collect() } else { first.to_lowercase().chain(c).collect() }
    }
}

/// Focus what `sel` finds on the page, without scrolling; false if nothing matched.
pub(crate) fn focus(sel: &str) -> bool {
    let found = util::window().document().and_then(|d| d.query_selector(sel).ok().flatten()).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
    let Some(e) = found else { return false };
    let o = web_sys::FocusOptions::new();
    o.set_prevent_scroll(true);
    let _ = e.focus_with_options(&o);
    true
}

/// What finds a camera's card (the button that opens it).
pub(super) fn card_sel(id: &str) -> String {
    format!("button.tile[data-camera=\"{id}\"]")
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

/// Current `/watch` path + query (without `#...`), used when returning from `<CameraView>`.
fn watch_base_url() -> String {
    let search = util::window().location().search().unwrap_or_default();
    if search.is_empty() { "/watch".into() } else { format!("/watch{search}") }
}

/// A page notice (SYSTEM §16): its tone ("ok", "info", "warn", "danger"), line 1, line 2, and
/// a button.
pub(crate) fn notice(tone: &'static str, title: String, line: impl Into<String>, action: Option<(&'static str, Callback<()>)>) -> impl IntoView {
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
pub(crate) fn focus_soon(sel: impl Into<String>) {
    let sel = sel.into();
    request_animation_frame(move || {
        focus(&sel);
    });
}

/// This page at another of the home's computers.
fn go_to(url: &str) {
    let l = util::window().location();
    let rest = format!("{}{}{}", l.pathname().unwrap_or_default(), l.search().unwrap_or_default(), l.hash().unwrap_or_default());
    let _ = l.replace(&format!("{}{rest}", url.trim_end_matches('/')));
}

/// The computer behind this page is off: does another one of the home answer? Then there.
async fn try_others() {
    for u in util::others() {
        if util::reachable(&u).await {
            return go_to(&u);
        }
    }
}

enum ConnectErr {
    NeedLogin,
    FreePlan(AccountInfo),
    Other { lan: Option<bool>, msg: String },
}

/// Connect to whoever serves this page. `/api/me` says first whether this browser may watch: a
/// Cloud `free` plan gets its own page without ever opening `/ws/view`. One that watched before
/// (`known`) most likely still may: it opens both at once.
async fn connect(known: bool) -> Result<(Rc<Client>, bool, AccountInfo, bool), ConnectErr> {
    let open = async || {
        let (link, inc) = Link::server().await?;
        Client::start(link, inc, "").await
    };
    let (me, early) = if known {
        let (me, c) = futures::future::join(net::me(), open()).await;
        (me, Some(c))
    } else {
        (net::me().await, None)
    };
    let me = me.map_err(|msg| {
        // another computer of the home is in charge: its page says where
        if let Some(there) = serde_json::from_str::<serde_json::Value>(&msg).ok().and_then(|v| v["moved"].as_str().map(String::from)) {
            go_to(&there);
        }
        ConnectErr::Other { lan: None, msg }
    })?;
    let lan = me["lan"].as_bool().unwrap_or(false);
    let authed = me["owner"].as_bool().unwrap_or(false) || me["authenticated"].as_bool().unwrap_or(false);
    let account = AccountInfo::from_me(&me);
    let refused = if !lan && (!authed || auth::must_change(&me)) {
        Some(ConnectErr::NeedLogin)
    } else if !lan && (account.plan == "free" || !account.watch_enabled) {
        Some(ConnectErr::FreePlan(account.clone()))
    } else {
        None
    };
    if let Some(e) = refused {
        if let Some(Ok(c)) = early {
            c.close();
        }
        return Err(e);
    }
    // somebody else's homes were kept here
    if cache::get::<serde_json::Value>("me").is_some_and(|(_, was)| was["account_id"] != me["account_id"]) {
        cache::clear();
    }
    cache::put("me", &me);
    let client = match early {
        Some(c) => c,
        None => open().await,
    };
    let client = client.map_err(|msg| ConnectErr::Other { lan: Some(lan), msg })?;
    Ok((client, lan, account, lan && me["no_owner"].as_bool() == Some(true)))
}

/// The page's connection and what it brought, for the app's whole life: `/watch` and Settings
/// share it, and going from one to the other finds it as it was.
#[derive(Clone, Copy)]
pub struct Watching {
    ctx: Ctx,
    conn: Connection,
    /// pages that use it now (two for a moment, when one replaces the other), and changes of that
    pages: StoredValue<u32>,
    turns: StoredValue<u32>,
}

/// left this long, the connection closes
const AWAY_MS: i32 = 120_000;

impl Watching {
    pub fn new(frame: Frame) -> Self {
        cache::prune();
        let ctx = Ctx {
            client: RwSignal::new_local(None),
            pics: Pics::new(),
            frame,
            owner: RwSignal::new(false),
            lan: RwSignal::new(false),
            account: RwSignal::new(AccountInfo::default()),
            home_meta: RwSignal::new(HashMap::new()),
            quota_hit: RwSignal::new(false),
            connected: RwSignal::new(false),
            starting: RwSignal::new(false),
            fresh: RwSignal::new(false),
            homes: RwSignal::new(vec![]),
            loaded: RwSignal::new(false),
            listed: RwSignal::new(0),
            listed_at: RwSignal::new(0),
            connects: RwSignal::new(0),
            vis_tick: RwSignal::new(0),
            now: RwSignal::new(util::now_ms()),
            no_owner: RwSignal::new(false),
            joined: RwSignal::new(HashSet::new()),
            there: StoredValue::new(HashMap::new()),
        };
        let conn = Connection {
            ctx,
            need_login: RwSignal::new(false),
            free_gate: RwSignal::new(false),
            generation: StoredValue::new(0),
            lan_page: StoredValue::new(None),
            open_panel: StoredValue::new(None),
            why: RwSignal::new(None),
            shown: StoredValue::new(false),
        };
        Self { ctx, conn, pages: StoredValue::new(0), turns: StoredValue::new(0) }
    }

    /// A page opens: with the connection the last one left, or a new one behind what was last seen.
    fn enter(self) {
        self.pages.update_value(|n| *n += 1);
        self.turns.update_value(|n| *n += 1);
        self.conn.shown.set_value(true);
        self.ctx.now.set(util::now_ms());
        if self.ctx.connected.get_untracked() {
            if util::now_ms() - self.ctx.listed_at.get_untracked() >= 10_000 {
                self.ctx.refresh();
            }
            return;
        }
        // logged in on another page meanwhile, maybe: the server says
        self.conn.need_login.set(false);
        self.conn.free_gate.set(false);
        if !self.ctx.loaded.get_untracked() {
            self.ctx.restore();
        }
        self.conn.start();
    }

    fn leave(self) {
        self.pages.update_value(|n| *n = n.saturating_sub(1));
        if self.pages.get_value() > 0 {
            return;
        }
        self.turns.update_value(|n| *n += 1);
        self.conn.shown.set_value(false);
        self.conn.why.set(None);
        self.ctx.frame.banner.set(None);
        let mine = self.turns.get_value();
        spawn_local(async move {
            util::sleep(AWAY_MS).await;
            if self.turns.get_value() == mine {
                self.conn.stop();
            }
        });
    }
}

#[component]
#[allow(clippy::too_many_lines, reason = "top-level watch overview orchestrates signals, routing, and modals")]
pub fn Watch() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let watching = expect_context::<Watching>();
    let Watching { ctx, conn, .. } = watching;
    let (need_login, free_gate) = (conn.need_login, conn.free_gate);
    provide_context(ctx);
    let recaps = Recaps::new();
    provide_context(recaps);
    // the day page shown, by home: a new day keeps the page, another home makes a new one
    let recap_home = Memo::new(move |_| recaps.open.with(|o| o.as_ref().map(|o| o.0.info.with(|s| s.id.clone()))));
    // the first connection is taking a while
    let slow = RwSignal::new(false);
    // (home_id, home_name, opener_selector)
    let add_modal = RwSignal::new(Option::<(String, String, String)>::None);
    let adding = Layer::new();

    watching.enter();
    spawn_local(async move {
        util::sleep(1000).await;
        slow.try_set(true);
    });
    let ticker = util::Interval::new(30_000, move || {
        ctx.now.try_set(util::now_ms());
    });
    let ticker = StoredValue::new_local(Some(ticker));

    // Visibility-gated refresh: refresh immediately when returning to a stale tab
    let hidden_at = StoredValue::new(0i64);
    let vis_listener = window_event_listener_untyped("visibilitychange", move |_| {
        if visible() {
            ctx.now.set(util::now_ms());
            ctx.vis_tick.try_update(|n| *n += 1);
            if ctx.connected.get_untracked() && util::now_ms() - ctx.listed_at.get_untracked() >= 10_000 {
                ctx.refresh();
            }
            // left for long: today starts at its top again
            if hidden_at.get_value() > 0 && util::now_ms() - hidden_at.get_value() > 1_800_000 && address().is_none() && recaps.open.with_untracked(Option::is_none) {
                util::window().scroll_to_with_x_and_y(0.0, 0.0);
            }
        } else {
            hidden_at.set_value(util::now_ms());
        }
    });

    // an address with a home in it (the daily email's, an older link's): down to that home
    let several = Memo::new(move |_| ctx.homes.with(|v| v.len() > 1));
    let to_home = StoredValue::new(util::param("home_id").filter(|_| address().is_none()));
    Effect::new(move |_| {
        if !ctx.loaded.get() || !several.get() {
            return;
        }
        let Some(id) = to_home.get_value() else { return };
        if ctx.homes.with(|v| v.first().is_some_and(|s| s.id == id)) || ctx.fresh.get() {
            to_home.set_value(None);
        }
        request_animation_frame(move || {
            if let Some(el) = util::window().document().and_then(|d| d.query_selector(&format!("section.home[data-home=\"{id}\"]")).ok().flatten())
                && el.previous_element_sibling().is_some_and(|e| e.class_name() == "home")
            {
                el.scroll_into_view();
            }
        });
    });

    let panel = owner_control(ctx, &conn);
    let screen = Screen::new(ctx, need_login);
    on_cleanup(move || {
        vis_listener.remove();
        ticker.set_value(None);
        conn.open_panel.set_value(None);
        watching.leave();
        if let Some(d) = util::window().document() {
            d.set_title("Old Phone Home Cam");
        }
    });

    home_title(ctx, screen.open, recaps, need_login, free_gate);
    let open = Callback::new(move |(home, w): (HomeCtx, Want)| screen.open(home, w));
    recaps.opens.set_value(Some(open));
    let show = Callback::new(move |(home, w): (HomeCtx, Want)| screen.show(home, w));
    let label = Signal::derive(move || {
        recaps.open.with(|o| o.as_ref().map(|(h, d)| (h.tz(), d.clone()))).map_or_else(
            || ctx.homes.with(|v| if let [one] = v.as_slice() { one.name.clone() } else { w().watch.your_cameras.into() }),
            |(tz, day)| day::day_ms(&day, &tz).map_or(day, |ms| day_title(ms, &tz, ctx.now.get())),
        )
    });
    let nav = screen.nav(label);

    let logged_in = Callback::new(move |()| {
        ctx.owner.set(true);
        panel.close();
        frame.banner.update(|b| {
            if b.as_ref().is_some_and(|b| b.tone == Tone::Info) {
                *b = None;
            }
        });
        frame.say(w().watch.logged_in_as_the_owner, false);
        focus_soon(if screen.open.with_untracked(Option::is_some) { "#camera-title" } else { "#page-title" });
    });
    let in_from_outside = greet_after_login(ctx, &conn);
    let close_panel = Callback::new(move |()| panel.close());
    let close_notice = Callback::new(move |()| {
        screen.notice.set(None);
        focus_soon("#page-title");
    });
    let after = StoredValue::new(None::<String>);
    let adding = adding.on_close(move || {
        let opener = add_modal.with_untracked(|m| m.as_ref().map(|x| x.2.clone()));
        add_modal.set(None);
        if let Some(sel) = after.get_value().map(|id| card_sel(&id)).or(opener) {
            focus_soon(sel);
        }
        after.set_value(None);
    });
    let open_add_modal = Callback::new(move |(home_id, home_name, opener): (String, String, String)| {
        add_modal.set(Some((home_id, home_name, opener)));
        adding.open();
    });
    // "+ Add a camera" in Settings leads here: /watch?home=…#add
    Effect::new(move |done: Option<bool>| {
        if done == Some(true) || !ctx.loaded.get() || !ctx.owner.get() {
            return done.unwrap_or(false);
        }
        let l = util::window().location();
        if l.hash().unwrap_or_default() != "#add" {
            return true;
        }
        let want = util::param("home_id");
        let found = ctx.homes.with_untracked(|v| v.iter().find(|s| want.as_deref().is_none_or(|w| s.id == w)).map(|s| (s.id.clone(), s.name.clone())));
        replace_url(&format!("{}{}", l.pathname().unwrap_or_default(), l.search().unwrap_or_default()));
        if let Some((id, name)) = found {
            open_add_modal.run((id, name, "#page-title".into()));
        }
        true
    });
    // came here from this device's running camera page, which stopped it: say so (DESIGN §7)
    let left_camera = RwSignal::new(crate::campage::left());
    let close_add_modal = Callback::new(move |added: Option<String>| {
        after.set_value(added);
        adding.close();
    });
    let on_home_made = Callback::new(move |(id, name): (String, String)| {
        spawn_local(async move {
            ctx.reload().await;
            open_add_modal.run((id, name, "#page-title".into()));
        });
    });
    // with several homes, a sentence for each at the top of the page: (its id, its checks)
    let lines = RwSignal::new(Vec::<(String, Checks)>::new());
    provide_context(Lines(lines));
    let gate = move || need_login.get() || free_gate.get();
    let title = Signal::derive(move || ctx.homes.with(|v| if let [one] = v.as_slice() { one.name.clone() } else { w().shared.your_cameras.into() }));

    view! {
        // the owner's log-in panel, above whichever screen shows
        <Show when=move || panel.is_open() && !ctx.owner.get()>
            <OwnerPanel on_done=logged_in on_cancel=close_panel />
        </Show>
        <div class="overview" style:display=move || if (screen.open.with(Option::is_some) || recap_home.with(Option::is_some)) && !gate() { "none" } else { "" }>
            <Show when=move || need_login.get()>
                <LoginPage why=conn.why.into() on_done=in_from_outside />
            </Show>
            <Show when=move || free_gate.get()>
                <NoCloud />
            </Show>
            <Show when=move || !gate() && !ctx.loaded.get()>
                <Skeleton connecting=Signal::derive(move || slow.get() && frame.banner.with(Option::is_none)) />
            </Show>
            <Show when=move || !gate() && ctx.loaded.get()>
                <Header title=title id="page-title"><HomeControl /></Header>
                {move || screen.notice.get().map(|(tone, l1, l2)| notice(tone, l1, l2, Some((w().shared.ok, close_notice))))}
                {move || left_camera.get().map(|url| {
                    let again = Callback::new(move |()| {
                        let _ = util::window().location().assign(&url);
                    });
                    notice("info", w().watch.the_camera_on_this_device.into(), w().watch.you_left_its_page, Some((w().watch.start_it_again, again)))
                })}
                <Show when=move || several.get()>
                    <div class="lines">
                        <For each=move || lines.get() key=|l| l.0.clone() let((_, n))>
                            <Sentence n=n named=Signal::stored(true) />
                        </For>
                    </div>
                </Show>
                <Show when=move || ctx.homes.with(Vec::is_empty)>
                    <NoHome on_made=on_home_made />
                </Show>
                <For each=move || ctx.homes.get() key=|s| s.id.clone() let:info>
                    <Home info=info several=several open=open wanted=screen.wanted show=show on_add_camera=open_add_modal />
                </For>
            </Show>
        </div>
        {move || screen.open.get().map(|(home, want)| view! { <CameraView home=home want=want nav=nav /> })}
        <div style:display=move || if screen.open.with(Option::is_some) { "none" } else { "" }>
            {move || recap_home.get().and_then(|_| recaps.open.get_untracked()).map(|(home, _)| view! { <DayPage home=home /> })}
        </div>
        {move || add_modal.get().map(|(home_id, home_name, _)| view! {
            <AddCameraModal home_id=home_id home_name=home_name on_close=close_add_modal />
        })}
    }
}

/// With several homes: each one's sentence, at the top of the page.
#[derive(Clone, Copy)]
struct Lines(RwSignal<Vec<(String, Checks)>>);

/// An account that keeps nothing in the cloud: where watching is free.
#[component]
fn NoCloud() -> impl IntoView {
    focus_soon("#page-title");
    view! {
        <Header title=Signal::stored(w().watch.watch_on_your_home_wi.to_string()) id="page-title"><HomeControl /></Header>
        <p class="lead">{w().watch.this_account_keeps_nothing_in}</p>
        <A href=util::settings_url() attr:class="button secondary">{w().settings.title}</A>
    }
}

/// Nothing here yet: a first camera, where this account may add one. The home it needs is made
/// behind it, named "Home" (Settings renames it): with one, there is nothing to say about homes.
#[component]
fn NoHome(on_made: Callback<(String, String)>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = prefs::Op::new();
    let add = move |_| {
        let body = serde_json::json!({ "name": w().watch.home, "tz": util::browser_tz(), "mode": "cloud" }).to_string();
        op.run(w().watch.create_home_failed, async move { util::fetch_method("POST", "/api/homes", Some(&body)).await }, move |body| {
            let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
            on_made.run((v["id"].as_str().unwrap_or_default().into(), w().watch.home.into()));
        });
    };
    move || {
        if !ctx.lan.get() && ctx.is_read_only() {
            view! { <div class="empty"><h2>{w().watch.no_cameras}</h2><p>{w().watch.this_account_cant_add_any}</p></div> }.into_any()
        } else if !ctx.lan.get() && ctx.account.with(|a| a.cloud_enabled) {
            view! {
                <div class="empty">
                    <h2>{w().watch.make_your_first_camera}</h2>
                    <p>{w().watch.an_old_android_phone_will}</p>
                    <div class="actions">
                        <button type="button" id="first-camera" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=add>{move || if op.busy.get() { w().watch.one_moment } else { w().shared.add_camera }}</button>
                    </div>
                    {op.error()}
                </div>
            }
            .into_any()
        } else {
            view! { <div class="empty"><h2>{w().watch.no_cameras_yet}</h2><p>{w().watch.install_old_phone_home_camera}</p></div> }.into_any()
        }
    }
}

/// What a login from outside does: connect, and once the page is there, say so and put focus on
/// its title.
fn greet_after_login(ctx: Ctx, conn: &Connection) -> Callback<()> {
    let conn = *conn;
    let greet = StoredValue::new(false);
    Effect::new(move |_| {
        if (ctx.loaded.get() || conn.free_gate.get()) && greet.get_value() {
            greet.set_value(false);
            ctx.frame.say(w().shared.logged_in, false);
            spawn_local(async move {
                // the camera the address names opens a moment after the homes
                for _ in 0..30 {
                    if focus(if address().is_some() {
                        "#camera-title"
                    } else if recap::address().is_some() {
                        "#day-title"
                    } else {
                        "#page-title"
                    }) {
                        return;
                    }
                    util::sleep(100).await;
                }
            });
        }
    });
    Callback::new(move |()| {
        conn.why.set(None);
        conn.free_gate.set(false);
        greet.set_value(true);
        conn.start();
    })
}

/// The top bar's owner control: "Owner log in" opens the log-in panel (its state is returned); the
/// owner's is "Settings".
fn owner_control(ctx: Ctx, conn: &Connection) -> Layer {
    let conn = *conn;
    let (frame, need_login, free_gate) = (ctx.frame, conn.need_login, conn.free_gate);
    let panel = Layer::new().on_close(|| focus_soon("#owner-btn"));
    Effect::new(move |_| {
        let ready = ctx.loaded.get() || free_gate.get();
        let ctl = if need_login.get() || !ready {
            OwnerCtl::None
        } else if ctx.owner.get() {
            OwnerCtl::Owner
        } else if ctx.lan.get() {
            OwnerCtl::LogIn { open: panel.is_open() }
        } else {
            OwnerCtl::None
        };
        frame.owner.set(ctl);
        frame.lan.set(ctx.lan.get());
        if ready || need_login.get() {
            frame.cloud_signed_in.set(!ctx.lan.get() && ctx.owner.get() && !need_login.get());
        }
    });
    frame.owner_click.set(Some(Callback::new(move |()| {
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
        panel.open();
    })));
    // "Your owner login has ended": its Log in opens the panel
    conn.open_panel.set_value(Some(Callback::new(move |()| {
        frame.banner.set(None);
        panel.open();
    })));
    on_cleanup(move || {
        frame.owner.set(OwnerCtl::None);
        frame.owner_click.set(None);
    });
    panel
}

/// What to open: a camera, live or on a day, or one of its videos; with the list of all cameras under
/// it, or its own.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct Want {
    pub camera: String,
    /// `2026-12-22`; none: today
    pub day: Option<String>,
    pub video: Option<String>,
    pub all: bool,
    pub settings: bool,
    /// play the video at once: it was tapped (a link shows it still)
    pub play: bool,
}

impl Want {
    pub(super) fn url(&self) -> String {
        let part = |k: &str, v: &Option<String>| v.as_ref().map_or_default(|v| format!("&{k}={v}"));
        format!("#camera={}{}{}{}{}", self.camera, part("day", &self.day), part("video", &self.video), if self.all { "&all" } else { "" }, if self.settings { "&settings" } else { "" })
    }

    /// One of a day's videos, tapped among all cameras' (or `all: false`, its camera's).
    pub(super) fn video(v: &Vid, day: Option<String>, all: bool) -> Self {
        Self { camera: v.p.camera.clone(), day, video: Some(v.p.id.clone()), all, settings: false, play: true }
    }
}

/// What the address asks for: `#camera=<id>[&day=YYYY-MM-DD][&video=<id>][&all][&settings]`.
fn address() -> Option<Want> {
    let hash = hash();
    let mut w = Want::default();
    for part in hash.trim_start_matches('#').split('&') {
        match part.split_once('=') {
            Some(("camera", v)) => w.camera = v.to_string(),
            Some(("day", v)) => w.day = Some(v.to_string()),
            Some(("video", v)) if !v.is_empty() => w.video = Some(v.to_string()),
            None if part == "settings" => w.settings = true,
            None if part == "all" => w.all = true,
            _ => {}
        }
    }
    (!w.camera.is_empty()).then_some(w)
}

/// The tab's title: the home's name, while no camera or day is open.
fn home_title(ctx: Ctx, open: RwSignal<Option<(HomeCtx, Want)>>, recaps: Recaps, need_login: RwSignal<bool>, free_gate: RwSignal<bool>) {
    Effect::new(move |_| {
        if open.with(Option::is_some) || recaps.open.with(Option::is_some) || need_login.get() {
            return;
        }
        let t = if free_gate.get() {
            w().watch.watch_on_your_home_wi_2.into()
        } else {
            ctx.homes.with(|s| match s.as_slice() {
                [one] => fill(w().page.title_home, &[("name", &one.name)]),
                _ => w().watch.your_cameras_old_phone_home.into(),
            })
        };
        if let Some(d) = util::window().document() {
            d.set_title(&t);
        }
    });
}

/// The camera screens over the first page (or a day's): a camera's view, and its settings in front of
/// it. Each has its address and history entry: Back goes back a screen, and a reload or a link opens
/// the same one.
#[derive(Clone, Copy)]
struct Screen {
    ctx: Ctx,
    /// what was opened: its home, and what of it (the view goes on by itself from there)
    open: RwSignal<Option<(HomeCtx, Want)>>,
    /// the camera it shows now
    at: StoredValue<String>,
    settings: RwSignal<bool>,
    /// history entries this page pushed: (the camera's, its settings')
    pushed: StoredValue<(bool, bool)>,
    /// the page's scroll, and what was tapped on it
    came_from: StoredValue<(f64, String)>,
    /// what the address asked for, until its home shows (Home opens it)
    wanted: RwSignal<Option<Want>>,
    /// the arrival note: (tone, line 1, line 2)
    notice: RwSignal<Option<(&'static str, String, String)>>,
}

impl Screen {
    fn new(ctx: Ctx, need_login: RwSignal<bool>) -> Self {
        let s = Self {
            ctx,
            open: RwSignal::new(None),
            at: StoredValue::new(String::new()),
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
            Some(w) if s.open.with_untracked(Option::is_some) && s.at.with_value(|at| *at == w.camera) => {
                s.pushed.update_value(|p| p.1 = w.settings);
                s.settings.set(w.settings && ctx.owner.get_untracked());
            }
            Some(w) => {
                s.pushed.set_value((true, w.settings));
                s.wanted.set(Some(w));
            }
        });
        on_cleanup(move || popped.remove());
        // the camera the address names: its home opens it once it's in; one that waits is shown, and one
        // that isn't there any more is said so
        Effect::new(move |_| {
            let Some(id) = s.wanted.with(|w| w.as_ref().map(|w| w.camera.clone())) else { return };
            if !ctx.loaded.get() {
                return;
            }
            let found = ctx.homes.with(|v| v.iter().flat_map(|h| &h.cameras).find(|c| c.id == id).map(|c| (c.name.clone(), c.pending)));
            let note = match found {
                // the list kept from last time may lack it: the new one says
                None if !ctx.fresh.get() => return,
                Some((_, false)) => return,
                Some((name, true)) => fill(w().watch.is_waiting_for_you_to, &[("name", &name)]),
                None => w().watch.that_camera_isnt_in_this.into(),
            };
            s.wanted.set(None);
            replace_url(&watch_base_url());
            s.notice.set(Some(("info", note, String::new())));
        });
        // logged out from outside: the login replaces every screen, and after it the address
        // (kept) opens the same camera, day and settings again
        Effect::new(move |_| {
            if need_login.get() && s.open.with_untracked(Option::is_some) {
                s.open.set(None);
                s.settings.set(false);
                s.pushed.set_value((false, false));
                s.wanted.set(address());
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

    /// What the camera view calls to move between screens. `label`: what Back leads to.
    fn nav(self, label: Signal<String>) -> Nav {
        Nav {
            settings: self.settings,
            label,
            at: self.at,
            back: Callback::new(move |()| self.back()),
            open_settings: Callback::new(move |()| self.open_settings()),
            close_settings: Callback::new(move |()| self.close_settings()),
            gone: Callback::new(move |g: Gone| self.gone(&g)),
        }
    }

    /// From a tile or a video's picture.
    fn open(self, home: HomeCtx, w: Want) {
        let sel = w.video.as_ref().map_or_else(|| card_sel(&w.camera), |v| format!(".vid[data-camera=\"{}\"][data-id=\"{v}\"]", w.camera));
        self.came_from.set_value((util::window().scroll_y().unwrap_or(0.0), sel));
        push_url(&w.url());
        self.pushed.set_value((true, false));
        self.enter(home, w);
    }

    /// What the address asked for, once its home shows.
    fn show(self, home: HomeCtx, mut w: Want) {
        w.settings = w.settings && self.ctx.owner.get_untracked();
        replace_url(&w.url());
        self.enter(home, w);
    }

    fn enter(self, home: HomeCtx, w: Want) {
        self.notice.set(None);
        self.at.set_value(w.camera.clone());
        self.settings.set(w.settings);
        self.open.set(Some((home, w)));
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    /// Back to the page under it, where it was.
    fn close(self) {
        self.open.set(None);
        self.settings.set(false);
        self.pushed.set_value((false, false));
        let (y, sel) = self.came_from.get_value();
        self.came_from.set_value((0.0, String::new()));
        request_animation_frame(move || {
            util::window().scroll_to_with_x_and_y(0.0, y);
            if sel.is_empty() || !focus(&sel) {
                let _ = focus("#day-title") || focus("#page-title");
            }
        });
        // a rename made in the camera's settings shows at once
        self.ctx.refresh();
    }

    fn back(self) {
        if self.pushed.get_value().0 {
            history_go(-1);
        } else {
            replace_url(&watch_base_url());
            self.close();
        }
    }

    fn open_settings(self) {
        push_url(&format!("{}&settings", hash()));
        self.pushed.update_value(|p| p.1 = true);
        self.settings.set(true);
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    fn close_settings(self) {
        if self.pushed.get_value().1 {
            history_go(-1);
        } else {
            replace_url(&hash().replace("&settings", ""));
            self.settings.set(false);
        }
    }

    /// The camera was removed or moved in its settings: the page says so.
    fn gone(self, g: &Gone) {
        self.ctx.frame.say(g.said(), false);
        self.came_from.update_value(|c| c.1.clear());
        let (camera, set) = self.pushed.get_value();
        if camera {
            history_go(-1 - i32::from(set));
        } else {
            replace_url(&watch_base_url());
            self.close();
        }
        self.notice.set(Some(g.notice()));
    }
}

/// The page while it first connects: the layout's shapes, pulsing.
#[component]
fn Skeleton(connecting: Signal<bool>) -> impl IntoView {
    view! {
        <div class="skeleton" aria-hidden="true">
            <div class="sk sk-title"></div>
            <p class="hint connecting" class:hidden=move || !connecting.get()>{w().watch.connecting}</p>
            <div class="tiles">{(0..2).map(|_| view! { <div class="tile sk"></div> }).collect_view()}</div>
        </div>
    }
}

/// One home: how it is, what asks to join, its cameras now, and what moved today.
#[component]
#[allow(clippy::too_many_lines, reason = "a page's parts in their order")]
fn Home(
    info: HomeInfo,
    several: Memo<bool>,
    open: Callback<(HomeCtx, Want)>,
    wanted: RwSignal<Option<Want>>,
    show: Callback<(HomeCtx, Want)>,
    on_add_camera: Callback<(String, String, String)>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let id = info.id;
    let add_btn_id = StoredValue::new(format!("add-camera-{id}"));
    let home = HomeCtx::follow(ctx, id.clone());
    let info = home.info;
    // a camera of this home the address asked for opens
    Effect::new(move |_| {
        let Some(w) = wanted.get() else { return };
        if info.with(|s| s.cameras.iter().any(|c| c.id == w.camera && !c.pending)) {
            wanted.set(None);
            show.run((home, w));
        }
    });
    // each in its place, by name: people find a camera by where it is
    let order = Memo::new(move |_| {
        info.with(|s| {
            let mut v: Vec<_> = s.cameras.iter().filter(|c| !c.pending).map(|c| (c.name.to_lowercase(), c.id.clone(), c.settings.retired)).collect();
            v.sort();
            v
        })
    });
    let used = Memo::new(move |_| order.with(|v| v.iter().filter(|c| !c.2).map(|c| c.1.clone()).collect::<Vec<_>>()));
    let away = Memo::new(move |_| order.with(|v| v.iter().filter(|c| c.2).map(|c| c.1.clone()).collect::<Vec<_>>()));
    let show_away = RwSignal::new(false);
    let has_cameras = Memo::new(move |_| info.with(|s| !s.cameras.is_empty()));
    let any = Memo::new(move |_| order.with(|v| !v.is_empty()));

    let today = DayVideos::follow(ctx, home, midnight(util::now_ms(), &home.info.with_untracked(|s| s.tz.clone())));
    // midnight passed with the page open: the new day
    Effect::new(move |_| {
        let now = today.today();
        if today.day.get_untracked() != now {
            today.day.set(now);
        }
    });
    let checks = Checks::new(ctx, home);
    let lines = expect_context::<Lines>().0;
    lines.update(|l| l.push((id.clone(), checks)));
    on_cleanup(move || {
        lines.try_update(|l| l.retain(|x| x.0 != id));
    });
    let open_camera = Callback::new(move |id: String| open.run((home, Want { camera: id, ..Want::default() })));
    let open_vid = Callback::new(move |v: Vid| open.run((home, Want::video(&v, None, true))));
    let open_day = Callback::new(move |day: Ms| recaps.show(home, stamp(day, &home.info.with_untracked(|s| s.tz.clone()), false), false));
    let add = move || {
        let (sid, sname) = info.with_untracked(|s| (s.id.clone(), s.name.clone()));
        on_add_camera.run((sid, sname, format!("#{}", add_btn_id.get_value())));
    };
    let can_add = move || ctx.owner.get() && !ctx.is_read_only();
    let title = StoredValue::new(add_btn_id.with_value(|b| b.replace("add-camera", "home")));
    // its clock differs from this device's: what time it is there
    let clock_there = move || {
        let (tz, now) = (home.tz(), ctx.now.get());
        (time::hm(now, &tz) != time::hm(now, "")).then(|| fill(w().watch.home_time, &[("time", &time::hm(now, &tz))]))
    };

    view! {
        <section class="home" data-home=move || info.with(|s| s.id.clone()) aria-labelledby=title.get_value()>
            {move || several.get().then(|| view! {
                <div class="home-head"><h2 id=title.get_value() translate="no">{move || info.with(|s| s.name.clone())}</h2><span class="hint">{clock_there}</span></div>
            })}
            <Show when=move || !several.get()><Sentence n=checks named=Signal::stored(false) last=(today, open_vid) /></Show>
            <ChecksSheet n=checks open_camera=open_camera />
            <JoinRequests home=home />
            <ComputerAsks home=home />
            <PlaceQuestions home=home />
            <Show when=move || any.get()>
                <div class="two">
                    <div class="now">
                        <div class="sec-head"><h2>{w().watch.now}</h2><Show when=move || several.get() fallback=move || view! { <span class="hint">{clock_there}</span> }>""</Show></div>
                        <div class="tiles" data-n=move || used.with(Vec::len).to_string()>
                            <For each=move || used.get() key=Clone::clone let:id>
                                <Tile home=home id=id today=today open=open_camera />
                            </For>
                            <Show when=move || can_add()>
                                <button type="button" id=add_btn_id.get_value() class="bare tile add" on:click=move |_| add()>{icon::plus()}<span>{w().shared.add_camera}</span></button>
                            </Show>
                        </div>
                        <Show when=move || !away.with(Vec::is_empty)>
                            <button type="button" class="quiet" aria-expanded=move || show_away.get().to_string() on:click=move |_| show_away.update(|s| *s = !*s)>
                                {move || {
                                    let n = away.with(Vec::len);
                                    let one = crate::locales::lang().one(n as i64);
                                    let count = fill(if one { w().watch.camera_one } else { w().watch.camera_other }, &[("n", &n)]);
                                    let template = if one { w().watch.put_away_one } else { w().watch.put_away_other };
                                    fill(template, &[("count", &count), ("arrow", &(if show_away.get() { "▴" } else { "▾" }))])
                                }}
                            </button>
                            <Show when=move || show_away.get()>
                                <div class="tiles"><For each=move || away.get() key=Clone::clone let:id><Tile home=home id=id today=today open=open_camera /></For></div>
                            </Show>
                        </Show>
                        <RecapLine home=home />
                    </div>
                    <div class="then">
                        <TodayList home=home today=today several=several open=open_vid open_day=open_day />
                    </div>
                </div>
            </Show>
            <Show when=move || !has_cameras.get()>
                <FirstCamera home=home id=add_btn_id.get_value() />
            </Show>
            // the files themselves are on the home computer: its own page only
            <Show when=move || ctx.lan.get() && any.get()>
                <p class="files-link hint"><a href="/files/" target="_blank">{w().watch.the_videos_as_files_on}</a></p>
            </Show>
        </section>
    }
}

/// Today's videos on the first page, going on into yesterday when there are few. With several homes,
/// each one's newest, and its days.
#[component]
fn TodayList(home: HomeCtx, today: DayVideos, several: Memo<bool>, open: Callback<Vid>, open_day: Callback<Ms>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let none = Signal::stored(None::<String>);
    let playing = Signal::stored(None::<(String, String)>);
    let nothing = Callback::new(|()| ());
    let n = Memo::new(move |_| today.all.with(Vec::len));
    let ready = Memo::new(move |_| today.state.get() == day::Load::Ready);
    let head = move || {
        view! {
            <div class="sec-head"><h2>{w().dates.date_today}</h2><span class="hint">{move || (ready.get() && n.get() > 0).then(|| day::videos(n.get(), false))}</span></div>
            <DayStrip d=today go=Callback::new(move |d: Ms| if several.get_untracked() || d != today.day.get_untracked() { open_day.run(d) }) />
        }
    };
    // few today: some of yesterday's, so that midnight doesn't cut the evening off
    let few = Memo::new(move |_| ready.get() && n.get() < 6);
    let yesterday = move || {
        let tz = home.info.with_untracked(|s| s.tz.clone());
        let before = DayVideos::follow(ctx, home, midnight(today.day.get_untracked() - DAY / 2, &tz));
        let some = Memo::new(move |_| before.all.with(|v| v.iter().take(6usize.saturating_sub(n.get())).cloned().collect::<Vec<_>>()));
        view! {
            <Show when=move || !some.with(Vec::is_empty)>
                <section class="hour">
                    <h3><span>{w().dates.date_yesterday}</span><button class="quiet" on:click=move |_| open_day.run(before.day.get_untracked())>{w().watch.all_of_yesterday}</button></h3>
                    <div class="vids">
                        <For each=move || some.get() key=|v| (v.p.camera.clone(), v.p.id.clone(), v.p.rev) let:v><day::VidCard d=before v=v place=Signal::stored(true) playing=playing open=open /></For>
                    </div>
                </section>
            </Show>
        }
    };
    move || {
        if several.get() {
            let newest = Memo::new(move |_| today.all.with(|v| v.iter().take(3).cloned().collect::<Vec<_>>()));
            view! {
                {head()}
                <div class="vids"><For each=move || newest.get() key=|v| (v.p.camera.clone(), v.p.id.clone(), v.p.rev, v.p.open) let:v><day::VidCard d=today v=v place=Signal::stored(true) playing=playing open=open /></For></div>
                <Show when=move || ready.get() && n.get() == 0><p class="hint">{w().watch.no_videos_yet_today}</p></Show>
                <Show when=move || { n.get() > 3 }><button class="quiet" on:click=move |_| open_day.run(today.day.get_untracked())>{move || fill(w().watch.all_today, &[("count", &n.get())])}</button></Show>
            }
            .into_any()
        } else {
            view! {
                <div class="daybox">{head()}<Hours d=today camera=none /></div>
                <Videos d=today camera=none playing=playing open=open all=nothing said=true />
                <Show when=move || few.get()>{yesterday}</Show>
            }
            .into_any()
        }
    }
}

/// The page's connection to its store, kept up: connect, follow the cameras, reconnect, and say
/// in the banner what goes wrong.
#[derive(Clone, Copy)]
struct Connection {
    ctx: Ctx,
    need_login: RwSignal<bool>,
    free_gate: RwSignal<bool>,
    /// a newer connection loop ends an older one (and leaving the page ends both)
    generation: StoredValue<u32>,
    /// whether the home computer serves this page, once known
    lan_page: StoredValue<Option<bool>>,
    open_panel: StoredValue<Option<Callback<()>>>,
    /// the notice over the login page: why it shows (none on a first visit)
    why: RwSignal<Option<&'static str>>,
    /// a page of the homes shows (`/watch`, Settings): its banner may too
    shown: StoredValue<bool>,
}

impl Connection {
    fn start(self) {
        self.generation.update_value(|g| *g += 1);
        self.ctx.starting.set(!self.ctx.connected.get_untracked());
        spawn_local(self.run(self.generation.get_value()));
    }

    fn stop(self) {
        self.generation.update_value(|g| *g += 1);
        if let Some(c) = self.ctx.client.try_get_untracked().flatten() {
            c.close();
        }
        self.ctx.client.try_set(None);
        self.ctx.connected.try_set(false);
        self.ctx.starting.try_set(false);
        self.ctx.fresh.try_set(false);
    }

    /// The account's login here is over: nothing of it stays, and the login page says `why`.
    fn signed_out(self, why: Option<&'static str>) {
        self.stop();
        self.why.set(why);
        self.ctx.owner.set(false);
        self.free_gate.set(false);
        self.ctx.forget();
        self.need_login.set(true);
        self.ctx.frame.banner.set(None);
    }

    /// Log out: of the account, or of the owner's things on the home's own page.
    async fn log_out(self) -> Res<()> {
        let ctx = self.ctx;
        if ctx.lan.get_untracked() {
            if let Some(c) = ctx.client.get_untracked() {
                util::local_set(&lan_login_key(&c), "");
            }
            ctx.owner.set(false);
            // a new connection, without the owner's
            self.restart();
        } else {
            util::fetch_text("/api/logout", Some("{}")).await?;
            self.signed_out(Some(w().watch.you_logged_out));
        }
        ctx.frame.say(w().watch.logged_out, false);
        Ok(())
    }

    /// A new connection in place of this one, quietly (what shows stays).
    fn restart(self) {
        let old = self.ctx.client.get_untracked();
        self.start();
        if let Some(c) = old {
            c.close();
        }
    }

    fn banner(self, b: Option<Banner>) {
        if self.shown.get_value() {
            self.ctx.frame.banner.try_set(b);
        }
    }

    #[allow(clippy::too_many_lines, reason = "connection state machine with backoff and plan gating")]
    async fn run(self, mine: u32) {
        let current = move || self.generation.try_get_value() == Some(mine);
        let ctx = self.ctx;
        let (mut backoff, mut had_lan, mut lost) = (2_000, false, false);
        while current() {
            match connect(ctx.loaded.get_untracked()).await {
                Ok((c, lan, account, no_owner)) => {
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
                    ctx.account.set(account);
                    ctx.no_owner.set(no_owner);
                    self.need_login.set(false);
                    self.free_gate.set(false);
                    ctx.client.set(Some(c.clone()));
                    ctx.connected.set(true);
                    ctx.starting.set(false);
                    if ended {
                        let mut b = Banner::new(Tone::Info, w().watch.your_owner_login_has_ended_2, "");
                        let ok = Callback::new(move |()| ctx.frame.banner.set(None));
                        if let Some(open) = self.open_panel.get_value() {
                            b.actions.push((w().shared.log_in, open));
                        }
                        b.actions.push((w().shared.ok, ok));
                        self.banner(Some(b));
                    } else if lost {
                        self.banner(Some(Banner::new(Tone::Ok, w().watch.connected_again, "")));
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
                    // cameras come and go: the list follows, pausing while the tab is hidden
                    let mut visible_secs = 0u32;
                    while current() && !c.closed.get() {
                        util::sleep(1_000).await;
                        if visible() {
                            visible_secs += 1;
                            if visible_secs >= 20 {
                                visible_secs = 0;
                                ctx.refresh();
                            }
                        }
                    }
                    if current() {
                        lost = true;
                        ctx.connected.set(false);
                        ctx.fresh.set(false);
                        self.banner(Some(Banner::new(Tone::Warn, w().watch.connection_lost_reconnecting, "")));
                    }
                }
                Err(ConnectErr::FreePlan(account)) => {
                    self.banner(None);
                    ctx.lan.set(false);
                    ctx.owner.set(true);
                    ctx.account.set(account);
                    ctx.starting.set(false);
                    ctx.forget();
                    self.need_login.set(false);
                    self.free_gate.set(true);
                    return;
                }
                Err(ConnectErr::NeedLogin) if !had_lan => {
                    self.banner(None);
                    if lost {
                        let why = w().watch.your_login_has_ended_log;
                        self.why.set(Some(why));
                        ctx.frame.say(why, false);
                    }
                    // what showed is closed until the login (the address keeps the place)
                    ctx.starting.set(false);
                    ctx.forget();
                    self.free_gate.set(false);
                    self.need_login.set(true);
                    return;
                }
                Err(ConnectErr::NeedLogin) => {
                    // previously on LAN, wait and retry
                    util::sleep(backoff).await;
                    backoff = (backoff * 2).min(10_000);
                }
                Err(ConnectErr::Other { lan, msg: e }) => {
                    ctx.starting.set(false);
                    self.need_login.set(false);
                    self.free_gate.set(false);
                    let lan = lan.or_else(|| self.lan_page.get_value()).unwrap_or(false);
                    self.banner(Some(if lan {
                        let more = if lost { w().watch.check_that_its_on_this } else { w().watch.check_that_its_on_and };
                        Banner::new(Tone::Danger, w().watch.the_home_computer_isnt_answering, more)
                    } else {
                        leptos::logging::log!("connect: {e}");
                        Banner::new(Tone::Warn, w().watch.cant_reach_the_server_right, w().watch.check_your_internet_this_page)
                    }));
                    util::sleep(backoff).await;
                    if lan && lost {
                        try_others().await;
                    }
                    backoff = (backoff * 2).min(if lan { 10_000 } else { 30_000 });
                }
            }
        }
    }
}

/// Is this connection the owner's? Through the server, its login; on the home computer's page, the owner
/// login this browser kept (forgotten once it no longer works: then the second answer is
/// true, the login has ended).
async fn is_owner(c: &Client) -> (bool, bool) {
    if matches!(&*c.welcome.borrow(), Some(protocol::Msg::Welcome { owner: true, .. })) {
        return (true, false);
    }
    if !c.is_lan() {
        return (false, false);
    }
    let Some(token) = util::local_get(&lan_login_key(c)).filter(|t| !t.is_empty()) else { return (false, false) };
    let ok = c.act(Action::Resume { token }).await.is_ok();
    if !ok {
        util::local_set(&lan_login_key(c), "");
    }
    (ok, !ok)
}

/// Where this browser keeps its owner login with a home computer.
pub(super) fn lan_login_key(c: &Client) -> String {
    format!("hc_owner:{}", c.home_id())
}
