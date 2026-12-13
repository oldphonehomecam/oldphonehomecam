//! Watching: on the home network straight from the agent (anyone may watch; changes need the
//! owner password), from anywhere else through the server (the owner, logged in).
//! Cameras with their latest still, a day's periods with pictures, playback, live view.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Between, Camera, CameraSettings, Disk, Health, Keep, Kind, Ms, Period, Piece, Places, Query, SiteInfo};

use crate::folder;
use crate::client::Client;
use crate::net::Link;
use crate::player::{mime_of, Player};
use crate::util::{self, Res};
use wasm_bindgen::JsCast;

const DAY: Ms = 86_400_000;

/// Days since 1970-01-01 of a calendar date (proleptic Gregorian).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// The wall clock at `ms` in the home's timezone `tz` (the browser's own if empty or unknown):
/// year, month, day, hour, minute, second.
fn clock(ms: Ms, tz: &str) -> [i64; 6] {
    let o = js_sys::Object::new();
    for k in ["year", "month", "day", "hour", "minute", "second"] {
        util::set(&o, k, "numeric");
    }
    util::set(&o, "hourCycle", "h23");
    let ctor = js_sys::Reflect::get(&js_sys::Reflect::get(&js_sys::global(), &"Intl".into()).unwrap_or_default(), &"DateTimeFormat".into()).unwrap_or_default();
    let ctor: js_sys::Function = ctor.unchecked_into();
    let make = |o: &js_sys::Object| js_sys::Reflect::construct(&ctor, &js_sys::Array::of2(&"en-US".into(), o));
    let f = if tz.is_empty() { make(&o) } else {
        let with = js_sys::Object::assign(&js_sys::Object::new(), &o);
        util::set(&with, "timeZone", tz);
        make(&with).or_else(|_| make(&o)) // an unknown zone: the browser's
    };
    let mut out = [1970, 1, 1, 0, 0, 0];
    let Ok(f) = f else { return out };
    let f: js_sys::Intl::DateTimeFormat = f.unchecked_into();
    for part in f.format_to_parts(&js_sys::Date::new(&(ms as f64).into())).iter() {
        let v: i64 = util::get(&part, "value").as_string().and_then(|v| v.parse().ok()).unwrap_or(0);
        let i = match util::get(&part, "type").as_string().as_deref() {
            Some("year") => 0,
            Some("month") => 1,
            Some("day") => 2,
            Some("hour") => 3,
            Some("minute") => 4,
            Some("second") => 5,
            _ => continue,
        };
        out[i] = v;
    }
    out
}

/// Midnight (in the home's timezone) of the day containing `ms`.
fn midnight(ms: Ms, tz: &str) -> Ms {
    let [y, mo, d, h, mi, s] = clock(ms, tz);
    let day = days_from_civil(y, mo, d) * DAY;
    let offset = day + (h * 3600 + mi * 60 + s) * 1000 - (ms - ms.rem_euclid(1000));
    day - offset
}

fn time_of(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, s] = clock(ms, tz);
    format!("{h:02}:{mi:02}:{s:02}")
}

/// `2026-12-05` (`with_time`: `2026-12-05-09-24`), for file names.
fn stamp(ms: Ms, tz: &str, with_time: bool) -> String {
    let [y, mo, d, h, mi, _] = clock(ms, tz);
    if with_time { format!("{y}-{mo:02}-{d:02}-{h:02}-{mi:02}") } else { format!("{y}-{mo:02}-{d:02}") }
}

/// How long ago, in words: "now", "5 min ago", "3 h ago", "2 days ago".
fn ago(ms: Ms) -> String {
    let s = (util::now_ms() - ms).max(0) / 1000;
    match s {
        0..60 => "now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..172_800 => format!("{} h ago", s / 3600),
        _ => format!("{} days ago", s / 86_400),
    }
}

/// [`ago`], or "never" (no time, or zero).
fn ago_or_never(ms: Option<Ms>) -> String {
    ms.filter(|&t| t > 0).map(ago).unwrap_or_else(|| "never".into())
}

/// A day's recap as a file: `kitchen-cam-2026-12-10-recap.jpg`.
fn recap_file(camera: &str, day: Ms, tz: &str, ext: &str) -> String {
    util::file_name(camera, &format!("{}-recap", stamp(day, tz, false)), ext)
}

fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64)
}

fn day_of(ms: Ms, tz: &str) -> String {
    let [y, mo, d, ..] = clock(ms, tz);
    let wd = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][days_from_civil(y, mo, d).rem_euclid(7) as usize];
    let mon = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(mo - 1).clamp(0, 11) as usize];
    format!("{wd} {d} {mon} {y}")
}

fn blob_url(bytes: &[u8], mime: &str) -> Option<String> {
    let arr = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let o = web_sys::BlobPropertyBag::new();
    o.set_type(mime);
    let b = web_sys::Blob::new_with_u8_array_sequence_and_options(&arr, &o).ok()?;
    web_sys::Url::create_object_url_with_blob(&b).ok()
}

/// Pictures by hash, as object URLs.
#[derive(Clone, Copy)]
struct Pics(StoredValue<HashMap<String, String>, LocalStorage>);

impl Pics {
    fn new() -> Pics {
        Pics(StoredValue::new_local(HashMap::new()))
    }

    async fn url(self, c: &Client, hash: &str) -> Option<String> {
        if let Some(u) = self.0.with_value(|m| m.get(hash).cloned()) {
            return Some(u);
        }
        let b = c.fetch(hash).await.ok()?;
        let u = blob_url(&b, "image/jpeg")?;
        self.0.update_value(|m| {
            m.insert(hash.into(), u.clone());
        });
        Some(u)
    }
}

/// Connect: the home folder this browser picked (unless the page names a home or comes from an
/// agent), else the agent if this network has one (or the link names one), else the server.
async fn connect() -> Res<(Rc<Client>, String)> {
    if util::param("site").is_none() && util::param("via").is_none() && !crate::net::served_by_agent().await {
        if let Some(dir) = folder::saved().await {
            if folder::allowed(&dir, false).await {
                let f = folder::Folder::open(dir).await?;
                let mode = format!("from the folder {} (no live view without an agent)", f.name);
                return Ok((Client::folder(folder::Reader::new(f)), mode));
            }
        }
    }
    let mut sites: Vec<String> = util::param("site").into_iter().collect();
    if sites.is_empty() {
        sites = crate::discover().await.unwrap_or_default().into_iter().map(|f| f.id).collect();
    }
    // `?via=server` skips the agent (to check the outside path from home)
    if util::param("via").as_deref() == Some("server") {
        sites.clear();
    }
    for s in &sites {
        if let Ok((link, inc)) = Link::agent(s).await {
            return Ok((Client::start(link, inc, s).await?, "on the home network".into()));
        }
    }
    let me: serde_json::Value = serde_json::from_str(&util::fetch_text("/api/me", None).await?).map_err(|e| e.to_string())?;
    // a page served by the agent itself (LAN, no server): its socket, no login needed to watch
    let lan = me["lan"].as_bool().unwrap_or(false);
    if !lan && !me["owner"].as_bool().unwrap_or(false) {
        return Err("login".into());
    }
    let (link, inc) = Link::server().await?;
    let mode = if lan { "on the home network (from the agent)" } else { "through the server" };
    Ok((Client::start(link, inc, "").await?, mode.into()))
}

#[component]
pub fn Watch() -> impl IntoView {
    let client = RwSignal::new_local(None::<Rc<Client>>);
    let (mode, set_mode) = signal(String::new());
    let (error, set_error) = signal(String::new());
    let (need_login, set_need_login) = signal(false);
    let (owner, set_owner) = signal(false);
    let sites = RwSignal::new(Vec::<SiteInfo>::new());
    let selected = RwSignal::new(None::<(SiteInfo, Camera)>);
    let pics = Pics::new();
    // a newer connection loop ends an older one (and leaving the page ends both)
    let generation = StoredValue::new(0u32);

    let refresh = Callback::new(move |_: ()| {
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.query::<Vec<SiteInfo>>(Query::Sites).await {
                Ok(mut list) => {
                    for s in &mut list {
                        s.cameras.sort_by_key(|c| (!c.online, c.name.to_lowercase()));
                    }
                    sites.set(list);
                }
                Err(e) => set_error.set(e),
            }
        });
    });

    let start = move || {
        generation.update_value(|g| *g += 1);
        let mine = generation.get_value();
        let current = move || generation.try_get_value() == Some(mine);
        spawn_local(async move {
            set_error.set("connecting…".into());
            let (mut backoff, mut had_lan) = (2_000, false);
            while current() {
                match connect().await {
                    Ok((c, m)) => {
                        backoff = 2_000;
                        had_lan |= c.is_lan();
                        let mut o = matches!(&*c.welcome.borrow(), Some(proto::Msg::Welcome { owner: true, .. }));
                        if !o && c.is_lan() {
                            if let Some(token) = util::local_get(&lan_session_key(&c)).filter(|t| !t.is_empty()) {
                                o = c.act(Action::Resume { token }).await.is_ok();
                                if !o {
                                    util::local_set(&lan_session_key(&c), "");
                                }
                            }
                        }
                        set_owner.set(o);
                        set_mode.set(m);
                        set_error.set(String::new());
                        set_need_login.set(false);
                        client.set(Some(c.clone()));
                        refresh.run(());
                        // cameras come and go: the list follows
                        let mut n = 0;
                        while current() && !c.closed.get() {
                            util::sleep(1_000).await;
                            n += 1;
                            if n % 20 == 0 {
                                refresh.run(());
                            }
                        }
                        if current() {
                            set_mode.set(String::new());
                            set_error.set("connection lost: reconnecting…".into());
                        }
                    }
                    // the home's agent is gone for now: wait for it (or the owner logs in to
                    // watch through the server)
                    Err(e) if e == "login" && had_lan => {
                        set_error.set("the home's agent is not answering: trying again".into());
                        set_need_login.set(true);
                        util::sleep(backoff.min(10_000)).await;
                        backoff *= 2;
                    }
                    Err(e) if e == "login" => {
                        set_error.set(String::new());
                        set_need_login.set(true);
                        return;
                    }
                    Err(e) => {
                        set_error.set(format!("{e} (trying again)"));
                        util::sleep(backoff).await;
                        backoff = (backoff * 2).min(30_000);
                    }
                }
            }
        });
    };
    start();

    // a camera opens as its own screen: the phone's back gesture (and the browser's back
    // button) returns to the list
    let open = Callback::new(move |pick: (SiteInfo, Camera)| {
        let _ = util::window().history().and_then(|h| h.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some("#camera")));
        selected.set(Some(pick));
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let back = Callback::new(move |_: ()| {
        let _ = util::window().history().and_then(|h| h.back());
    });
    let popped = window_event_listener(leptos::ev::popstate, move |_| selected.set(None));
    let in_folder = move || client.get().is_some_and(|c| c.is_folder());
    on_cleanup(move || popped.remove());

    view! {
        <h1>"Watch"</h1>
        <p class="note">{move || mode.get()} " " <span class="error">{move || error.get()}</span></p>
        <div style:display=move || if selected.get().is_some() { "none" } else { "" }>
        <Show when=move || need_login.get()>
            <Login on_done=Callback::new(move |_| start()) lan=false client=client />
        </Show>
        <Show when=move || folder::supported() && !client.get().is_some_and(|c| c.is_folder())>
            <OpenFolder opened=Callback::new(move |_| start()) />
        </Show>
        <Show when=move || client.get().is_some_and(|c| c.is_lan()) && !owner.get()>
            <details class="owner"><summary>"Owner"</summary>
                <Login on_done=Callback::new(move |_| set_owner.set(true)) lan=true client=client />
            </details>
        </Show>
        <For each=move || sites.get() key=|s| (s.id.clone(), s.cameras.iter().map(|c| format!("{}{}{}{:?}", c.id, c.online, c.pending, c.settings.keep)).collect::<String>(), format!("{:?}", s.keep)) let:site>
            <section>
                <h2>{site.name.clone()}</h2>
                {let s = site.clone(); view! {
                    <Show when=move || !in_folder()>
                        <HealthPanel site=s.id.clone() tz=s.tz.clone() client=client />
                    </Show>
                }}
                {let s = site.clone(); move || (owner.get() && !in_folder()).then(|| view! { <Pending site=s.clone() client=client refresh=refresh /> })}
                {let s = site.clone(); move || (owner.get() && !in_folder()).then(|| view! { <Storage site=s.clone() client=client refresh=refresh /> })}
                <div class="cams">
                    {site.cameras.iter().filter(|c| !c.pending).map(|cam| {
                        let (s, cam) = (site.clone(), cam.clone());
                        view! { <CamCard site=s cam=cam client=client pics=pics open=open /> }
                    }).collect_view()}
                </div>
                <Show when={let none = site.cameras.iter().all(|c| c.pending); move || none}>
                    <p class="note">"No cameras yet: open this app on a phone or laptop at home and choose \"Use this device as a camera\"."</p>
                </Show>
            </section>
        </For>
        </div>
        {move || selected.get().map(|(site, cam)| {
            let removed = Callback::new(move |_: ()| {
                back.run(());
                refresh.run(());
            });
            view! { <CamView site=site cam=cam client=client pics=pics owner=owner removed=removed back=back /> }
        })}
    }
}

/// Watch a home folder on this computer (no agent): pick one, or allow the one picked before.
#[component]
fn OpenFolder(opened: Callback<()>) -> impl IntoView {
    let again = RwSignal::new_local(None::<web_sys::FileSystemDirectoryHandle>);
    let (error, set_error) = signal(String::new());
    spawn_local(async move {
        if let Some(dir) = folder::saved().await {
            if !folder::allowed(&dir, false).await {
                again.set(Some(dir));
            }
        }
    });
    let open = move |_| {
        spawn_local(async move {
            let ok = match again.get_untracked() {
                Some(dir) => folder::allowed(&dir, true).await,
                None => match folder::pick().await {
                    Ok(_) => true,
                    Err(e) => {
                        set_error.set(e);
                        false
                    }
                },
            };
            if ok {
                opened.run(());
            }
        })
    };
    view! {
        <p class="note">
            <button class="plain" on:click=open>{move || match again.get() {
                Some(d) => format!("Watch the folder {} again", d.name()),
                None => "Watch a folder on this computer".into(),
            }}</button>
            " " <span class="error">{error}</span>
        </p>
    }
}

/// What needs a look, in words; empty when all is well.
fn problems(h: &Health) -> Vec<String> {
    let mut v = vec![];
    if !h.agent_online {
        v.push(format!("The home's agent is offline (last heard {}).", ago_or_never(Some(h.at))));
    }
    for (d, whose) in [(Some(&h.disk), "home"), (h.server_disk.as_ref(), "server")] {
        let Some(d) = d.filter(|d| d.total > 0) else { continue };
        if d.free < d.floor {
            v.push(format!("The {whose} disk is full: the oldest video is being deleted."));
        } else if d.free < d.floor + d.total / 20 {
            v.push(format!("The {whose} disk is almost full ({} free).", gb(d.free)));
        }
    }
    if h.agent_online && h.server_linked == Some(false) {
        v.push("The agent cannot reach the server: recordings wait at home.".into());
    }
    if h.unsent > 500 {
        v.push(format!("{} recordings still to send to the server.", h.unsent));
    }
    for c in h.cameras.iter().filter(|c| !c.pending) {
        let p = c.power.unwrap_or_default();
        if !c.online {
            let battery = p.battery.filter(|_| p.low()).map(|b| format!(", battery was {b}%")).unwrap_or_default();
            v.push(format!("{} is offline (last seen {}{battery}).", c.name, ago_or_never(Some(c.seen))));
        } else if p.low() {
            v.push(format!("{}'s battery is low ({}%): plug it in.", c.name, p.battery.unwrap_or(0)));
        } else if p.hot {
            v.push(format!("{} is hot: recording at lower quality.", c.name));
        }
    }
    v
}

/// A camera's state, with its battery when it has one: "online · battery 54%, saving power".
fn camera_now(c: &proto::CameraHealth) -> String {
    let state = if c.pending { "waiting for approval" } else if c.online { "online" } else { "offline" };
    let Some(p) = c.power.filter(|p| p.battery.is_some() || p.hot) else { return state.into() };
    let mut parts = vec![];
    parts.extend(p.battery.map(|b| format!("battery {b}%{}", if p.charging == Some(true) { ", charging" } else { "" })));
    parts.extend(p.hot.then(|| "hot".to_string()));
    parts.extend(p.saver.then(|| "saving power".to_string()));
    format!("{state} · {}", parts.join(", "))
}

fn disk_line(d: &Disk, tz: &str) -> String {
    let back = d.oldest_video.map(|t| format!(" · video since {}", day_of(t, tz))).unwrap_or_default();
    format!("{} free of {} (keeps {} free){back}", gb(d.free), gb(d.total), gb(d.floor))
}

/// How the home is doing: the agent, its link to the server, disks, and each camera's last
/// recording. Shown folded, with a one-line summary.
#[component]
fn HealthPanel(site: String, tz: String, client: RwSignal<Option<Rc<Client>>, LocalStorage>) -> impl IntoView {
    let health = RwSignal::new(None::<Health>);
    let load = move || {
        let site = site.clone();
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            if let Ok(h) = c.query::<Health>(Query::Health { site }).await {
                health.set(Some(h));
            }
        });
    };
    load();
    view! {
        <details class="health" on:toggle={let load = load.clone(); move |_| load()}>
            <summary>{move || match health.get() {
                None => "Health".to_string(),
                Some(h) => match problems(&h).len() {
                    0 => "Health: all good".into(),
                    1 => "Health: 1 thing to check".into(),
                    n => format!("Health: {n} things to check"),
                },
            }}</summary>
            {move || health.get().map(|h| {
                let tz = tz.clone();
                view! {
                    <ul class="problems">{problems(&h).into_iter().map(|p| view! { <li>{p}</li> }).collect_view()}</ul>
                    <table>
                        <tr><th>"Agent"</th><td>{if h.agent_online { format!("running, started {}", ago(h.agent_started)) } else { "offline".into() }}</td></tr>
                        <tr><th>"Server"</th><td>{match h.server_linked {
                            Some(true) if h.unsent > 0 => format!("linked, {} to send", h.unsent),
                            Some(true) => "linked, all sent".into(),
                            Some(false) => format!("not linked, {} waiting", h.unsent),
                            None => "none (home network only)".into(),
                        }}</td></tr>
                        <tr><th>"Home disk"</th><td>{disk_line(&h.disk, &tz)}</td></tr>
                        {h.server_disk.as_ref().map(|d| view! { <tr><th>"Server disk"</th><td>{disk_line(d, &tz)}</td></tr> })}
                    </table>
                    <table>
                        <tr><th>"Camera"</th><th>"Now"</th><th>"Last movement"</th><th>"Last picture"</th></tr>
                        {h.cameras.iter().map(|c| view! {
                            <tr>
                                <td>{c.name.clone()}</td>
                                <td>{camera_now(c)}</td>
                                <td>{ago_or_never(c.last_period)}</td>
                                <td>{ago_or_never(c.last_still)}</td>
                            </tr>
                        }).collect_view()}
                    </table>
                    <p class="note">"Measured " {ago(h.at)} "."</p>
                }
            })}
        </details>
    }
}

#[component]
fn Login(on_done: Callback<()>, lan: bool, client: RwSignal<Option<Rc<Client>>, LocalStorage>) -> impl IntoView {
    let (pw, set_pw) = signal(String::new());
    let (code, set_code) = signal(String::new());
    let (err, set_err) = signal(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        spawn_local(async move {
            let r = if lan {
                match client.get_untracked() {
                    Some(c) => c.act_for(Action::Login { password: pw.get_untracked() }).await.map(|token| {
                        if let Some(t) = token.as_str() {
                            util::local_set(&lan_session_key(&c), t);
                        }
                    }),
                    None => Err("not connected".into()),
                }
            } else {
                let body = serde_json::json!({ "password": pw.get_untracked(), "code": code.get_untracked() }).to_string();
                util::fetch_text("/api/login", Some(&body)).await.map(|_| ())
            };
            match r {
                Ok(()) => {
                    set_err.set(String::new());
                    on_done.run(());
                }
                Err(e) => set_err.set(e),
            }
        });
    };
    view! {
        <form class="login" on:submit=submit>
            <input type="password" placeholder="owner password" prop:value=pw on:input=move |e| set_pw.set(event_target_value(&e)) />
            <Show when=move || !lan>
                <input inputmode="numeric" placeholder="code (if 2FA is on)" prop:value=code on:input=move |e| set_code.set(event_target_value(&e)) />
            </Show>
            <button type="submit">"Log in"</button>
            <span class="error">{err}</span>
        </form>
    }
}

#[component]
fn CamCard(site: SiteInfo, cam: Camera, client: RwSignal<Option<Rc<Client>>, LocalStorage>, pics: Pics, open: Callback<(SiteInfo, Camera)>) -> impl IntoView {
    let (img, set_img) = signal(None::<String>);
    {
        let (site, id) = (site.id.clone(), cam.id.clone());
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            let now = util::now_ms();
            let stills: Vec<Piece> = c.query(Query::Stills { site, camera: id, from: now - DAY, to: now + 60_000 }).await.unwrap_or_default();
            if let Some(last) = stills.iter().max_by_key(|p| p.t0) {
                set_img.set(pics.url(&c, &last.hash).await);
            }
        });
    }
    let (s2, c2) = (site.clone(), cam.clone());
    let pick = move |_| open.run((s2.clone(), c2.clone()));
    view! {
        <button class="cam plain" on:click=pick>
            {picture(img, set_img, "no picture yet")}
            <span><i class=if cam.online { "dot on" } else { "dot" }></i>{cam.name.clone()} {if cam.online { "" } else { " · offline" }}</span>
        </button>
    }
}

#[component]
fn CamView(site: SiteInfo, cam: Camera, client: RwSignal<Option<Rc<Client>>, LocalStorage>, pics: Pics, owner: ReadSignal<bool>, removed: Callback<()>, back: Callback<()>) -> impl IntoView {
    let tz = site.tz.clone();
    let (home_keep, has_server) = (site.keep.places, site.server);
    let site = site.id;
    let video = NodeRef::<leptos::html::Video>::new();
    let day = RwSignal::new(midnight(util::now_ms(), &tz));
    let periods = RwSignal::new(Vec::<Period>::new());
    let (status, set_status) = signal(String::new());
    let player = StoredValue::new_local(None::<Rc<Player>>);
    let (live, set_live) = signal(false);
    // the period in the player
    let playing = RwSignal::new(None::<String>);
    let epoch = StoredValue::new(0u32); // a newer playback cancels an older one

    // the day's recap: picture and video (object URLs), once the agent has built it, and the
    // same as files for the share sheet
    let recap = RwSignal::new((None::<String>, None::<String>));
    let recap_files = StoredValue::new_local(Vec::<wasm_bindgen::JsValue>::new());
    {
        let (site, id, name, tz) = (site.clone(), cam.id.clone(), cam.name.clone(), tz.clone());
        Effect::new(move |_| {
            let d = day.get();
            let (site, id) = (site.clone(), id.clone());
            let (name, tz) = (name.clone(), tz.clone());
            let file = move |ext| recap_file(&name, d, &tz, ext);
            let old = recap.get_untracked();
            recap.set((None, None));
            recap_files.set_value(vec![]);
            for u in [old.0, old.1].into_iter().flatten() {
                let _ = web_sys::Url::revoke_object_url(&u);
            }
            spawn_local(async move {
                let Some(c) = client.get_untracked() else { return };
                let pieces: Vec<Piece> = c.query(Query::Recaps { site, camera: id, from: d, to: d + DAY / 2 }).await.unwrap_or_default();
                // the newest build of each
                let newest = |k: Kind| pieces.iter().filter(|p| p.kind == k).max_by_key(|p| p.seq).cloned();
                let (mut urls, mut files) = ((None, None), vec![]);
                if let Some(b) = match newest(Kind::Recap) { Some(p) => c.fetch(&p.hash).await.ok(), None => None } {
                    urls.0 = blob_url(&b, "image/jpeg");
                    files.extend(util::file(&b, &file("jpg"), "image/jpeg"));
                }
                if let Some(b) = match newest(Kind::RecapVideo) { Some(p) => c.fetch(&p.hash).await.ok(), None => None } {
                    urls.1 = blob_url(&b, "video/mp4");
                    files.extend(util::file(&b, &file("mp4"), "video/mp4"));
                }
                if day.get_untracked() == d {
                    recap.set(urls);
                    recap_files.set_value(files);
                }
            });
        });
    }

    let (s1, id1) = (site.clone(), cam.id.clone());
    Effect::new(move |_| {
        let d = day.get();
        let (site, id) = (s1.clone(), id1.clone());
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.query::<Vec<Period>>(Query::Periods { site, camera: id, from: d, to: d + DAY }).await {
                Ok(mut p) => {
                    // movement only (light changes and false starts keep no video)
                    p.retain(|p| p.open || p.kind == "motion" || p.kind == "large");
                    p.sort_by_key(|p| std::cmp::Reverse(p.start));
                    periods.set(p);
                }
                Err(e) => set_status.set(e),
            }
        });
    });

    let stop_live = {
        let (site, id) = (site.clone(), cam.id.clone());
        move || {
            if live.get_untracked() {
                if let Some(c) = client.get_untracked() {
                    c.watch(&site, &id, None);
                }
                set_live.set(false);
            }
        }
    };

    let play = {
        let (site, id, stop_live, tz) = (site.clone(), cam.id.clone(), stop_live.clone(), tz.clone());
        move |p: Period| {
            stop_live();
            playing.set(Some(p.id.clone()));
            epoch.update_value(|g| *g += 1);
            let mine = epoch.get_value();
            let (site, id, tz) = (site.clone(), id.clone(), tz.clone());
            spawn_local(async move {
                let (Some(c), Some(v)) = (client.get_untracked(), video.get_untracked()) else { return };
                set_status.set(format!("loading {}…", time_of(p.start, &tz)));
                let r: Res<()> = async {
                    let mut pieces: Vec<Piece> = c.query(Query::PeriodPieces { site, camera: id, period: p.id.clone() }).await?;
                    pieces.sort_by_key(|x| x.seq);
                    let (init, chunks) = pieces.split_first().ok_or("this period has no video")?;
                    let init = c.fetch(&init.hash).await?;
                    let mime = mime_of(&init).or(p.codec.map(|c| format!("video/mp4; codecs=\"{c}\""))).ok_or("unknown codec")?;
                    let pl = Player::open(&v, &mime).await?;
                    pl.append(&init).await?;
                    player.set_value(Some(Rc::new(pl)));
                    for (i, ch) in chunks.iter().enumerate() {
                        let b = c.fetch(&ch.hash).await?;
                        if epoch.get_value() != mine {
                            return Ok(());
                        }
                        let pl = player.get_value().ok_or("stopped")?;
                        pl.append(&b).await?;
                        if i == 0 {
                            pl.seek_start();
                        }
                    }
                    if let Some(pl) = player.get_value() {
                        pl.finish();
                    }
                    Ok(())
                }
                .await;
                if epoch.get_value() == mine {
                    set_status.set(match r {
                        Ok(()) => format!("{} · {}", day_of(p.start, &tz), time_of(p.start, &tz)),
                        Err(e) => e,
                    });
                }
            });
        }
    };

    let go_live = {
        let (site, id, stop_live) = (site.clone(), cam.id.clone(), stop_live.clone());
        move |_| {
            epoch.update_value(|g| *g += 1);
            let (Some(c), Some(v)) = (client.get_untracked(), video.get_untracked()) else { return };
            playing.set(None);
            set_live.set(true);
            set_status.set("waiting for the camera…".into());
            player.set_value(None);
            // frames arrive split; rebuild each fragment, then append in order
            let queue: Rc<RefCell<Vec<(bool, Vec<u8>)>>> = Rc::default();
            let partial: Rc<RefCell<Vec<u8>>> = Rc::default();
            let (q, part) = (queue.clone(), partial.clone());
            let last = Rc::new(std::cell::Cell::new(util::mono()));
            let l = last.clone();
            let mut init_flag = false;
            c.watch(&site, &id, Some(Box::new(move |h, payload| {
                l.set(util::mono());
                let mut b = part.borrow_mut();
                if h.off == 0 {
                    b.clear();
                    init_flag = h.init;
                } else if b.len() as u64 != h.off {
                    b.clear(); // lost a part: wait for the next fragment
                    return;
                }
                b.extend_from_slice(payload);
                if b.len() as u64 >= h.total {
                    q.borrow_mut().push((init_flag, std::mem::take(&mut *b)));
                }
            })));
            let mine = epoch.get_value();
            let stop_live = stop_live.clone();
            spawn_local(async move {
                let mut opened = false;
                while epoch.get_value() == mine && live.get_untracked() {
                    // a frozen picture must not pass for a quiet room
                    let quiet = util::mono() - last.get();
                    let why = if c.closed.get() {
                        Some("live stopped: the connection was lost")
                    } else if opened && quiet > 8.0 {
                        Some("live stopped: no video from the camera for 8 s")
                    } else if !opened && quiet > 20.0 {
                        Some("the camera did not start live video")
                    } else {
                        None
                    };
                    if let Some(why) = why {
                        stop_live();
                        set_status.set(why.into());
                        break;
                    }
                    let items: Vec<(bool, Vec<u8>)> = std::mem::take(&mut *queue.borrow_mut());
                    for (is_init, bytes) in items {
                        if is_init {
                            let Some(mime) = mime_of(&bytes) else { continue };
                            match Player::open(&v, &mime).await {
                                Ok(pl) => {
                                    let _ = pl.append(&bytes).await;
                                    player.set_value(Some(Rc::new(pl)));
                                    opened = true;
                                    set_status.set("live".into());
                                }
                                Err(e) => set_status.set(e),
                            }
                        } else if opened {
                            if let Some(pl) = player.get_value() {
                                let _ = pl.append(&bytes).await;
                            }
                        }
                    }
                    if opened {
                        if let Some(pl) = player.get_value() {
                            pl.follow().await;
                        }
                    }
                    util::sleep(100).await;
                }
            });
        }
    };

    // closing the tab: tell the camera now, not when the connection times out
    let hide = window_event_listener(leptos::ev::pagehide, {
        let stop_live = stop_live.clone();
        move |_| stop_live()
    });
    on_cleanup({
        let stop_live = stop_live.clone();
        move || {
            hide.remove();
            stop_live()
        }
    });

    let (site_d, cam_d) = (site.clone(), cam.clone());
    let delete = move |p: Period| {
        let (site, id) = (site_d.clone(), cam_d.id.clone());
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.act(Action::DeletePeriod { site, camera: id, period: p.id.clone() }).await {
                Ok(()) => periods.update(|v| v.retain(|x| x.id != p.id)),
                Err(e) => set_status.set(e),
            }
        });
    };

    // a period as one video file: its pieces joined (the same bytes playback appends)
    let save = {
        let (site, id, name, tz) = (site.clone(), cam.id.clone(), cam.name.clone(), tz.clone());
        move |p: Period| {
            let (site, id, file) = (site.clone(), id.clone(), util::file_name(&name, &stamp(p.start, &tz, true), "mp4"));
            spawn_local(async move {
                let Some(c) = client.get_untracked() else { return };
                set_status.set("preparing the file…".into());
                let r: Res<String> = async {
                    let mut pieces: Vec<Piece> = c.query(Query::PeriodPieces { site, camera: id, period: p.id.clone() }).await?;
                    pieces.sort_by_key(|x| x.seq);
                    let mut bytes = vec![];
                    for x in &pieces {
                        bytes.extend(c.fetch(&x.hash).await?);
                    }
                    if bytes.is_empty() {
                        return Err("this period has no video".into());
                    }
                    // from 0:00 in any player (recorder clips keep their place in the recording)
                    let bytes = media::from_zero(&bytes).unwrap_or(bytes);
                    let url = blob_url(&bytes, "video/mp4").ok_or("cannot make the file")?;
                    util::save(&url, &file);
                    Ok(url)
                }
                .await;
                match r {
                    Ok(url) => {
                        set_status.set(format!("saved {file}"));
                        // the download has its copy once it starts
                        util::sleep(60_000).await;
                        let _ = web_sys::Url::revoke_object_url(&url);
                    }
                    Err(e) => set_status.set(e),
                }
            });
        }
    };

    let online = cam.online;
    let (cam_name, tz_r) = (cam.name.clone(), tz.clone());
    view! {
        <section class="camview">
            <div class="head">
                <button class="plain back" on:click=move |_| back.run(())>"‹ Cameras"</button>
                <h2>{cam.name.clone()}</h2>
            </div>
            <video node_ref=video class="player" controls playsinline muted></video>
            <p class="note">{status}</p>
            <div class="bar">
                <button on:click=go_live disabled=move || live.get() || !online>{if online { "Live" } else { "Offline" }}</button>
                <button class="plain" on:click={let tz = tz.clone(); move |_| day.update(|d| *d = midnight(*d - DAY / 2, &tz))}>"‹ day"</button>
                <b>{let tz = tz.clone(); move || day_of(day.get(), &tz)}</b>
                <button class="plain" on:click={let tz = tz.clone(); move |_| day.update(|d| *d = midnight(*d + DAY + DAY / 2, &tz))}>"day ›"</button>
            </div>
            {move || {
                let (img, vid) = recap.get();
                let (pic_name, vid_name) = (recap_file(&cam_name, day.get(), &tz_r, "jpg"), recap_file(&cam_name, day.get(), &tz_r, "mp4"));
                (img.is_some() || vid.is_some()).then(|| view! {
                    <div class="recap">
                        {vid.clone().map(|u| { let poster = img.clone().unwrap_or_default(); view! { <video src=u poster=poster controls muted loop playsinline autoplay></video> } })}
                        {img.clone().map(|u| { let href = u.clone(); view! { <a href=href target="_blank"><img src=u alt="the day in pictures" /></a> } })}
                    </div>
                    <p class="saves">
                        {img.map(|u| view! { <button class="plain small" on:click=move |_| util::save(&u, &pic_name)>"Save picture"</button> })}
                        {vid.map(|u| view! { <button class="plain small" on:click=move |_| util::save(&u, &vid_name)>"Save video"</button> })}
                        {recap_files.with_value(|f| util::can_share(f)).then(|| view! {
                            <button class="plain small" on:click=move |_| spawn_local(async move {
                                let files = recap_files.get_value();
                                if let Err(e) = util::share(&files).await {
                                    if !e.contains("Abort") { set_status.set(e); }
                                }
                            })>"Share"</button>
                        })}
                    </p>
                })
            }}
            <ul class="periods">
                <For each=move || periods.get() key=|p| p.id.clone() let:p>
                    <PeriodRow p=p tz=tz.clone() online=online client=client pics=pics play=play.clone() save=save.clone() delete=delete.clone() owner=owner playing=playing />
                </For>
            </ul>
            <Show when=move || periods.get().is_empty()><p class="note">"Nothing recorded this day."</p></Show>
            <Show when=move || owner.get() && !client.get().is_some_and(|c| c.is_folder())>
                <Settings site=site.clone() cam=cam.clone() home_keep=home_keep has_server=has_server client=client removed=removed />
            </Show>
        </section>
    }
}

#[component]
fn PeriodRow<P, S, D>(p: Period, tz: String, online: bool, client: RwSignal<Option<Rc<Client>>, LocalStorage>, pics: Pics, play: P, save: S, delete: D, owner: ReadSignal<bool>, playing: RwSignal<Option<String>>) -> impl IntoView
where
    P: Fn(Period) + Clone + Send + Sync + 'static,
    S: Fn(Period) + Clone + Send + Sync + 'static,
    D: Fn(Period) + Clone + Send + Sync + 'static,
{
    let (img, set_img) = signal(None::<String>);
    if let Some(h) = p.picture.clone() {
        spawn_local(async move {
            if let Some(c) = client.get_untracked() {
                set_img.set(pics.url(&c, &h).await);
            }
        });
    }
    // an open record: still recording, or cut short (the camera went away before closing it)
    let length = match (p.open, online) {
        (true, true) => "recording now".to_string(),
        (true, false) => "cut short".to_string(),
        _ => format!("{} s", ((p.end - p.start) / 1000).max(1)),
    };
    let (p1, p2, p3) = (p.clone(), p.clone(), p.clone());
    let closed = !p.open;
    let id = p.id.clone();
    view! {
        <li>
            <button class="plain period" class:on=move || playing.with(|x| x.as_deref() == Some(id.as_str())) on:click=move |_| play(p1.clone())>
                {picture(img, set_img, "")}
                <span><b>{time_of(p.start, &tz)}</b> " · " {length} {if p.kind == "large" { " · close to the camera" } else { "" }}</span>
            </button>
            <Show when=move || closed>
                <button class="plain small" on:click={let (s, p3) = (save.clone(), p3.clone()); move |_| s(p3.clone())}>"Save"</button>
            </Show>
            <Show when=move || owner.get()>
                <button class="plain small" on:click={let (d, p2) = (delete.clone(), p2.clone()); move |_| d(p2.clone())}>"Delete"</button>
            </Show>
        </li>
    }
}

#[component]
fn Settings(site: String, cam: Camera, home_keep: Places, has_server: bool, client: RwSignal<Option<Rc<Client>>, LocalStorage>, removed: Callback<()>) -> impl IntoView {
    let s = cam.settings;
    // where its video is kept: the home's choice, or its own
    let (own, set_own) = signal(s.keep.is_some());
    let places = RwSignal::new(s.keep.unwrap_or(home_keep));
    let (name, set_name) = signal(cam.name.clone());
    let (every, set_every) = signal(match s.between {
        Between::Pictures { every_s } => every_s,
        _ => 0,
    });
    let (height, set_height) = signal(s.max_height);
    let (fps, set_fps) = signal(s.fps);
    let (pre, set_pre) = signal(s.pre_roll_s);
    let (post, set_post) = signal(s.post_roll_s);
    let (note, set_note) = signal(String::new());
    let num = |e: &leptos::ev::Event| event_target_value(e).parse::<u32>().unwrap_or(0);
    // two clicks: no browser dialog
    let (sure, set_sure) = signal(false);
    let remove = {
        let (site, id) = (site.clone(), cam.id.clone());
        move |_| {
            if !sure.get_untracked() {
                set_sure.set(true);
                return;
            }
            let (site, id) = (site.clone(), id.clone());
            spawn_local(async move {
                let Some(c) = client.get_untracked() else { return };
                match c.act(Action::RemoveCamera { camera: cam_ref(&c, &site, &id) }).await {
                    Ok(()) => removed.run(()),
                    Err(e) => set_note.set(e),
                }
            });
        }
    };
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let settings = CameraSettings {
            between: if every.get_untracked() == 0 { Between::Nothing } else { Between::Pictures { every_s: every.get_untracked() } },
            max_height: height.get_untracked(),
            fps: fps.get_untracked().clamp(1, 30),
            audio: s.audio,
            pre_roll_s: pre.get_untracked().min(30),
            post_roll_s: post.get_untracked().min(30),
            keep: own.get_untracked().then(|| places.get_untracked()),
        };
        let (site, id) = (site.clone(), cam.id.clone());
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.act(Action::SetCamera { camera: cam_ref(&c, &site, &id), name: name.get_untracked(), settings }).await {
                Ok(()) => set_note.set("saved".into()),
                Err(e) => set_note.set(e),
            }
        });
    };
    view! {
        <details class="settings"><summary>"Camera settings"</summary>
            <form on:submit=save>
                <label>"Name " <input prop:value=name on:input=move |e| set_name.set(event_target_value(&e)) /></label>
                <label>"Still every (s, 0 = none) " <input type="number" min="0" prop:value=every on:input=move |e| set_every.set(num(&e)) /></label>
                <label>"Height " <select on:change=move |e| set_height.set(num(&e)) prop:value=move || height.get().to_string()>
                    <option value="480">"480p"</option><option value="720">"720p"</option><option value="1080">"1080p"</option>
                </select></label>
                <label>"fps " <input type="number" min="1" max="30" prop:value=fps on:input=move |e| set_fps.set(num(&e)) /></label>
                <label>"Before (s) " <input type="number" min="0" max="30" prop:value=pre on:input=move |e| set_pre.set(num(&e)) /></label>
                <label>"After (s) " <input type="number" min="0" max="30" prop:value=post on:input=move |e| set_post.set(num(&e)) /></label>
                <fieldset class="keep">
                    <legend>"Video kept"</legend>
                    <label><input type="checkbox" prop:checked=move || !own.get() on:change=move |e| set_own.set(!event_target_checked(&e)) /> "as the home says"</label>
                    <Show when=move || own.get()>{places_boxes(places, has_server)}</Show>
                </fieldset>
                <button type="submit">"Save"</button> <span class="note">{note}</span>
            </form>
            <p class="note">"Removing keeps its recordings; the camera must be approved again to come back."</p>
            <button class="plain small" on:click=remove>{move || if sure.get() { "Click again to remove this camera" } else { "Remove camera" }}</button>
        </details>
    }
}

/// Three boxes: where video is kept.
fn places_boxes(places: RwSignal<Places>, has_server: bool) -> impl IntoView {
    let boxed = move |label: &'static str, get: fn(&Places) -> bool, set: fn(&mut Places, bool)| {
        view! { <label><input type="checkbox" prop:checked=move || places.with(get) on:change=move |e| places.update(|p| set(p, event_target_checked(&e))) /> {label}</label> }
    };
    view! {
        {boxed("on the camera", |p| p.camera, |p, v| p.camera = v)}
        {boxed("at home (the agent)", |p| p.home, |p, v| p.home = v)}
        {has_server.then(|| boxed("on the server", |p| p.server, |p, v| p.server = v))}
    }
}

/// Where the home's video is kept, and for how long (owner only).
#[component]
fn Storage(site: SiteInfo, client: RwSignal<Option<Rc<Client>>, LocalStorage>, refresh: Callback<()>) -> impl IntoView {
    let (k, has_server) = (site.keep, site.server);
    let places = RwSignal::new(k.places);
    let (camera_days, set_camera_days) = signal(k.camera_days);
    let (home_days, set_home_days) = signal(k.home_days);
    let (server_days, set_server_days) = signal(k.server_days);
    let (camera_gb, set_camera_gb) = signal(k.camera_gb);
    let (note, set_note) = signal(String::new());
    let num = |e: &leptos::ev::Event| event_target_value(e).parse::<u32>().unwrap_or(0);
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let keep = Keep {
            places: places.get_untracked(),
            camera_days: camera_days.get_untracked(),
            home_days: home_days.get_untracked(),
            server_days: server_days.get_untracked(),
            camera_gb: camera_gb.get_untracked().max(1),
        };
        if !keep.places.somewhere(has_server) {
            return set_note.set("tick at least one place".into());
        }
        let site = site.id.clone();
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.act(Action::SetKeep { site, keep }).await {
                Ok(()) => {
                    set_note.set("saved".into());
                    refresh.run(());
                }
                Err(e) => set_note.set(e),
            }
        });
    };
    view! {
        <details class="storage"><summary>{move || format!("Video kept: {}", places_words(&places.get(), has_server))}</summary>
            <form on:submit=save>
                <fieldset class="keep"><legend>"Where (a camera can choose otherwise)"</legend>{places_boxes(places, has_server)}</fieldset>
                <fieldset class="keep"><legend>"How long (days, 0 = until the disk is nearly full)"</legend>
                    <label>"camera " <input type="number" min="0" prop:value=camera_days on:input=move |e| set_camera_days.set(num(&e)) /></label>
                    <label>"home " <input type="number" min="0" prop:value=home_days on:input=move |e| set_home_days.set(num(&e)) /></label>
                    {has_server.then(|| view! { <label>"server " <input type="number" min="0" prop:value=server_days on:input=move |e| set_server_days.set(num(&e)) /></label> })}
                    <label>"most on a camera (GB) " <input type="number" min="1" prop:value=camera_gb on:input=move |e| set_camera_gb.set(num(&e)) /></label>
                </fieldset>
                <button type="submit">"Save"</button> <span class="note">{note}</span>
            </form>
            <p class="note">{if has_server { "Pictures and the list of periods always go to the home and the server; this is about the video." } else { "This home has no server: video stays on the cameras or at home." }}</p>
        </details>
    }
}

/// "at home and on the server"
fn places_words(p: &Places, has_server: bool) -> String {
    let mut w: Vec<&str> = vec![];
    if p.camera {
        w.push("on the camera");
    }
    if p.home {
        w.push("at home");
    }
    if p.server && has_server {
        w.push("on the server");
    }
    match w.len() {
        0 => "nowhere".into(),
        1 => w[0].into(),
        n => format!("{} and {}", w[..n - 1].join(", "), w[n - 1]),
    }
}

/// A picture, or a same-sized placeholder saying `empty` (also when the picture won't decode).
fn picture(img: ReadSignal<Option<String>>, set_img: WriteSignal<Option<String>>, empty: &'static str) -> impl IntoView {
    move || match img.get() {
        Some(u) => view! { <img src=u alt="" on:error=move |_| set_img.set(None) /> }.into_any(),
        None => view! { <div class="noimg">{empty}</div> }.into_any(),
    }
}

/// A camera as an owner action names it: through the server, with its site.
fn cam_ref(c: &Client, site: &str, id: &str) -> String {
    if c.is_lan() {
        id.to_string()
    } else {
        format!("{site}/{id}")
    }
}

/// New cameras waiting for the owner: approve or remove.
#[component]
fn Pending(site: SiteInfo, client: RwSignal<Option<Rc<Client>>, LocalStorage>, refresh: Callback<()>) -> impl IntoView {
    let waiting: Vec<Camera> = site.cameras.iter().filter(|c| c.pending).cloned().collect();
    let (note, set_note) = signal(String::new());
    let act = move |approve: bool, id: String| {
        let site = site.id.clone();
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            let camera = cam_ref(&c, &site, &id);
            let a = if approve { Action::ApproveCamera { camera } } else { Action::RemoveCamera { camera } };
            match c.act(a).await {
                Ok(()) => refresh.run(()),
                Err(e) => set_note.set(e),
            }
        });
    };
    (!waiting.is_empty()).then(|| view! {
        <div class="pending">
            <p><b>"New cameras want to join"</b> " (only approve ones you just set up)"</p>
            <ul>
                {waiting.into_iter().map(|cam| {
                    let (a, b) = (act.clone(), act.clone());
                    let (i1, i2) = (cam.id.clone(), cam.id.clone());
                    view! {
                        <li>
                            {cam.name.clone()} {if cam.online { " · online now" } else { "" }} " "
                            <button on:click=move |_| a(true, i1.clone())>"Approve"</button>
                            <button class="plain small" on:click=move |_| b(false, i2.clone())>"Remove"</button>
                        </li>
                    }
                }).collect_view()}
            </ul>
            <span class="error">{note}</span>
        </div>
    })
}

/// Where this browser keeps its owner session with a home's agent.
fn lan_session_key(c: &Client) -> String {
    format!("hc_owner:{}", c.site())
}
