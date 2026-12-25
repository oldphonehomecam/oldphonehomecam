//! Watching: on the home network straight from the agent (anyone may watch; changes need the
//! owner password), from anywhere else through the server (the owner, logged in).
//! The home overview (each home's status, its cameras, the owner's jobs), and a camera's view.

#![allow(clippy::large_types_passed_by_value, reason = "Ctx is a Copy handle of signals, moved into each closure")]

use std::collections::HashMap;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use proto::{Action, Health, Ms, Query, SiteInfo};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};

mod account;
mod cam;
mod health;
mod login;
mod pair;
mod playbar;
mod prefs;
mod recap;
mod settings;
mod time;
mod view;

use crate::cache;
use crate::client::Client;
use crate::net::{self, Link};
use crate::util::{self, Res};
use crate::{Banner, Frame, OwnerCtl, Tone};

pub use self::prefs::SettingsPage;

use self::cam::CamTile;
use self::health::{Bell, NotificationDrawer, Notifications};
use self::login::{LoginPage, OwnerPanel};
use self::pair::AddCameraModal;
use self::recap::{DayPage, RecapCard, Recaps};
use self::settings::CamDraft;
use self::view::{CamView, Nav};

const READ_ONLY_GRACE_SECS: u64 = 30 * 86_400;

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
    pub(super) fn replace_latest(self, cam_id: &str, hash: &str, url: &str, at: Ms) {
        let old_hash = self.latest_hash.try_update_value(|m| {
            let prev = m.insert(cam_id.to_string(), hash.to_string());
            prev.filter(|p| p != hash)
        });
        self.latest.try_update(|m| {
            m.insert(cam_id.to_string(), (url.to_string(), at));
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
    /// the server can change this account's password
    pub has_password: bool,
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
        }
    }

    pub(super) fn is_read_only(&self) -> bool {
        self.plan == "read_only"
    }

    pub(super) fn plan_title(&self) -> &'static str {
        match self.plan.as_str() {
            "plus" => "Plus",
            "basic" => "Basic",
            "read_only" => "Read-only",
            _ => "Free",
        }
    }
}

/// Server-reported home topology metadata from `GET /api/homes`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct HomeMeta {
    pub id: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub has_agent: bool,
    #[serde(default)]
    pub agent_connected: bool,
    #[serde(default)]
    pub direct_cameras_online: usize,
    /// where its daily recap is emailed; none when the server sends none
    #[serde(default)]
    pub recap_email: Option<String>,
    #[serde(default)]
    pub recap_email_on: bool,
}

impl HomeMeta {
    pub(super) fn is_hosted_only(&self) -> bool {
        self.mode == "hosted" && !self.has_agent
    }

    pub(super) fn is_hybrid_partial_offline(&self) -> bool {
        !self.is_hosted_only() && !self.agent_connected && self.direct_cameras_online > 0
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
    /// cloud plan limits & grace metadata from `/api/me`
    pub account: RwSignal<AccountInfo>,
    /// topology metadata per site id from `GET /api/homes`
    pub home_meta: RwSignal<HashMap<String, HomeMeta>>,
    /// true once a still fetch failed due to monthly viewing limit
    pub quota_hit: RwSignal<bool>,
    /// the page's connection is up; when it isn't, what shows is the last we saw
    pub connected: RwSignal<bool>,
    /// the page is opening: its first connection is on its way, and what shows is from last time
    pub starting: RwSignal<bool>,
    /// the list was read on this connection (not kept from before)
    pub fresh: RwSignal<bool>,
    pub sites: RwSignal<Vec<SiteInfo>>,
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
    /// camera settings edited and not saved yet, by camera id (kept while the page lives)
    drafts: RwSignal<HashMap<String, CamDraft>>,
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
        let (list, metas) = futures::future::join(c.sites(), metas).await;
        let Ok(mut list) = list else { return false };
        list.sort_by_key(|s| s.name.to_lowercase());
        cache::put("sites", &list);
        if let Some(rows) = metas.and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
            cache::put("homes", &rows);
            self.home_meta.try_set(home_metas(rows));
        }
        self.sites.try_set(list);
        self.listed_at.try_set(util::now_ms());
        self.listed.try_update(|n| *n += 1);
        self.loaded.try_set(true);
        self.fresh.try_set(true);
        true
    }

    /// What this browser saw last time, until the server answers.
    fn restore(self) {
        let (Some((_, me)), Some((at, sites))) = (cache::get::<serde_json::Value>("me"), cache::get::<Vec<SiteInfo>>("sites")) else { return };
        if sites.is_empty() {
            return;
        }
        let lan = me["lan"].as_bool().unwrap_or(false);
        self.lan.set(lan);
        self.owner.set(!lan);
        self.account.set(AccountInfo::from_me(&me));
        if let Some((_, rows)) = cache::get("homes") {
            self.home_meta.set(home_metas(rows));
        }
        self.sites.set(sites);
        self.listed_at.set(at);
        self.loaded.set(true);
    }

    /// Logged out: nothing of the homes stays, here or kept for next time.
    fn forget(self) {
        cache::clear();
        self.loaded.try_set(false);
        self.fresh.try_set(false);
        self.sites.try_set(vec![]);
        self.home_meta.try_set(HashMap::new());
        self.pics.revoke_all();
    }

    /// The session, waiting for it while the page opens.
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
    pub site: Memo<SiteInfo>,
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
        let first = ctx.sites.with_untracked(|v| v.iter().find(|s| s.id == id).cloned()).unwrap_or_else(|| SiteInfo {
            id: id.clone(),
            name: String::new(),
            tz: String::new(),
            cameras: vec![],
            codecs: vec![],
            keep: proto::Keep::default(),
            server: false,
        });
        let site = Memo::new(move |prev: Option<&SiteInfo>| ctx.sites.with(|v| v.iter().find(|s| s.id == id).cloned()).or_else(|| prev.cloned()).unwrap_or_else(|| first.clone()));
        let home = Self { site, health: RwSignal::new(None), checking: RwSignal::new(false), check_failed: RwSignal::new(false) };
        Effect::new(move |_| {
            ctx.connects.track();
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

    pub(super) fn meta(self, ctx: Ctx) -> Option<HomeMeta> {
        let id = self.site.with(|s| s.id.clone());
        ctx.home_meta.with(|m| m.get(&id).cloned())
    }

    /// True when this is a hosted-only Cloud home (no home computer linked).
    pub(super) fn is_hosted_only(self, ctx: Ctx) -> bool {
        if ctx.lan.get() {
            return false;
        }
        if let Some(m) = self.meta(ctx) {
            return m.is_hosted_only();
        }
        self.health.with(|h| h.as_ref().is_some_and(|h| h.agent_online && h.agent_started == 0 && h.lan.is_empty()))
    }

    /// Count of online direct cloud cameras when a linked/hybrid home's home computer is offline.
    pub(super) fn hybrid_offline_cloud_cams(self, ctx: Ctx) -> usize {
        if ctx.lan.get() || self.is_hosted_only(ctx) {
            return 0;
        }
        self.meta(ctx).map_or(0, |m| if m.is_hybrid_partial_offline() { m.direct_cameras_online } else { 0 })
    }

    /// Seen from outside, the home computer is offline (the server's last word).
    pub(super) fn offline(self) -> bool {
        self.health.with(|h| h.as_ref().is_some_and(|h| !h.agent_online))
    }

    /// Why an owner action can't be done now, if it can't: (not connected, home offline).
    pub(super) fn blocked(self, ctx: Ctx) -> Option<bool> {
        if !ctx.connected.get() {
            Some(true)
        } else if !self.is_hosted_only(ctx) && self.offline() {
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

/// Current `/watch` path + query (without `#...`), used when returning from `<CamView>`.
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

enum ConnectErr {
    NeedLogin,
    FreePlan(AccountInfo),
    Other { lan: Option<bool>, msg: String },
}

/// Connect to whoever serves this page. `/api/me` says first whether this browser may watch: a
/// Cloud `free` plan gets its own page without ever opening `/ws/view`. One that watched before
/// (`known`) most likely still may: it opens both at once.
async fn connect(known: bool) -> Result<(Rc<Client>, bool, AccountInfo), ConnectErr> {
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
    let me = me.map_err(|msg| ConnectErr::Other { lan: None, msg })?;
    let lan = me["lan"].as_bool().unwrap_or(false);
    let authed = me["owner"].as_bool().unwrap_or(false) || me["authenticated"].as_bool().unwrap_or(false);
    let account = AccountInfo::from_me(&me);
    let refused = if !lan && !authed {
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
    if cache::get::<serde_json::Value>("me").is_some_and(|(_, was)| was["uid"] != me["uid"]) {
        cache::clear();
    }
    cache::put("me", &me);
    let client = match early {
        Some(c) => c,
        None => open().await,
    };
    let client = client.map_err(|msg| ConnectErr::Other { lan: Some(lan), msg })?;
    Ok((client, lan, account))
}

/// The page's connection and what it brought, for the app's whole life: `/watch` and Settings
/// share it, and going from one to the other finds it as it was.
#[derive(Clone, Copy)]
pub struct Session {
    ctx: Ctx,
    conn: Connection,
    /// pages that use it now (two for a moment, when one replaces the other), and changes of that
    pages: StoredValue<u32>,
    turns: StoredValue<u32>,
}

/// left this long, the connection closes
const AWAY_MS: i32 = 120_000;

impl Session {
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
            sites: RwSignal::new(vec![]),
            loaded: RwSignal::new(false),
            listed: RwSignal::new(0),
            listed_at: RwSignal::new(0),
            connects: RwSignal::new(0),
            vis_tick: RwSignal::new(0),
            now: RwSignal::new(util::now_ms()),
            drafts: RwSignal::new(HashMap::new()),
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
    let session = expect_context::<Session>();
    let Session { ctx, conn, .. } = session;
    let (need_login, free_gate) = (conn.need_login, conn.free_gate);
    provide_context(ctx);
    let recaps = Recaps::new();
    provide_context(recaps);
    // the Day page shown, by home: a new day keeps the page, another home makes a new one
    let recap_home = Memo::new(move |_| recaps.open.with(|o| o.as_ref().map(|o| o.0.site.with(|s| s.id.clone()))));
    let recap_day = Signal::derive(move || recaps.open.with(|o| o.as_ref().map_or_default(|o| o.1.clone())));
    // the first connection is taking a while
    let slow = RwSignal::new(false);
    let active_site = RwSignal::new(String::new());
    // (site_id, site_name, opener_selector)
    let add_modal = RwSignal::new(Option::<(String, String, String)>::None);

    session.enter();
    spawn_local(async move {
        util::sleep(1000).await;
        slow.try_set(true);
    });
    let ticker = util::Interval::new(30_000, move || {
        ctx.now.try_set(util::now_ms());
    });
    let ticker = StoredValue::new_local(Some(ticker));

    // Visibility-gated refresh: refresh immediately when returning to a stale tab
    let vis_listener = window_event_listener_untyped("visibilitychange", move |_| {
        if visible() {
            ctx.vis_tick.try_update(|n| *n += 1);
            if ctx.connected.get_untracked() && util::now_ms() - ctx.listed_at.get_untracked() >= 10_000 {
                ctx.refresh();
            }
        }
    });

    // Resolve active_site from ?site= -> localStorage["hc_last_site"] -> first alphabetical site
    let url_site_applied = StoredValue::new(false);
    Effect::new(move |_| {
        if !ctx.loaded.get() {
            return;
        }
        ctx.sites.with(|list| {
            if list.is_empty() {
                active_site.set(String::new());
                return;
            }
            if list.len() == 1 {
                let only = list[0].id.clone();
                if active_site.get_untracked() != only {
                    active_site.set(only);
                }
                return;
            }
            if !url_site_applied.get_value() {
                url_site_applied.set_value(true);
                if let Some(q) = util::param("site") {
                    if q == "all" || list.iter().any(|s| s.id == q) {
                        util::local_set("hc_last_site", &q);
                        active_site.set(q);
                        return;
                    }
                    if !ctx.fresh.get() {
                        // the list kept from last time may lack it: the new one says
                        url_site_applied.set_value(false);
                        return;
                    }
                    let first = list[0].id.clone();
                    util::local_set("hc_last_site", &first);
                    replace_url(&format!("/watch?site={first}{}", hash()));
                    active_site.set(first);
                    return;
                }
            }
            let cur = active_site.get_untracked();
            if cur == "all" || list.iter().any(|s| s.id == cur) {
                return;
            }
            if let Some(saved) = util::local_get("hc_last_site")
                && (saved == "all" || list.iter().any(|s| s.id == saved))
            {
                active_site.set(saved);
                return;
            }
            let first = list[0].id.clone();
            util::local_set("hc_last_site", &first);
            active_site.set(first);
        });
    });

    let panel = owner_control(ctx, &conn);
    on_cleanup(move || {
        vis_listener.remove();
        ticker.set_value(None);
        conn.open_panel.set_value(None);
        session.leave();
        if let Some(d) = util::window().document() {
            d.set_title("Old Phone Home Cam");
        }
    });

    let screen = Screen::new(ctx, need_login, active_site);
    home_title(ctx, screen.open, need_login, free_gate, active_site);
    let open = Callback::new(move |pick: Pick| screen.open(pick));
    let show = Callback::new(move |(home, w): (HomeCtx, Wanted)| screen.show(home, w));
    let nav = screen.nav();

    let show_all = Memo::new(move |_| ctx.sites.with(|v| v.len() >= 2) && active_site.get() == "all");
    let displayed_sites = Memo::new(move |_| {
        let cur = active_site.get();
        ctx.sites.with(|list| {
            if list.len() <= 1 || cur == "all" {
                list.clone()
            } else if let Some(s) = list.iter().find(|s| s.id == cur) {
                vec![s.clone()]
            } else {
                list.first().cloned().into_iter().collect()
            }
        })
    });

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
    let in_from_outside = greet_after_login(ctx, &conn);
    let close_panel = Callback::new(move |()| {
        panel.set(false);
        focus_soon("#owner-btn");
    });
    let close_notice = Callback::new(move |()| {
        screen.notice.set(None);
        focus_soon("#page-title");
    });
    let switch_home = Callback::new(move |target: String| {
        if active_site.get_untracked() == target {
            return;
        }
        frame.guard(move || {
            let label = if target == "all" { "All homes".to_string() } else { ctx.sites.with_untracked(|v| v.iter().find(|s| s.id == target).map_or_else(|| target.clone(), |s| s.name.clone())) };
            active_site.set(target.clone());
            util::local_set("hc_last_site", &target);
            replace_url(&format!("/watch?site={target}"));
            frame.say(format!("Showing {label}."), false);
        });
    });
    let open_add_modal = Callback::new(move |(site_id, site_name, opener): (String, String, String)| {
        add_modal.set(Some((site_id, site_name, opener)));
    });
    let close_add_modal = Callback::new(move |paired_cam_id: Option<String>| {
        let opener = add_modal.with_untracked(|m| m.as_ref().map(|x| x.2.clone()));
        add_modal.set(None);
        if let Some(cid) = paired_cam_id {
            focus_soon(card_sel(&cid));
        } else if let Some(sel) = opener {
            focus_soon(sel);
        }
    });
    let on_home_created = Callback::new(move |(id, name): (String, String)| {
        util::local_set("hc_last_site", &id);
        active_site.set(id.clone());
        replace_url(&format!("/watch?site={id}"));
        frame.say(format!("{name} created."), false);
        spawn_local(async move {
            ctx.reload().await;
            focus_soon("#page-title");
        });
    });

    view! {
        // the owner's log-in panel, above whichever screen shows
        <Show when=move || panel.get() && !ctx.owner.get()>
            <OwnerPanel on_done=logged_in on_cancel=close_panel />
        </Show>
        <div class="overview" style:display=move || if screen.open.with(Option::is_some) || recap_home.with(Option::is_some) { "none" } else { "" }>
            <Show when=move || need_login.get()>
                <LoginPage why=conn.why.into() on_done=in_from_outside />
            </Show>
            <Show when=move || free_gate.get()>
                <FreePlanGate />
            </Show>
            <Show when=move || !need_login.get() && !free_gate.get() && !ctx.loaded.get()>
                <Skeleton connecting=Signal::derive(move || slow.get() && frame.banner.with(Option::is_none)) />
            </Show>
            <Show when=move || ctx.loaded.get() && ctx.is_read_only()>
                <ReadOnlyBanner />
            </Show>
            <Show when=move || ctx.loaded.get() && ctx.quota_hit.get()>
                <div class="notice warn">
                    <div class="text">
                        <p class="l1">"Monthly viewing limit reached"</p>
                        " "
                        <p class="l2">{util::or_in_app("Upgrade or add extra viewing allowance to keep watching pictures and videos this month.", "Pictures and videos play again next month. On your home Wi-Fi there's no limit.")}</p>
                    </div>
                    {plan_link("Manage plan", "button secondary")}
                </div>
            </Show>
            {move || screen.notice.get().map(|(tone, l1, l2)| notice(tone, l1, l2, Some(("OK", close_notice))))}
            <Show when=move || ctx.loaded.get() && ctx.sites.with(|v| v.len() >= 2)>
                <HomeSwitcher active=active_site on_select=switch_home />
            </Show>
            <Show when=move || ctx.loaded.get() && show_all.get()>
                <h1 id="page-title" tabindex="-1">"Your homes"</h1>
            </Show>
            <Show when=move || ctx.loaded.get() && ctx.sites.with(Vec::is_empty)>
                <ZeroHomesPanel on_created=on_home_created />
            </Show>
            <For each=move || displayed_sites.get() key=|s| s.id.clone() let:site>
                <Home site=site several=show_all open=open wanted=screen.wanted show=show on_add_cam=open_add_modal />
            </For>
        </div>
        {move || screen.open.get().map(|(home, id, day)| view! { <CamView home=home id=id day=day nav=nav /> })}
        {move || recap_home.get().and_then(|_| recaps.open.get_untracked()).map(|(home, _)| view! { <DayPage home=home day=recap_day /> })}
        {move || add_modal.get().map(|(site_id, site_name, _)| view! {
            <AddCameraModal site_id=site_id site_name=site_name on_close=close_add_modal />
        })}
    }
}

/// Dedicated Cloud `Free` plan gate: convenience-pitched, zero `/ws/view` attempts (R1-Q1).
#[component]
fn FreePlanGate() -> impl IntoView {
    focus_soon("#page-title");
    if util::in_app() {
        return view! {
            <div class="empty">
                <h1 id="page-title" tabindex="-1">"Watch on your home Wi-Fi"</h1>
                <p>"This account has no cloud home. On your home Wi-Fi, watching from your own home computer is free."</p>
            </div>
        }
        .into_any();
    }
    view! {
        <section class="free-gate-wrap">
            <h1 id="page-title" tabindex="-1">"Watch your home from anywhere"</h1>
            <div class="panel free-gate">
                <h2>"Watch remotely without running a home computer"</h2>
                <p>"Tired of setting up a home computer and managing backups yourself? A Basic or Plus plan handles cloud storage, off-site backups, and remote viewing from anywhere—just scan a QR code and go."</p>
                <div class="actions">
                    <A href="/settings" attr:class="button">"See Cloud plans"</A>
                </div>
                <p class="hint free-note">"Prefer to self-host? Local home Wi-Fi viewing on your own computer is always free—no cloud plan required."</p>
            </div>
        </section>
    }
    .into_any()
}

/// A link to the plans, where they may be spoken of ([`util::in_app`]).
pub(super) fn plan_link(label: &'static str, class: &'static str) -> Option<impl IntoView> {
    (!util::in_app()).then(|| view! { <A href="/settings" attr:class=class>{label}</A> })
}

/// Calm ReadOnly grace banner at top of `/watch` (R1-Q1).
#[component]
fn ReadOnlyBanner() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let headline = move || {
        let acc = ctx.account.get();
        let tz = ctx.sites.with(|v| v.first().map(|s| s.tz.clone())).unwrap_or_else(util::browser_tz);
        if let Some(since) = acc.read_only_since {
            let until_ms = (since.saturating_add(READ_ONLY_GRACE_SECS) as i64) * 1000;
            let date = time::day_label(until_ms, &tz, ctx.now.get(), true);
            format!("Read-only mode · Saved cloud videos stay available until {date}.")
        } else {
            "Read-only mode · Saved cloud videos stay available during your 30-day grace window.".into()
        }
    };
    view! {
        <div class="notice warn">
            <div class="text">
                <p class="l1">{headline}</p>
                " "
                <p class="l2">{util::or_in_app("Renew to resume automatic backups, live viewing, and QR pairing.", "Backups, live viewing and pairing are paused.")}</p>
            </div>
            {plan_link("Renew plan", "button secondary")}
        </div>
    }
}

/// Zero-Home Cloud inline creation panel (or ReadOnly / LAN fallback) (R1-Q2).
#[component]
fn ZeroHomesPanel(on_created: Callback<(String, String)>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let name = RwSignal::new(String::new());
    let err = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);
    let link_open = RwSignal::new(false);

    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let trimmed = name.get_untracked().trim().to_string();
        if trimmed.is_empty() {
            err.set(Some("⚠ Type a name for your home.".into()));
            focus_soon("#new-home-name");
            return;
        }
        if trimmed.chars().count() > 64 {
            err.set(Some("⚠ Use 64 characters or fewer.".into()));
            focus_soon("#new-home-name");
            return;
        }
        err.set(None);
        busy.set(true);
        let tz = util::browser_tz();
        spawn_local(async move {
            let body = serde_json::json!({ "name": trimmed, "tz": tz, "mode": "hosted" }).to_string();
            match util::fetch_method("POST", "/api/homes", Some(&body)).await {
                Ok((200 | 201, resp)) => {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&resp)
                        && let Some(id) = v["id"].as_str()
                    {
                        on_created.run((id.to_string(), trimmed));
                    } else {
                        err.try_set(Some("⚠ Couldn't create home: unexpected server reply. Try again.".into()));
                        focus_soon("#create-home-btn");
                    }
                }
                Ok((_, why)) => {
                    err.try_set(Some(format!("⚠ Couldn't create home: {}. Try again.", reason(&why))));
                    focus_soon("#create-home-btn");
                }
                Err(e) => {
                    err.try_set(Some(format!("⚠ Couldn't create home: {}. Try again.", reason(&e))));
                    focus_soon("#create-home-btn");
                }
            }
            busy.try_set(false);
        });
    };

    move || {
        if !ctx.lan.get() && ctx.is_read_only() {
            view! {
                <div class="empty">
                    <h1 id="page-title" tabindex="-1">"No homes yet"</h1>
                    <p>{util::or_in_app("Renew your plan to create a home and pair cameras.", "This account is read-only for now: it can't create a home or pair cameras.")}</p>
                    <div class="actions">{plan_link("Renew plan", "button")}</div>
                </div>
            }
            .into_any()
        } else if !ctx.lan.get() && ctx.account.with(|a| a.cloud_enabled) {
            view! {
                <section class="first-home-wrap">
                    <h1 id="page-title" tabindex="-1">"Set up your first home"</h1>
                    <div class="panel first-home">
                        <h2>"Name your home"</h2>
                        <p class="hint">"Give your home a name so you can start pairing spare phones as cameras. No home computer needed."</p>
                        <form novalidate on:submit=submit>
                            <div class="field">
                                <label for="new-home-name">"Home name"</label>
                                <input id="new-home-name" maxlength="64" placeholder="e.g. Home, Apartment, Cabin"
                                    aria-invalid=move || err.with(Option::is_some).to_string()
                                    prop:value=move || name.get()
                                    on:input=move |e| name.set(event_target_value(&e)) />
                                {move || err.get().map(|e| view! { <p class="field-error" role="alert">{e}</p> })}
                            </div>
                            <div class="actions">
                                <button type="submit" id="create-home-btn" disabled=move || busy.get() aria-busy=move || busy.get().to_string()>
                                    {move || if busy.get() { "Creating…" } else { "Create home" }}
                                </button>
                            </div>
                        </form>
                        <hr class="modal-divider" />
                        <button type="button" class="quiet fold-btn" aria-expanded=move || link_open.get().to_string()
                            on:click=move |_| link_open.update(|o| *o = !*o)>
                            {move || if link_open.get() { "Have a home computer? Link a self-hosted home instead ▴" } else { "Have a home computer? Link a self-hosted home instead ▾" }}
                        </button>
                        <Show when=move || link_open.get()>
                            <p class="hint link-guide">"Install Old Phone Home Cam on a computer at home and create the home here. Then make its setup token in "<A href=util::settings_url()>"Settings"</A>", under Home computer."</p>
                        </Show>
                    </div>
                </section>
            }
            .into_any()
        } else {
            view! {
                <div class="empty">
                    <h1 id="page-title" tabindex="-1">"No home linked yet"</h1>
                    <p>"Install Old Phone Home Cam on a computer at home and link it to this server. Its cameras will show here."</p>
                </div>
            }
            .into_any()
        }
    }
}

/// Compute a quick status dot + short status label for one home in `<HomeSwitcher>`.
fn site_quick_status(ctx: Ctx, site: &SiteInfo) -> (Dot, &'static str) {
    if !ctx.connected.get() {
        return (Dot::Unknown, "Not connected");
    }
    let meta = ctx.home_meta.with(|m| m.get(&site.id).cloned());
    if let Some(m) = meta {
        if !m.is_hosted_only() && !m.agent_connected && m.direct_cameras_online == 0 {
            return (Dot::Danger, "Offline");
        }
        if m.is_hybrid_partial_offline() {
            return (Dot::Warn, "Home computer offline");
        }
    }
    if site.cameras.iter().any(|c| !c.pending && !c.online && !c.settings.retired) {
        (Dot::Danger, "Camera offline")
    } else if site.cameras.iter().any(|c| c.pending) {
        (Dot::Warn, "Needs a look")
    } else {
        (Dot::Ok, "All good")
    }
}

/// Multi-home switcher: pills for 2–4 homes, accessible `<select>` for 5+, plus "All homes" where
/// they can show together (R1-Q2).
#[component]
pub(super) fn HomeSwitcher(active: RwSignal<String>, on_select: Callback<String>, #[prop(default = true)] all: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let list = ctx.sites.get();
        if list.len() >= 5 {
            view! {
                <div class="home-switcher-select">
                    <label for="home-select" class="sr">"Switch home"</label>
                    <select id="home-select" prop:value=move || active.get() on:change=move |e| on_select.run(event_target_value(&e))>
                        {list.into_iter().map(|s| {
                            let (_, label) = site_quick_status(ctx, &s);
                            let id = s.id.clone();
                            view! { <option value=id>{format!("{} — {label}", s.name)}</option> }
                        }).collect_view()}
                        {all.then(|| view! { <option value="all">"All homes"</option> })}
                    </select>
                </div>
            }
            .into_any()
        } else {
            view! {
                <nav class="home-switcher" aria-label="Homes">
                    {list.into_iter().map(|s| {
                        let id = StoredValue::new(s.id.clone());
                        let name = s.name.clone();
                        let name_title = s.name.clone();
                        let (dot, _) = site_quick_status(ctx, &s);
                        let is_active = move || id.with_value(|i| active.get() == *i);
                        view! {
                            <button type="button" class="pill" class:active=is_active
                                aria-current=move || if is_active() { Some("page") } else { None }
                                title=name_title
                                on:click=move |_| on_select.run(id.get_value())>
                                <i class=dot.class() aria-hidden="true"></i>
                                <span class="pill-label">{name}</span>
                            </button>
                        }
                    }).collect_view()}
                    {all.then(|| {
                        let is_all = move || active.get() == "all";
                        view! {
                            <button type="button" class="pill" class:active=is_all
                                aria-current=move || if is_all() { Some("page") } else { None }
                                on:click=move |_| on_select.run("all".into())>
                                <span class="pill-label">"All homes"</span>
                            </button>
                        }
                    })}
                </nav>
            }
            .into_any()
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
            ctx.frame.say("Logged in.", false);
            spawn_local(async move {
                // the camera the address names opens a moment after the homes
                for _ in 0..30 {
                    if focus(if address().is_some() { "#cam-title" } else { "#page-title" }) {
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
fn owner_control(ctx: Ctx, conn: &Connection) -> RwSignal<bool> {
    let conn = *conn;
    let (frame, need_login, free_gate) = (ctx.frame, conn.need_login, conn.free_gate);
    let panel = RwSignal::new(false);
    Effect::new(move |_| {
        let ready = ctx.loaded.get() || free_gate.get();
        let ctl = if need_login.get() || !ready {
            OwnerCtl::None
        } else if ctx.owner.get() {
            OwnerCtl::Owner
        } else if ctx.lan.get() {
            OwnerCtl::LogIn { open: panel.get() }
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
        panel.update(|o| *o = !*o);
        if panel.get_untracked() {
            util::window().scroll_to_with_x_and_y(0.0, 0.0);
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

/// The tab's title: the active home's name, while no camera is open.
fn home_title(ctx: Ctx, open: RwSignal<Option<(HomeCtx, String, Option<String>)>>, need_login: RwSignal<bool>, free_gate: RwSignal<bool>, active_site: RwSignal<String>) {
    Effect::new(move |_| {
        if open.with(Option::is_some) || need_login.get() {
            return;
        }
        let t = if free_gate.get() {
            "Watch your home from anywhere · Old Phone Home Cam".into()
        } else {
            let cur = active_site.get();
            ctx.sites.with(|s| match s.as_slice() {
                [] => "Set up your first home · Old Phone Home Cam".into(),
                [one] => format!("{} · Old Phone Home Cam", one.name),
                _ if cur == "all" => "Your homes · Old Phone Home Cam".into(),
                list => list.iter().find(|h| h.id == cur).map_or_else(|| "Your homes · Old Phone Home Cam".into(), |h| format!("{} · Old Phone Home Cam", h.name)),
            })
        };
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
    fn new(ctx: Ctx, need_login: RwSignal<bool>, active_site: RwSignal<String>) -> Self {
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
        // Resolve deep-linked camera: focus its home if approved, focus waiting card if pending,
        // or show missing notice if absent.
        Effect::new(move |_| {
            let Some(id) = s.wanted.with(|w| w.as_ref().map(|w| w.0.clone())) else { return };
            if !ctx.loaded.get() {
                return;
            }
            let found = ctx.sites.with(|v| {
                for h in v {
                    if let Some(c) = h.cameras.iter().find(|c| c.id == id) {
                        return Some((h.id.clone(), c.name.clone(), c.pending));
                    }
                }
                None
            });
            match found {
                // the list kept from last time may lack it: the new one says
                None if !ctx.fresh.get() => {}
                Some((site_id, _, false)) => {
                    let cur = active_site.get_untracked();
                    if cur != "all" && cur != site_id {
                        active_site.set(site_id);
                    }
                }
                Some((site_id, name, true)) => {
                    s.wanted.set(None);
                    let cur = active_site.get_untracked();
                    if cur != "all" && cur != site_id {
                        active_site.set(site_id);
                    }
                    replace_url(&watch_base_url());
                    s.notice.set(Some(("info", format!("{name} is waiting for approval."), String::new())));
                    let cam_id = id;
                    request_animation_frame(move || {
                        if let Some(el) = util::window().document().and_then(|d| d.query_selector(&format!(".cam.waiting[data-cam=\"{cam_id}\"]")).ok().flatten()) {
                            let o = web_sys::ScrollIntoViewOptions::new();
                            o.set_block(web_sys::ScrollLogicalPosition::Center);
                            o.set_behavior(if calm() { web_sys::ScrollBehavior::Auto } else { web_sys::ScrollBehavior::Smooth });
                            el.scroll_into_view_with_scroll_into_view_options(&o);
                        }
                    });
                }
                None => {
                    s.wanted.set(None);
                    replace_url(&watch_base_url());
                    s.notice.set(Some(("info", "That camera isn't in this home any more.".into(), String::new())));
                }
            }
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
            replace_url(&watch_base_url());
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
            replace_url(&watch_base_url());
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

/// One home: its name, its status, a camera waiting to join, the cameras.
#[component]
fn Home(
    site: SiteInfo,
    several: Memo<bool>,
    open: Callback<Pick>,
    wanted: RwSignal<Option<Wanted>>,
    show: Callback<(HomeCtx, Wanted)>,
    on_add_cam: Callback<(String, String, String)>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = site.id;
    let add_btn_id = StoredValue::new(format!("add-cam-{id}"));
    let hero_btn_id = StoredValue::new(format!("add-cam-hero-{id}"));
    let home = HomeCtx::follow(ctx, id);
    let site = home.site;
    // a camera of this home the address asked for opens
    Effect::new(move |_| {
        let Some(w) = wanted.get() else { return };
        if site.with(|s| s.cameras.iter().any(|c| c.id == w.0 && !c.pending)) {
            wanted.set(None);
            show.run((home, w));
        }
    });

    // approved cameras online, then offline (by name), then the ones waiting to join
    let order = Memo::new(move |_| {
        site.with(|s| {
            let mut v: Vec<_> = s.cameras.iter().map(|c| ((c.pending, !c.online, c.name.to_lowercase()), c.id.clone())).collect();
            v.sort();
            v.into_iter().map(|(_, id)| id).collect::<Vec<_>>()
        })
    });
    let waiting = Memo::new(move |_| site.with(|s| s.cameras.iter().filter(|c| c.pending).map(|c| c.name.clone()).collect::<Vec<_>>()));
    let has_cams = Memo::new(move |_| site.with(|s| !s.cameras.is_empty()));
    let notifications = Notifications::new(ctx, home);
    // "3 of 4 online. Tap one to watch it live."
    let online = move || {
        let (up, all) = site.with(|s| {
            let kept = || s.cameras.iter().filter(|c| !c.pending && !c.settings.retired);
            (kept().filter(|c| c.online).count(), kept().count())
        });
        let tap = "Tap one to watch it live.";
        match (up, all) {
            (_, 0) => String::new(),
            _ if !ctx.connected.get() => tap.into(),
            _ if home.offline() => "The home is offline. Live video waits until it's back.".into(),
            (0, 1) => "Offline. Tap it to see its videos.".into(),
            (0, _) => "All offline. Tap one to see its videos.".into(),
            (up, all) if up == all => format!("All online. {tap}"),
            (up, all) => format!("{up} of {all} online. {tap}"),
        }
    };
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

    let cloud_paid = move || !ctx.lan.get() && ctx.owner.get() && !ctx.is_read_only();
    let cam_href = move || format!("/camera?site={}", site.with(|s| s.id.clone()));
    let open_add_modal = move |_| {
        let (sid, sname) = site.with_untracked(|s| (s.id.clone(), s.name.clone()));
        on_add_cam.run((sid, sname, format!("#{}", add_btn_id.get_value())));
    };
    let open_hero_modal = move |_| {
        let (sid, sname) = site.with_untracked(|s| (s.id.clone(), s.name.clone()));
        on_add_cam.run((sid, sname, format!("#{}", hero_btn_id.get_value())));
    };

    view! {
        <section class="home" node_ref=section>
            <div class="home-bar">
                {move || if several.get() {
                    view! { <h2 class="home-name">{move || site.with(|s| s.name.clone())}</h2> }.into_any()
                } else {
                    view! { <h1 id="page-title" tabindex="-1">{move || site.with(|s| s.name.clone())}</h1> }.into_any()
                }}
                <Bell n=notifications />
            </div>
            <NotificationDrawer n=notifications />
            <RecapCard home=home />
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
            <Show when=move || has_cams.get()>
                // the recap above is yesterday: this is where now starts
                <div class="cams-head">
                    <div>
                        {move || if several.get() { view! { <h3>"Cameras"</h3> }.into_any() } else { view! { <h2>"Cameras"</h2> }.into_any() }}
                        <p class="hint">{online}</p>
                    </div>
                    // with none yet, the button is in the empty page below
                    <Show when=move || ctx.owner.get()>
                        <button type="button" id=add_btn_id.get_value() class="icon-btn framed" title="Add camera" aria-label="Add camera" disabled=move || ctx.is_read_only() on:click=open_add_modal>
                            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"></path></svg>
                        </button>
                    </Show>
                </div>
                <Show when=move || ctx.owner.get() && ctx.is_read_only()>
                    <p class="hint">{util::or_in_app("Renew plan to add cameras. ", "This account is read-only for now: it can't add cameras.")}{plan_link("Renew plan", "")}</p>
                </Show>
                <div class="cams">
                    <For each=move || order.get() key=Clone::clone let:id>
                        <CamTile home=home id=id open=open />
                    </For>
                </div>
            </Show>
            <Show when=move || !has_cams.get()>
                <div class="empty">
                    {move || if ctx.is_read_only() {
                        view! {
                            <h2>"No cameras in this home"</h2>
                            <p>{util::or_in_app("Renew your plan to pair cameras.", "This account is read-only for now: it can't pair cameras.")}</p>
                            <div class="actions">{plan_link("Renew plan", "button secondary")}</div>
                        }.into_any()
                    } else if cloud_paid() {
                        view! {
                            <h2>"Add your first camera"</h2>
                            <p>"Grab an old Android phone, install Old Phone Home Cam, and scan a QR code to start watching—no password needed on the phone."</p>
                            <div class="actions">
                                <button type="button" id=hero_btn_id.get_value() on:click=open_hero_modal>"+ Add camera (QR)"</button>
                                <a class="button secondary" href=cam_href>"Use this device as a camera"</a>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <h2>"No cameras yet"</h2>
                            <p>"Turn an old phone or laptop into a camera: open this app on it, at home, and choose “Use this device as a camera”."</p>
                            <div class="actions">
                                <a class="button secondary" href="/camera">"Use this device as a camera"</a>
                            </div>
                        }.into_any()
                    }}
                </div>
            </Show>
            // the files themselves are on the home computer: its own page only
            <Show when=move || ctx.lan.get()>
                <p class="files-link hint">"The videos as files, as the home computer keeps them: "<a href="/files/" target="_blank">"open the video folder"</a>"."</p>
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
    free_gate: RwSignal<bool>,
    /// a newer connection loop ends an older one (and leaving the page ends both)
    generation: StoredValue<u32>,
    /// whether the agent serves this page, once known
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
                util::local_set(&lan_session_key(&c), "");
            }
            ctx.owner.set(false);
            // a new session, without the owner's
            self.restart();
        } else {
            util::fetch_text("/api/logout", Some("{}")).await?;
            self.signed_out(Some("You logged out."));
        }
        ctx.frame.say("Logged out.", false);
        Ok(())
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
                Ok((c, lan, account)) => {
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
                    self.need_login.set(false);
                    self.free_gate.set(false);
                    ctx.client.set(Some(c.clone()));
                    ctx.connected.set(true);
                    ctx.starting.set(false);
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
                        self.banner(Some(Banner::new(Tone::Warn, "Connection lost. Reconnecting…", "")));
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
                        let why = "Your login has ended. Log in again to keep watching.";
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
                        let more = if lost { "Check that it's on. This page updates by itself when it's back." } else { "Check that it's on and connected to the Wi-Fi. This page updates by itself." };
                        Banner::new(Tone::Danger, "The home computer isn't answering. Trying again…", more)
                    } else {
                        leptos::logging::log!("connect: {e}");
                        Banner::new(Tone::Warn, "Can't reach the server right now. Trying again…", "Check your internet. This page updates by itself.")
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

/// Where this browser keeps its owner session with a home's agent.
pub(super) fn lan_session_key(c: &Client) -> String {
    format!("hc_owner:{}", c.site())
}
