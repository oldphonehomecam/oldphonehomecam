//! Settings (`/settings`; `/account`, which the Android app's tab opens, is the same page): the
//! home's, its cameras', and the account's (docs/design/09-settings.md). On the home computer's
//! own page there is no account: only the home's video and its cameras.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_navigate;
use proto::{Between, Camera};
use wasm_bindgen::JsCast;

use super::account::{AccountPart, AddHome, DataPart, LogOut};
use super::cam::cam_state;
use super::login::{LoginPage, OwnerPanel};
use super::settings::{CamSettings, VideoKept};
use super::{AccountInfo, Connection, Ctx, Dot, HomeCtx, HomeSwitcher, Session, address, focus_soon, greet_after_login, history_go, notice, push_url, reason, replace_url};
use crate::start::set_title;
use crate::util::{self, Res};
use crate::{cache, net};

/// One thing asked of the server from a row: busy meanwhile, and what went wrong.
#[derive(Clone, Copy)]
pub(super) struct Op {
    pub busy: RwSignal<bool>,
    pub err: RwSignal<String>,
}

impl Op {
    pub(super) fn new() -> Self {
        Self { busy: RwSignal::new(false), err: RwSignal::new(String::new()) }
    }

    /// Ask, then `ok` with the answer; else say "Couldn't <what>: <why>".
    pub(super) fn run(self, what: &'static str, ask: impl Future<Output = Res<(u16, String)>> + 'static, ok: impl FnOnce(String) + 'static) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.err.set(String::new());
        spawn_local(async move {
            let r = ask.await;
            // the row may have gone meanwhile
            if self.busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok((200..=299, body)) => ok(body),
                Ok((_, why)) | Err(why) => self.err.set(format!("⚠ Couldn't {what}: {}. Try again.", reason(why.trim()))),
            }
        });
    }

    pub(super) fn error(self) -> impl IntoView {
        view! { <span class="field-error block" role="alert">{self.err}</span> }
    }
}

/// A row that opens to its form: what it is, how it is set now, and what the form does (`verb`).
#[component]
pub(super) fn Fold(title: &'static str, #[prop(into)] line: Signal<String>, #[prop(default = "Change")] verb: &'static str, open: RwSignal<bool>, children: ChildrenFn) -> impl IntoView {
    let children = StoredValue::new(children);
    let id = StoredValue::new(format!("set-{}", util::random_id(6)));
    view! {
        <div class="fold">
            <button type="button" class="bare fold-head" aria-expanded=move || open.get().to_string() aria-controls=id.get_value() on:click=move |_| open.update(|o| *o = !*o)>
                <span class="text"><span class="title">{title}</span><span class="sub">{line}</span></span>
                <span class="fold-hint">{move || if open.get() { "Hide ▴".to_string() } else { format!("{verb} ▾") }}</span>
            </button>
            <Show when=move || open.get()>
                <div class="keep-form set-form" id=id.get_value()>{children.with_value(|c| c())}</div>
            </Show>
        </div>
    }
}

/// The time zones this browser knows, and `now` if it isn't one of them.
fn zones(now: &str) -> Vec<String> {
    let intl = util::get(&util::window().into(), "Intl");
    let known = util::get(&intl, "supportedValuesOf").dyn_into::<js_sys::Function>().ok().and_then(|f| f.call1(&intl, &"timeZone".into()).ok());
    let mut v: Vec<String> = known.map_or_default(|a| js_sys::Array::from(&a).iter().filter_map(|z| z.as_string()).collect());
    if !v.iter().any(|z| z == now) {
        v.insert(0, now.to_string());
    }
    v
}

/// A time zone as people write it: "America/Sao Paulo".
fn zone_words(tz: &str) -> String {
    tz.replace('_', " ")
}

#[component]
pub(super) fn Zones(id: &'static str, value: RwSignal<String>) -> impl IntoView {
    let now = value.get_untracked();
    view! {
        <div class="field">
            <label for=id>"Time zone"</label>
            <select id=id on:change=move |e| value.set(event_target_value(&e))>
                {zones(&now).into_iter().map(|z| view! { <option value=z.clone() selected=z == now>{zone_words(&z)}</option> }).collect_view()}
            </select>
        </div>
    }
}

/// The page's address without the camera it shows.
fn base_url() -> String {
    let l = util::window().location();
    format!("{}{}", l.pathname().unwrap_or_default(), l.search().unwrap_or_default())
}

/// The camera whose settings show over the list, with its own address and history entry.
#[derive(Clone, Copy)]
struct CamScreen {
    open: RwSignal<Option<String>>,
    /// opened from the list (Back returns to it), not by a link
    pushed: StoredValue<bool>,
    scroll: StoredValue<f64>,
}

impl CamScreen {
    fn new() -> Self {
        let s = Self { open: RwSignal::new(address().map(|a| a.0)), pushed: StoredValue::new(false), scroll: StoredValue::new(0.0) };
        let popped = window_event_listener(leptos::ev::popstate, move |_| match address() {
            Some((id, ..)) => {
                s.pushed.set_value(true);
                s.open.set(Some(id));
            }
            None => s.shut(),
        });
        on_cleanup(move || popped.remove());
        s
    }

    fn show(self, id: &str) {
        self.scroll.set_value(util::window().scroll_y().unwrap_or(0.0));
        push_url(&format!("{}#camera={id}", base_url()));
        self.pushed.set_value(true);
        self.open.set(Some(id.to_string()));
    }

    /// The list again, where it was.
    fn shut(self) {
        let Some(id) = self.open.get_untracked() else { return };
        self.pushed.set_value(false);
        self.open.set(None);
        let y = self.scroll.get_value();
        request_animation_frame(move || {
            util::window().scroll_to_with_x_and_y(0.0, y);
            focus_soon(format!("[data-cam=\"{id}\"]"));
        });
    }

    fn back(self) {
        if self.pushed.get_value() {
            history_go(-1);
        } else {
            replace_url(&base_url());
            self.shut();
        }
    }
}

/// The account as it is now, not as it was when the connection opened.
fn read_account(conn: Connection) {
    let ctx = conn.ctx;
    if !ctx.connected.get_untracked() {
        return;
    }
    spawn_local(async move {
        let Ok(me) = net::me().await else { return };
        if me["lan"].as_bool() != Some(true) && me["owner"].as_bool() != Some(true) {
            return conn.signed_out(Some("Your login has ended. Log in again."));
        }
        cache::put("me", &me);
        ctx.account.set(AccountInfo::from_me(&me));
    });
}

type News = RwSignal<Option<(&'static str, String, String)>>;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let session = expect_context::<Session>();
    let Session { ctx, conn, .. } = session;
    let frame = ctx.frame;
    provide_context(ctx);
    session.enter();
    let screen = CamScreen::new();
    on_cleanup(move || session.leave());

    // the home shown: the address's, else the last one watched, else the first
    let pick = RwSignal::new(util::param("site").or_else(|| util::local_get("hc_last_site")).unwrap_or_default());
    let shown = Memo::new(move |_| ctx.sites.with(|v| pick.with(|p| v.iter().find(|s| s.id == *p)).or_else(|| v.first()).map(|s| s.id.clone())));
    let active = RwSignal::new(String::new());
    Effect::new(move |_| active.set(shown.get().unwrap_or_default()));
    let news: News = RwSignal::new(None);
    let deleted = RwSignal::new(Option::<String>::None);

    // a camera's settings asked for by the address: its home shows; gone, the page says so
    Effect::new(move |_| {
        let Some(id) = screen.open.get() else { return };
        let home = ctx.sites.with(|v| v.iter().find(|s| s.cameras.iter().any(|c| c.id == id && !c.pending)).map(|s| s.id.clone()));
        match home {
            Some(h) if shown.get_untracked().as_ref() != Some(&h) => pick.set(h),
            None if ctx.fresh.get() => {
                screen.back();
                if news.with_untracked(Option::is_none) {
                    news.set(Some(("info", "That camera isn't in this home any more.".into(), String::new())));
                }
            }
            _ => {}
        }
    });

    read_account(conn);
    Effect::new(move |_| {
        let out = conn.need_login.get();
        if out || ctx.loaded.get() || conn.free_gate.get() {
            frame.cloud_signed_in.set(!out && !ctx.lan.get() && ctx.owner.get());
        }
        if !out && screen.open.with(Option::is_none) {
            set_title("Settings · Old Phone Home Cam");
        }
    });

    let logged_in = greet_after_login(ctx, &conn);
    let ready = Memo::new(move |_| ctx.loaded.get() || conn.free_gate.get());
    // on the home Wi-Fi, whether this is the owner is known once connected
    let locked = Memo::new(move |_| ctx.lan.get() && !ctx.owner.get());
    let main = Memo::new(move |_| !conn.need_login.get() && ready.get() && !locked.get());
    let cloud = Memo::new(move |_| !ctx.lan.get());
    let no_homes = Memo::new(move |_| ctx.sites.with(Vec::is_empty));
    let list = move || if screen.open.with(Option::is_some) { "none" } else { "" };

    let navigate = StoredValue::new(use_navigate());
    let to_cameras = move || navigate.with_value(|n| n("/watch", NavigateOptions::default()));
    let switch = Callback::new(move |id: String| {
        frame.guard(move || {
            news.set(None);
            pick.set(id.clone());
        });
    });
    let created = Callback::new(move |(id, name): (String, String)| {
        spawn_local(async move {
            ctx.reload().await;
            // its page, for its first camera
            navigate.with_value(|n| n(&format!("/watch?site={id}"), NavigateOptions::default()));
            frame.say(format!("{name} created."), false);
            focus_soon("#page-title");
        });
    });

    view! {
        {move || deleted.get().map(|t| notice("ok", "Your account was deleted.".into(), t, None))}
        <Show when=move || conn.need_login.get()>
            <LoginPage why=conn.why.into() on_done=logged_in />
        </Show>
        <div class="set-page" style:display=move || if conn.need_login.get() { "none" } else { "" }>
            <div style:display=list>
                // the app has its own tab for the cameras, but not on the home Wi-Fi
                <Show when=move || !frame.embedded || ctx.lan.get()>
                    <button type="button" class="quiet back" on:click=move |_| frame.guard(to_cameras)>"‹ Cameras"</button>
                </Show>
                <h1 id="page-title" tabindex="-1">"Settings"</h1>
                {move || news.get().map(|(tone, l1, l2)| notice(tone, l1, l2, Some(("OK", Callback::new(move |()| news.set(None))))))}
                <Show when=move || !conn.need_login.get() && (!ready.get() || locked.get() && !ctx.connected.get())>
                    <div class="acc-wait" role="status" aria-label="Loading settings…"><div class="sk"></div><div class="sk"></div></div>
                </Show>
                <Show when=move || locked.get() && ctx.connected.get()>
                    <OwnerPanel on_done=Callback::new(move |()| { ctx.owner.set(true); frame.say("Logged in as the owner.", false); focus_soon("#page-title"); }) on_cancel=Callback::new(move |()| to_cameras()) />
                </Show>
                <Show when=move || main.get() && ctx.sites.with(|v| v.len() > 1)>
                    <HomeSwitcher active=active on_select=switch all=false />
                </Show>
            </div>
            <Show when=move || main.get()>
                <For each=move || shown.get() key=Clone::clone let:id>
                    <HomePart id=id screen=screen news=news />
                </For>
                <div style:display=list>
                    {move || cloud.get().then(|| view! {
                        {move || view! { <AddHome first=no_homes.get() on_created=created /> }}
                        <AccountPart conn=conn />
                        <DataPart conn=conn deleted=deleted />
                    })}
                    {move || (!cloud.get()).then(|| view! { <section class="set-part"><h2>"Owner"</h2><LogOut conn=conn /></section> })}
                </div>
            </Show>
        </div>
    }
}

/// One home's settings and its cameras; or, when one is open, that camera's.
#[component]
fn HomePart(id: String, screen: CamScreen, news: News) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = HomeCtx::follow(ctx, id);
    let site = home.site;
    let cams = Memo::new(move |_| {
        site.with(|s| {
            let mut v = s.cameras.clone();
            v.sort_by_key(|c| (c.pending, c.settings.retired, c.name.to_lowercase()));
            v
        })
    });
    let removed = Callback::new(move |name: String| {
        ctx.frame.say(format!("{name} removed."), false);
        news.set(Some(("ok", format!("{name} was removed."), "To bring it back, approve it again when it asks to join.".into())));
        screen.back();
        ctx.refresh();
    });
    // one screen per camera; a new list keeps it, and what is typed in it
    let open = Memo::new(move |_| screen.open.get().filter(|id| cams.with(|v| v.iter().any(|c| c.id == *id && !c.pending))));
    let one = move |id: String| {
        let cam = Memo::new(move |was: Option<&Option<Camera>>| cams.with(|v| v.iter().find(|c| c.id == id).cloned()).or_else(|| was.cloned().flatten()));
        let name = Memo::new(move |_| cam.with(|c| c.as_ref().map_or_default(|c| c.name.clone())));
        Effect::new(move |_| set_title(&format!("{} settings · Old Phone Home Cam", name.get())));
        view! { <CamSettings home=home cam=cam name=name back=Callback::new(move |()| screen.back()) back_to="Settings" removed=removed /> }
    };
    view! {
        <div style:display=move || if screen.open.with(Option::is_some) { "none" } else { "" }>
            <section class="set-part">
                <h2>{move || site.with(|s| s.name.clone())}</h2>
                <Show when=move || !ctx.lan.get()><NameRow home=home /></Show>
                <VideoKept home=home />
                <Show when=move || !ctx.lan.get()>
                    <RecapRow home=home />
                    <ComputerRow home=home />
                    <DeleteRow home=home />
                </Show>
            </section>
            <section class="set-part">
                <h2>"Cameras"</h2>
                <Show when=move || cams.with(Vec::is_empty)><p class="hint">"No cameras yet. "<a href=move || cameras_url(home)>"Add the first one"</a></p></Show>
                <ul class="set-cams">
                    {move || cams.get().into_iter().map(|c| view! { <li>{cam_row(home, ctx, &c, screen)}</li> }).collect_view()}
                </ul>
            </section>
        </div>
        {move || open.get().map(one)}
    }
}

/// "1080p · 15 frames a second", and what isn't as a new camera has it.
fn cam_line(c: &Camera) -> String {
    let s = &c.settings;
    let between = match s.between {
        Between::Pictures { every_s: 60 } | Between::Video { .. } => String::new(),
        Between::Pictures { every_s } => format!(" · a picture every {every_s} s"),
        Between::Nothing => " · no pictures between videos".into(),
    };
    let own = if s.keep.is_some() { " · its own place for video" } else { "" };
    let retired = if s.retired { "Retired · " } else { "" };
    format!("{retired}{}p · {} frames a second{between}{own}", s.max_height, s.fps)
}

/// A camera: opens its settings; one waiting to join is approved with its picture, on Cameras.
fn cam_row(home: HomeCtx, ctx: Ctx, c: &Camera, screen: CamScreen) -> impl IntoView + use<> {
    let id = c.id.clone();
    let (dot, words, _) = cam_state(ctx, home, c);
    let text = |line: String| {
        let offline = (dot == Dot::Danger && !c.pending).then(|| view! { <span class="sub danger">{words.clone()}</span> });
        view! {
            <i class=if c.pending { Dot::Warn } else { dot }.class() role="img" aria-label=words.clone()></i>
            <span class="text"><span class="title">{c.name.clone()}</span>{offline}<span class="sub">{line}</span></span>
        }
    };
    if c.pending {
        let href = cameras_url(home);
        return view! { <div class="set-row cam">{text("Waiting to join".into())}<a class="button secondary" href=href>"Review"</a></div> }.into_any();
    }
    view! {
        <button type="button" class="bare set-row cam" data-cam=id.clone() on:click=move |_| screen.show(&id)>
            {text(cam_line(c))}<span class="fold-hint" aria-hidden="true">"›"</span>
        </button>
    }
    .into_any()
}

/// The home's page, where cameras are added and approved.
fn cameras_url(home: HomeCtx) -> String {
    format!("/watch?site={}", home.site.with(|s| s.id.clone()))
}

fn home_url(home: HomeCtx, rest: &str) -> String {
    format!("/api/homes/{}{rest}", home.site.with_untracked(|s| s.id.clone()))
}

#[component]
fn NameRow(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let (name, tz) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    // closed, the form follows what is saved: each opening starts from it
    Effect::new(move |_| {
        if !open.get() {
            home.site.with(|s| {
                name.set(s.name.clone());
                tz.set(s.tz.clone());
            });
        }
    });
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            op.err.set("⚠ Type a name for the home.".into());
            return focus_soon("#home-name");
        }
        let (url, body) = (home_url(home, ""), serde_json::json!({ "name": n, "tz": tz.get_untracked() }).to_string());
        op.run("save it", async move { util::fetch_method("PATCH", &url, Some(&body)).await }, move |_| {
            ctx.frame.say("Saved.", false);
            spawn_local(async move {
                ctx.reload().await;
                open.try_set(false);
            });
        });
    };
    let line = Signal::derive(move || home.site.with(|s| format!("{} · {}", s.name, zone_words(&s.tz))));
    view! {
        <Fold title="Name and time zone" line=line open=open>
            <form novalidate on:submit=submit>
                <div class="field">
                    <label for="home-name">"Home name"</label>
                    <input id="home-name" type="text" maxlength="64" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) />
                </div>
                <Zones id="home-tz" value=tz />
                <p class="hint">"Video times and the daily recap follow the home's time zone."</p>
                {op.error()}
                <div class="actions">
                    <button type="submit" disabled=op.busy aria-busy=move || op.busy.get().to_string()>{move || if op.busy.get() { "Saving…" } else { "Save" }}</button>
                    <button type="button" class="quiet" on:click=move |_| open.set(false)>"Cancel"</button>
                </div>
            </form>
        </Fold>
    }
}

/// The daily recap by email, where the server sends it.
#[component]
fn RecapRow(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let to = Memo::new(move |_| home.meta(ctx).and_then(|m| m.recap_email));
    let on = Memo::new(move |_| home.meta(ctx).is_some_and(|m| m.recap_email_on));
    let switch = move |e: leptos::ev::Event| {
        let (want, url) = (event_target_checked(&e), home_url(home, "/recap-email"));
        let body = serde_json::json!({ "on": want }).to_string();
        op.run("change it", async move { util::fetch_method("PUT", &url, Some(&body)).await }, move |_| {
            let id = home.site.with_untracked(|s| s.id.clone());
            ctx.home_meta.update(|m| {
                if let Some(m) = m.get_mut(&id) {
                    m.recap_email_on = want;
                }
            });
            ctx.frame.say(if want { "Daily recap by email on." } else { "Daily recap by email off." }, false);
        });
    };
    // refused: the box goes back to what is saved
    let checked = move || {
        op.busy.track();
        on.get()
    };
    move || {
        to.get().map(|to| {
            view! {
                <label class="set-row">
                    <span class="text">
                        <span class="title">"Daily recap by email"</span>
                        <span class="sub">{move || if on.get() { format!("At 8:00, to {to}. Quiet days send nothing.") } else { "Off.".to_string() }}</span>
                        {op.error()}
                    </span>
                    <input type="checkbox" role="switch" prop:checked=checked disabled=op.busy on:change=switch />
                </label>
            }
        })
    }
}

/// The home computer's link to this account: its state, and a setup token for a new one.
#[component]
fn ComputerRow(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let (token, copied) = (RwSignal::new(Option::<String>::None), RwSignal::new(false));
    let has = Memo::new(move |_| home.meta(ctx).is_some_and(|m| m.has_agent));
    let line = Signal::derive(move || match home.meta(ctx) {
        Some(m) if m.agent_connected => "Connected.".to_string(),
        Some(m) if m.has_agent => "Offline.".into(),
        _ => "None. Cameras record straight to the cloud.".into(),
    });
    let make = move |_| {
        let url = home_url(home, "/token");
        op.run("make a setup token", async move { util::fetch_method("POST", &url, None).await }, move |body| {
            let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
            let origin = util::window().location().origin().unwrap_or_default();
            token.set(v["agent_token"].as_str().map(|t| format!("SERVER_URL={origin}\nSITE={}\nAGENT_TOKEN={t}", v["id"].as_str().unwrap_or_default())));
        });
    };
    // shown once: closing the row forgets it
    Effect::new(move |_| {
        if !open.get() {
            token.set(None);
            copied.set(false);
        }
    });
    let body = move || match token.get() {
        Some(t) => {
            let copy = t.clone();
            view! {
                <p>"Paste this into "<code>"~/.config/homecam/agent.env"</code>" on the home computer. It's shown only this once."</p>
                <pre class="code-box">{t}</pre>
                <div class="actions">
                    <button type="button" on:click=move |_| { util::copy_text(&copy); copied.set(true); }>{move || if copied.get() { "✓ Copied" } else { "Copy" }}</button>
                    <button type="button" class="quiet" on:click=move |_| open.set(false)>"Done"</button>
                </div>
            }
            .into_any()
        }
        None => view! {
            <p>"A Linux computer at home can keep the video too, and show the cameras when the internet is down. A setup token links it to this home."</p>
            {has.get().then(|| view! { <p class="warnstrip">"⚠ A new token disconnects the home computer linked now, until the new one is pasted there."</p> })}
            {op.error()}
            <div class="actions">
                <button type="button" class="secondary" disabled=move || op.busy.get() || !ctx.account.with(|a| a.cloud_enabled) aria-busy=move || op.busy.get().to_string() on:click=make>
                    {move || if op.busy.get() { "Making…" } else { "Make a setup token" }}
                </button>
                <button type="button" class="quiet" on:click=move |_| open.set(false)>"Cancel"</button>
            </div>
        }
        .into_any(),
    };
    view! { <Fold title="Home computer" line=line verb="Set up" open=open>{body}</Fold> }
}

#[component]
fn DeleteRow(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let erase = move |_| {
        let url = home_url(home, "");
        op.run("delete it", async move { util::fetch_method("DELETE", &url, None).await }, move |_| {
            ctx.frame.say("Home deleted.", false);
            ctx.refresh();
            focus_soon("#page-title");
        });
    };
    view! {
        <Fold title="Delete this home" line="With its cameras and all their recordings." verb="Delete" open=open>
            <p><strong>{move || format!("Delete {} and all its recordings? It can't be undone.", home.site.with(|s| s.name.clone()))}</strong></p>
            {op.error()}
            <div class="actions">
                <button type="button" class="danger" disabled=op.busy aria-busy=move || op.busy.get().to_string() on:click=erase>{move || if op.busy.get() { "Deleting…" } else { "Delete home" }}</button>
                <button type="button" class="quiet" on:click=move |_| open.set(false)>"Cancel"</button>
            </div>
        </Fold>
    }
}
