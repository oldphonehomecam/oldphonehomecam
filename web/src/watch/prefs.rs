//! Settings (`/settings`; `/account`, which the Android app's tab opens, is the same page): one list
//! with lines, in the order of how often each thing is wanted (docs/design/09-settings.md). On the
//! home computer's own page there is no account: only the cameras, their videos, the home computers.

use crate::locales::lang::Lang;
use crate::locales::{self, fill, rich, w};

use domain::Camera;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;

use super::account::{AccountRows, ClockRow, DataRows, LogOut, SpaceRows};
use super::camera::{exception, newest_still};
use super::computers::ComputerRows;
use super::health::space;
use super::login::{LoginPage, OwnerPanel};
use super::parts::{Ask, Header};
use super::settings::{CameraSettingsPage, Fold, Gone, Switch, VideoKept, choices, home_off, off_line};
use super::time::hour_label;
use super::{AccountInfo, Connection, Ctx, HomeCtx, Watching, address, focus_soon, greet_after_login, history_go, icon, notice, push_url, reason, replace_url};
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
    pub(super) fn run(self, failure: &'static str, ask: impl Future<Output = Res<(u16, String)>> + 'static, ok: impl FnOnce(String) + 'static) {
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
                Ok((_, why)) | Err(why) => self.err.set(fill(failure, &[("error", &reason(why.trim()))])),
            }
        });
    }

    pub(super) fn error(self) -> impl IntoView {
        view! { <span class="field-error block" role="alert">{self.err}</span> }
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
fn Zones(#[prop(into)] id: String, value: RwSignal<String>) -> impl IntoView {
    let now = value.get_untracked();
    view! {
        <div class="field">
            <label for=id.clone()>{w().settings_page.timezone}</label>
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
struct CameraScreen {
    open: RwSignal<Option<String>>,
    /// opened from the list (Back returns to it), not by a link
    pushed: StoredValue<bool>,
    scroll: StoredValue<f64>,
}

impl CameraScreen {
    fn new() -> Self {
        let s = Self { open: RwSignal::new(address().map(|a| a.camera)), pushed: StoredValue::new(false), scroll: StoredValue::new(0.0) };
        let popped = window_event_listener(leptos::ev::popstate, move |_| match address() {
            Some(super::Want { camera: id, .. }) => {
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
            focus_soon(format!("[data-camera=\"{id}\"]"));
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
            return conn.signed_out(Some(w().settings_page.your_login_has_ended_log));
        }
        cache::put("me", &me);
        ctx.account.set(AccountInfo::from_me(&me));
    });
}

type News = RwSignal<Option<(&'static str, String, String)>>;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let watching = expect_context::<Watching>();
    let Watching { ctx, conn, .. } = watching;
    let frame = ctx.frame;
    provide_context(ctx);
    watching.enter();
    let screen = CameraScreen::new();
    on_cleanup(move || watching.leave());

    let homes = Memo::new(move |_| ctx.homes.with(|v| v.iter().map(|s| s.id.clone()).collect::<Vec<_>>()));
    let news: News = RwSignal::new(None);
    let deleted = RwSignal::new(Option::<String>::None);

    // a camera's settings asked for by the address: its home shows them; gone, the page says so
    Effect::new(move |_| {
        let Some(id) = screen.open.get() else { return };
        let there = ctx.homes.with(|v| v.iter().flat_map(|s| &s.cameras).any(|c| c.id == id && !c.pending));
        if !there && ctx.fresh.get() {
            screen.back();
            if news.with_untracked(Option::is_none) {
                news.set(Some(("info", w().settings_page.that_camera_isnt_here_any.into(), String::new())));
            }
        }
    });

    read_account(conn);
    Effect::new(move |_| {
        let out = conn.need_login.get();
        if out || ctx.loaded.get() || conn.free_gate.get() {
            frame.cloud_signed_in.set(!out && !ctx.lan.get() && ctx.owner.get());
        }
        if !out && screen.open.with(Option::is_none) {
            set_title(w().page.title_settings);
        }
    });

    let logged_in = greet_after_login(ctx, &conn);
    let ready = Memo::new(move |_| ctx.loaded.get() || conn.free_gate.get());
    // on the home Wi-Fi, whether this is the owner is known once connected
    let locked = Memo::new(move |_| ctx.lan.get() && !ctx.owner.get());
    let main = Memo::new(move |_| !conn.need_login.get() && ready.get() && !locked.get());
    let cloud = Memo::new(move |_| !ctx.lan.get());
    let several = Memo::new(move |_| homes.with(|v| v.len() > 1));
    let no_homes = Memo::new(move |_| homes.with(Vec::is_empty));
    let list = move || if screen.open.with(Option::is_some) { "none" } else { "" };

    let navigate = StoredValue::new(use_navigate());
    let to_cameras = move || navigate.with_value(|n| n("/watch", NavigateOptions::default()));
    // the app has its own tab for the cameras, but not on the home Wi-Fi
    let back = (!frame.embedded || ctx.lan.get_untracked()).then(|| (Signal::stored(w().shared.your_cameras.to_string()), Callback::new(move |()| frame.guard(to_cameras))));
    let each = move |f: fn(HomeCtx, bool) -> AnyView| move || homes.get().into_iter().map(|id| f(HomeCtx::follow(ctx, id), several.get_untracked())).collect_view();
    view! {
        {move || deleted.get().map(|t| notice("ok", w().settings_page.your_account_was_deleted.into(), t, None))}
        <Show when=move || conn.need_login.get()>
            <LoginPage why=conn.why.into() on_done=logged_in />
        </Show>
        <div class="set-page" style:display=move || if conn.need_login.get() { "none" } else { "" }>
            <div style:display=list>
                {match back {
                    Some(b) => view! { <Header back=b title=w().settings.title id="page-title" /> }.into_any(),
                    None => view! { <Header title=w().settings.title id="page-title" /> }.into_any(),
                }}
                {move || news.get().map(|(tone, l1, l2)| notice(tone, l1, l2, Some((w().shared.ok, Callback::new(move |()| news.set(None))))))}
                <Show when=move || !conn.need_login.get() && (!ready.get() || locked.get() && !ctx.connected.get())>
                    <div class="acc-wait" role="status" aria-label=w().settings_page.loading_settings><div class="sk"></div><div class="sk"></div></div>
                </Show>
                <Show when=move || locked.get() && ctx.connected.get()>
                    <OwnerPanel on_done=Callback::new(move |()| { ctx.owner.set(true); frame.say(w().settings_page.logged_in_as_the_owner, false); focus_soon("#page-title"); }) on_cancel=Callback::new(move |()| to_cameras()) />
                </Show>
            </div>
            <Show when=move || main.get()>
                <For each=move || homes.get() key=Clone::clone let:id>
                    <HomePart id=id screen=screen news=news />
                </For>
                <div style:display=list>
                    <Show when=move || no_homes.get()>
                        <section class="set-part"><h2>{w().shared.cameras}</h2><p class="hint">{rich(w().settings_page.empty_cameras, |key| (key == "add").then(|| view! { <a href="/watch">{w().settings_page.add_the_first_one}</a> }.into_any()))}</p></section>
                    </Show>
                    <Show when=move || cloud.get() fallback=move || view! {
                        <section class="set-part">
                            {each(|h, _| view! { <ComputerRows home=h /> }.into_any())}
                            <ul class="set-list"><LanguageRow /><li><LogOut conn=conn /></li></ul>
                        </section>
                    }>
                        {each(|h, _| view! { <ComputerRows home=h /> }.into_any())}
                        <section class="set-part">
                            <h2>{w().settings_page.times_and_email}</h2>
                            <ul class="set-list">
                                {each(|h, many| view! { <RecapRow home=h several=many /> }.into_any())}
                                <ClockRow />
                                {each(|h, many| view! { <ZoneRow home=h several=many /> }.into_any())}
                                <LanguageRow />
                            </ul>
                        </section>
                        <section class="set-part">
                            <h2>{w().settings_page.account}</h2>
                            <AccountRows conn=conn />
                        </section>
                        <Rarely homes=homes several=several conn=conn deleted=deleted />
                    </Show>
                </div>
            </Show>
        </div>
    }
}

/// The language preference belongs to this browser, across accounts and homes: a row of the times
/// list (cloud) or of the computer list (at home).
#[component]
fn LanguageRow() -> impl IntoView {
    let open = RwSignal::new(false);
    let saved = locales::saved();
    let error = RwSignal::new(false);
    let label = |choice: Option<Lang>| choice.map_or_else(|| w().settings_page.language_automatic, Lang::name);
    let list = move || std::iter::once(None).chain(Lang::ALL.map(Some)).map(|choice| (choice, label(choice).to_string(), "")).collect();
    let choose = move |choice| error.set(!locales::choose(choice));
    view! {
        <li>
            <Fold title=Signal::stored(w().settings_page.language_title.to_string()) line=Signal::stored(label(saved).to_string()) open=open>
                {choices(w().settings_page.language_title, list, Signal::stored(saved), move |choice| label(*choice).into(), Signal::stored(false), choose)}
                <Show when=move || error.get()><p class="field-error" role="alert">{w().settings_page.language_save_error}</p></Show>
            </Fold>
        </li>
    }
}

/// What is rarely needed, folded: each home's name, computer and deletion, the data, the account's end.
#[component]
fn Rarely(homes: Memo<Vec<String>>, several: Memo<bool>, conn: Connection, deleted: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = conn.ctx;
    let open = RwSignal::new(false);
    view! {
        <section class="set-part">
            <ul class="set-list">
                <li>
                    <Fold id="set-rarely" title=Signal::stored(w().settings_page.rarely_needed.to_string()) line=Signal::stored(w().settings_page.names_home_computer_your_data.to_string()) open=open>
                        <ul class="set-list">
                            {move || homes.get().into_iter().map(|id| {
                                let home = HomeCtx::follow(ctx, id);
                                let many = several.get_untracked();
                                view! {
                                    <NameRow home=home several=many />
                                    <ComputerRow home=home several=many />
                                    {many.then(|| view! { <DeleteRow home=home /> })}
                                }
                            }).collect_view()}
                            <DataRows conn=conn deleted=deleted />
                        </ul>
                    </Fold>
                </li>
            </ul>
        </section>
    }
}

/// One home's cameras and videos; or, when one is open, that camera's settings.
#[component]
fn HomePart(id: String, screen: CameraScreen, news: News) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = HomeCtx::follow(ctx, id);
    let info = home.info;
    // with one home, there is no other to tell it from
    let several = Memo::new(move |_| ctx.homes.with(|v| v.len() > 1));
    let cameras = Memo::new(move |_| {
        info.with(|s| {
            let mut v = s.cameras.clone();
            v.sort_by_key(|c| (!c.pending, c.settings.retired, c.name.to_lowercase()));
            v
        })
    });
    if ctx.lan.get_untracked() {
        home.load_health(ctx);
    }
    let gone = Callback::new(move |g: Gone| {
        ctx.frame.say(g.said(), false);
        news.set(Some(g.notice()));
        screen.back();
        ctx.refresh();
    });
    // one screen per camera; a new list keeps it
    let open = Memo::new(move |_| screen.open.get().filter(|id| cameras.with(|v| v.iter().any(|c| c.id == *id && !c.pending))));
    let one = move |id: String| {
        let camera = Memo::new(move |was: Option<&Option<Camera>>| cameras.with(|v| v.iter().find(|c| c.id == id).cloned()).or_else(|| was.cloned().flatten()));
        let name = Memo::new(move |_| camera.with(|c| c.as_ref().map_or_default(|c| c.name.clone())));
        Effect::new(move |_| set_title(&fill(w().page.title_camera_settings, &[("name", &name.get())])));
        view! { <CameraSettingsPage home=home camera=camera name=name back=Callback::new(move |()| screen.back()) back_to=w().settings.title gone=gone /> }
    };
    let why = Memo::new(move |_| home_off(ctx, home));
    let add_url = move || format!("/watch?home_id={}#add", info.with(|s| s.id.clone()));
    let disk = Memo::new(move |_| home.health.with(|h| h.as_ref().map(|h| h.disk.clone())).filter(|d| d.total > 0));
    view! {
        <div style:display=move || if screen.open.with(Option::is_some) { "none" } else { "" }>
            <Show when=move || several.get()>
                <h2 class="set-home" translate="no">{move || info.with(|s| s.name.clone())}</h2>
            </Show>
            <section class="set-part">
                <h2>{w().shared.cameras}</h2>
                <ul class="set-list set-cameras">
                    {move || cameras.get().into_iter().map(|c| view! { <li>{camera_row(home, ctx, &c, screen)}</li> }).collect_view()}
                    <li><a class="srow add" href=add_url>{icon::plus()}<span class="text"><span class="title">{w().shared.add_camera}</span></span></a></li>
                </ul>
            </section>
            <section class="set-part">
                <h2>{w().settings_page.videos}</h2>
                {off_line(why.into())}
                <ul class="set-list">
                    <li><VideoKept home=home /></li>
                    {move || disk.get().map(|d| {
                        let (free, more) = space(&d, &home.tz());
                        view! { <li><div class="srow"><span class="text"><span class="title">{free}</span><span class="sub">{more}</span></span></div></li> }
                    })}
                    <Show when=move || !ctx.lan.get()><SpaceRows /></Show>
                </ul>
            </section>
        </div>
        {move || open.get().map(one)}
    }
}

/// A camera: its picture and name, and only an exception in words. One waiting to join leads to the
/// home's page, where it is let in with its picture.
fn camera_row(home: HomeCtx, ctx: Ctx, c: &Camera, screen: CameraScreen) -> impl IntoView + use<> {
    let id = c.id.clone();
    let pic = view! { <span class="pic" aria-hidden="true"><Picture home=home camera=c.clone() /></span> };
    let name = view! { <span class="title" translate="no">{c.name.clone()}</span> };
    if c.pending {
        let href = format!("/watch?home_id={}", home.info.with_untracked(|s| s.id.clone()));
        return view! {
            <a class="srow camera" href=href>{pic}<span class="text">{name}<span class="sub todo">{icon::todo()}{w().settings_page.wants_to_join}</span></span><span class="chev">{icon::next()}</span></a>
        }
        .into_any();
    }
    let what = exception(ctx, home, c, true).map(|e| {
        let bad = !c.settings.retired;
        view! { <span class="sub" class:bad=bad>{bad.then(icon::offline)}{e}</span> }
    });
    view! {
        <button type="button" class="bare srow camera" data-camera=id.clone() on:click=move |_| screen.show(&id)>
            {pic}<span class="text">{name}{what}</span><span class="chev">{icon::next()}</span>
        </button>
    }
    .into_any()
}

/// A camera's newest picture: the one this page already has, or asked for once.
#[component]
fn Picture(home: HomeCtx, camera: Camera) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = camera.id.clone();
    let url = Memo::new(move |_| ctx.pics.latest.with(|m| m.get(&id).map(|p| p.0.clone())));
    if url.get_untracked().is_none()
        && !camera.pending
        && let Some(c) = ctx.client.get_untracked()
    {
        let home_id = home.info.with_untracked(|s| s.id.clone());
        spawn_local(async move {
            if let Ok(Some(still)) = newest_still(&c, home_id, &camera).await
                && let Some(u) = ctx.pics.url(&c, &still.hash).await
            {
                ctx.pics.replace_latest(&camera.id, &still.hash, &u, still.t0);
            }
        });
    }
    move || url.get().map(|u| view! { <img src=u alt="" /> })
}

fn home_url(home: HomeCtx, rest: &str) -> String {
    format!("/api/homes/{}{rest}", home.info.with_untracked(|s| s.id.clone()))
}

fn home_row_title(home: HomeCtx, several: bool, title: &str, title_with_home: &str) -> String {
    if several { fill(title_with_home, &[("home", &home.info.with(|s| s.name.clone()))]) } else { title.into() }
}

/// Change a home's name or time zone, at once.
fn patch_home(ctx: Ctx, home: HomeCtx, op: Op, name: &str, tz: &str, done: &'static str) {
    let (url, body) = (home_url(home, ""), serde_json::json!({ "name": name, "tz": tz }).to_string());
    op.run(w().settings.save_failed, async move { util::fetch_method("PATCH", &url, Some(&body)).await }, move |_| {
        ctx.frame.say(done, false);
        spawn_local(async move {
            ctx.reload().await;
        });
    });
}

/// "Tokyo time, now 13:24"
fn zone_line(tz: &str) -> String {
    let city = zone_words(tz.rsplit('/').next().unwrap_or(tz));
    fill(w().settings_page.timezone_now, &[("city", &city), ("time", &super::time::hm(util::now_ms(), tz))])
}

#[component]
fn ZoneRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let tz = RwSignal::new(home.info.with_untracked(|s| s.tz.clone()));
    Effect::new(move |_| tz.set(home.info.with(|s| s.tz.clone())));
    Effect::new(move |was: Option<String>| {
        let now = tz.get();
        if was.as_ref().is_some_and(|w| *w != now) && home.info.with_untracked(|s| s.tz != now) {
            patch_home(ctx, home, op, &home.info.with_untracked(|s| s.name.clone()), &now, w().settings_page.time_zone_saved);
        }
        now
    });
    let line = Signal::derive(move || zone_line(&home.info.with(|s| s.tz.clone())));
    let why = Memo::new(move |_| home_off(ctx, home));
    view! {
        <li>
            <Fold title=Signal::stored(home_row_title(home, several, w().settings_page.timezone, w().settings_page.timezone_home)) line=line open=open>
                <fieldset disabled=move || why.with(Option::is_some) || op.busy.get()>
                    <Zones id=home.info.with_untracked(|s| format!("home-tz-{}", s.id)) value=tz />
                </fieldset>
                <p class="hint">{w().settings_page.video_times_and_the_daily}</p>
                {op.error()}
            </Fold>
        </li>
    }
}

#[component]
fn NameRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let typed = RwSignal::new(None::<String>);
    let field = StoredValue::new(home.info.with_untracked(|s| format!("home-name-{}", s.id)));
    let save = move || {
        // empty: the old one returns
        let Some(n) = typed.try_update(Option::take).flatten().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) else { return };
        if home.info.with_untracked(|s| s.name != n) {
            patch_home(ctx, home, op, &n, &home.info.with_untracked(|s| s.tz.clone()), w().settings_page.name_saved);
        }
    };
    let line = Signal::derive(move || home.info.with(|s| s.name.clone()));
    let title = if several { w().settings_page.this_homes_name } else { w().settings_page.the_homes_name };
    view! {
        <li>
            <Fold title=Signal::stored(title.to_string()) line=line open=open>
                <div class="field">
                    <label for=field.get_value()>{w().settings_page.name}</label>
                    <input id=field.get_value() type="text" maxlength="64" enterkeyhint="done" autocomplete="off" disabled=op.busy
                        prop:value=move || typed.get().unwrap_or_else(|| home.info.with(|s| s.name.clone()))
                        on:input=move |e| typed.set(Some(event_target_value(&e))) on:blur=move |_| save()
                        on:keydown=move |e: leptos::ev::KeyboardEvent| if e.key() == "Enter" { e.prevent_default(); save(); } />
                </div>
                {op.error()}
            </Fold>
        </li>
    }
}

/// The daily recap by email, where the server sends it.
#[component]
fn RecapRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let to = Memo::new(move |_| home.meta(ctx).and_then(|m| m.recap_email));
    let on = Memo::new(move |_| home.meta(ctx).is_some_and(|m| m.recap_email_on));
    let set = Callback::new(move |want: bool| {
        let url = home_url(home, "/recap-email");
        let body = serde_json::json!({ "on": want }).to_string();
        op.run(w().settings.change_failed, async move { util::fetch_method("PUT", &url, Some(&body)).await }, move |_| {
            let id = home.info.with_untracked(|s| s.id.clone());
            ctx.home_meta.update(|m| {
                if let Some(m) = m.get_mut(&id) {
                    m.recap_email_on = want;
                }
            });
            ctx.frame.say(if want { w().settings_page.daily_recap_by_email_on } else { w().settings_page.daily_recap_by_email_off }, false);
        });
    });
    let id = home.info.with_untracked(|s| format!("recap-{}", s.id));
    move || {
        to.get().map(|to| {
            let line = Signal::derive(
                move || if on.get() { fill(w().camera_settings.recap_on, &[("time", &hour_label(8)), ("to", &to)]) } else { fill(w().settings_page.off_it_would_go_to, &[("to", &to)]) },
            );
            view! {
                <li>
                    <Switch id=id.clone() title=Signal::stored(home_row_title(home, several, w().settings_page.recap_email, w().settings_page.recap_email_home)) line=line on=on off=op.busy set=set />
                    {op.error()}
                </li>
            }
        })
    }
}

/// The home computer's link to this account: its state, and a code for a new one.
#[component]
fn ComputerRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let (token, copied) = (RwSignal::new(Option::<String>::None), RwSignal::new(false));
    let asking = RwSignal::new(false);
    let has = Memo::new(move |_| home.meta(ctx).is_some_and(|m| m.has_computer));
    let line = Signal::derive(move || match home.meta(ctx) {
        Some(m) if m.computer_connected => w().settings_page.connected.to_string(),
        Some(m) if m.has_computer => w().settings_page.offline.into(),
        _ => w().settings_page.none_cameras_record_straight_to.into(),
    });
    let make = move || {
        asking.set(false);
        let url = home_url(home, "/token");
        op.run(w().settings.make_code_failed, async move { util::fetch_method("POST", &url, None).await }, move |body| {
            let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
            let origin = util::window().location().origin().unwrap_or_default();
            token.set(v["computer_token"].as_str().map(|t| format!("CLOUD_URL={origin}\nHOME_ID={}\nCOMPUTER_TOKEN={t}", v["id"].as_str().unwrap_or_default())));
        });
    };
    // shown once: closing the row forgets it
    Effect::new(move |_| {
        if !open.get() {
            token.set(None);
            copied.set(false);
            asking.set(false);
        }
    });
    let body = move || match token.get() {
        Some(t) => {
            let copy = t.clone();
            view! {
                <p>{rich(w().settings_page.computer_code, |key| (key == "path").then(|| view! { <code>"~/.config/homecam/cloud.env"</code> }.into_any()))}</p>
                <pre class="code-box">{t}</pre>
                <div class="actions">
                    <button type="button" on:click=move |_| { util::copy_text(&copy); copied.set(true); }>{move || if copied.get() { w().settings_page.copied } else { w().settings_page.copy }}</button>
                </div>
            }
            .into_any()
        }
        None => view! {
            <p class="hint">{w().settings_page.a_linux_computer_at_home}</p>
            <Show when=move || asking.get() fallback=move || view! {
                <div class="actions">
                    <button type="button" class="secondary" disabled=move || op.busy.get() || !ctx.account.with(|a| a.cloud_enabled) aria-busy=move || op.busy.get().to_string()
                        on:click=move |_| if has.get_untracked() { asking.set(true) } else { make() }>
                        {move || if op.busy.get() { w().settings_page.making } else { w().settings_page.make_a_new_code }}
                    </button>
                </div>
            }>
                <Ask question=w().settings_page.the_home_computer_is_cut.to_string() keep=w().shared.keep_it act=w().settings_page.make_a_new_code acting=w().settings_page.making
                    busy=op.busy.into() error=op.err on_keep=Callback::new(move |()| asking.set(false)) on_act=Callback::new(move |()| make()) />
            </Show>
            {op.error()}
        }
        .into_any(),
    };
    view! { <li><Fold title=Signal::stored(home_row_title(home, several, w().settings_page.home_computer, w().settings_page.home_computer_home)) line=line open=open>{body}</Fold></li> }
}

#[component]
fn DeleteRow(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let erase = Callback::new(move |()| {
        let url = home_url(home, "");
        op.run(w().settings.delete_failed, async move { util::fetch_method("DELETE", &url, None).await }, move |_| {
            ctx.frame.say(w().settings_page.home_deleted, false);
            ctx.refresh();
            focus_soon("#page-title");
        });
    });
    let name = move || home.info.with(|s| s.name.clone());
    view! {
        <li>
            <Fold title=Signal::derive(move || fill(w().settings_page.delete, &[("name", &name())])) line=Signal::stored(w().settings_page.with_its_cameras_and_all.to_string()) open=open>
                <Ask question=fill(w().settings_page.delete_home_confirm, &[("name", &home.info.with_untracked(|s| s.name.clone()))]) keep=w().shared.keep_it act=w().shared.delete acting=w().settings_page.deleting
                    busy=op.busy.into() error=op.err on_keep=Callback::new(move |()| open.set(false)) on_act=erase />
            </Fold>
        </li>
    }
}
