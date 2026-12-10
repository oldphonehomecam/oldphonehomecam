//! Watching: on the home network straight from the agent (anyone may watch; changes need the
//! owner password), from anywhere else through the server (the owner, logged in).
//! Cameras with their latest still, a day's periods with pictures, playback, live view.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Between, Camera, CameraSettings, Ms, Period, Piece, Query, SiteInfo};

use crate::client::Client;
use crate::net::Link;
use crate::player::{mime_of, Player};
use crate::util::{self, Res};

const DAY: Ms = 86_400_000;

/// Local midnight of the day containing `ms`.
fn midnight(ms: Ms) -> Ms {
    let d = js_sys::Date::new(&(ms as f64).into());
    d.set_hours(0);
    d.set_minutes(0);
    d.set_seconds(0);
    d.set_milliseconds(0);
    d.get_time() as Ms
}

fn time_of(ms: Ms) -> String {
    let d = js_sys::Date::new(&(ms as f64).into());
    format!("{:02}:{:02}:{:02}", d.get_hours(), d.get_minutes(), d.get_seconds())
}

fn day_of(ms: Ms) -> String {
    String::from(js_sys::Date::new(&(ms as f64).into()).to_date_string())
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

/// Connect: the agent if this network has one (or the link names one), else the server.
async fn connect() -> Res<(Rc<Client>, String)> {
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
    // a page served by the agent itself (LAN, no server): its socket, no login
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
    let selected = RwSignal::new(None::<(String, Camera)>);
    let pics = Pics::new();

    let start = move || {
        spawn_local(async move {
            set_error.set("connecting…".into());
            match connect().await {
                Ok((c, m)) => {
                    let o = matches!(&*c.welcome.borrow(), Some(proto::Msg::Welcome { owner: true, .. }));
                    set_owner.set(o);
                    set_mode.set(m);
                    set_error.set(String::new());
                    set_need_login.set(false);
                    match c.query::<Vec<SiteInfo>>(Query::Sites).await {
                        Ok(s) => sites.set(s),
                        Err(e) => set_error.set(e),
                    }
                    client.set(Some(c));
                }
                Err(e) if e == "login" => {
                    set_error.set(String::new());
                    set_need_login.set(true);
                }
                Err(e) => set_error.set(e),
            }
        });
    };
    start();

    view! {
        <h1>"Watch"</h1>
        <p class="note">{move || mode.get()} " " <span class="error">{move || error.get()}</span></p>
        <Show when=move || need_login.get()>
            <Login on_done=Callback::new(move |_| start()) lan=false client=client />
        </Show>
        <Show when=move || client.get().is_some_and(|c| c.is_lan()) && !owner.get()>
            <details class="owner"><summary>"Owner"</summary>
                <Login on_done=Callback::new(move |_| set_owner.set(true)) lan=true client=client />
            </details>
        </Show>
        <For each=move || sites.get() key=|s| s.id.clone() let:site>
            <section>
                <h2>{site.name.clone()}</h2>
                <div class="cams">
                    {site.cameras.iter().map(|cam| {
                        let (sid, cam) = (site.id.clone(), cam.clone());
                        view! { <CamCard site=sid cam=cam client=client pics=pics selected=selected /> }
                    }).collect_view()}
                </div>
            </section>
        </For>
        {move || selected.get().map(|(site, cam)| view! { <CamView site=site cam=cam client=client pics=pics owner=owner /> })}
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
                    Some(c) => c.act(Action::Login { password: pw.get_untracked() }).await,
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
fn CamCard(site: String, cam: Camera, client: RwSignal<Option<Rc<Client>>, LocalStorage>, pics: Pics, selected: RwSignal<Option<(String, Camera)>>) -> impl IntoView {
    let (img, set_img) = signal(None::<String>);
    {
        let (site, id) = (site.clone(), cam.id.clone());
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
    let pick = move |_| selected.set(Some((s2.clone(), c2.clone())));
    view! {
        <button class="cam plain" on:click=pick>
            {move || img.get().map(|u| view! { <img src=u alt="" /> })}
            <span><i class=if cam.online { "dot on" } else { "dot" }></i>{cam.name.clone()}</span>
        </button>
    }
}

#[component]
fn CamView(site: String, cam: Camera, client: RwSignal<Option<Rc<Client>>, LocalStorage>, pics: Pics, owner: ReadSignal<bool>) -> impl IntoView {
    let video = NodeRef::<leptos::html::Video>::new();
    let day = RwSignal::new(midnight(util::now_ms()));
    let periods = RwSignal::new(Vec::<Period>::new());
    let (status, set_status) = signal(String::new());
    let player = StoredValue::new_local(None::<Rc<Player>>);
    let (live, set_live) = signal(false);
    let epoch = StoredValue::new(0u32); // a newer playback cancels an older one

    let (s1, id1) = (site.clone(), cam.id.clone());
    Effect::new(move |_| {
        let d = day.get();
        let (site, id) = (s1.clone(), id1.clone());
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            match c.query::<Vec<Period>>(Query::Periods { site, camera: id, from: d, to: d + DAY }).await {
                Ok(mut p) => {
                    p.retain(|p| p.kind != "light");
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
        let (site, id, stop_live) = (site.clone(), cam.id.clone(), stop_live.clone());
        move |p: Period| {
            stop_live();
            epoch.update_value(|g| *g += 1);
            let mine = epoch.get_value();
            let (site, id) = (site.clone(), id.clone());
            spawn_local(async move {
                let (Some(c), Some(v)) = (client.get_untracked(), video.get_untracked()) else { return };
                set_status.set(format!("loading {}…", time_of(p.start)));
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
                        Ok(()) => format!("{} · {}", day_of(p.start), time_of(p.start)),
                        Err(e) => e,
                    });
                }
            });
        }
    };

    let go_live = {
        let (site, id) = (site.clone(), cam.id.clone());
        move |_| {
            epoch.update_value(|g| *g += 1);
            let (Some(c), Some(v)) = (client.get_untracked(), video.get_untracked()) else { return };
            set_live.set(true);
            set_status.set("waiting for the camera…".into());
            player.set_value(None);
            // frames arrive split; rebuild each fragment, then append in order
            let queue: Rc<RefCell<Vec<(bool, Vec<u8>)>>> = Rc::default();
            let partial: Rc<RefCell<Vec<u8>>> = Rc::default();
            let (q, part) = (queue.clone(), partial.clone());
            let mut init_flag = false;
            c.watch(&site, &id, Some(Box::new(move |h, payload| {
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
            spawn_local(async move {
                let mut opened = false;
                while epoch.get_value() == mine && live.get_untracked() {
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

    on_cleanup({
        let stop_live = stop_live.clone();
        move || stop_live()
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

    let online = cam.online;
    view! {
        <section class="camview">
            <h2>{cam.name.clone()}</h2>
            <video node_ref=video class="player" controls playsinline muted></video>
            <p class="note">{status}</p>
            <div class="bar">
                <button on:click=go_live disabled=move || live.get() || !online>{if online { "Live" } else { "Offline" }}</button>
                <button class="plain" on:click=move |_| day.update(|d| *d = midnight(*d - DAY / 2))>"‹ day"</button>
                <b>{move || day_of(day.get())}</b>
                <button class="plain" on:click=move |_| day.update(|d| *d = midnight(*d + DAY + DAY / 2))>"day ›"</button>
            </div>
            <ul class="periods">
                <For each=move || periods.get() key=|p| p.id.clone() let:p>
                    <PeriodRow p=p client=client pics=pics play=play.clone() delete=delete.clone() owner=owner />
                </For>
            </ul>
            <Show when=move || periods.get().is_empty()><p class="note">"Nothing recorded this day."</p></Show>
            <Show when=move || owner.get()>
                <Settings site=site.clone() cam=cam.clone() client=client />
            </Show>
        </section>
    }
}

#[component]
fn PeriodRow<P, D>(p: Period, client: RwSignal<Option<Rc<Client>>, LocalStorage>, pics: Pics, play: P, delete: D, owner: ReadSignal<bool>) -> impl IntoView
where
    P: Fn(Period) + Clone + Send + Sync + 'static,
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
    let secs = (p.end - p.start) / 1000;
    let (p1, p2) = (p.clone(), p.clone());
    view! {
        <li>
            <button class="plain period" on:click=move |_| play(p1.clone())>
                {move || img.get().map(|u| view! { <img src=u alt="" /> })}
                <span><b>{time_of(p.start)}</b> " · " {secs} " s" {if p.kind == "large" { " · close to the camera" } else { "" }}</span>
            </button>
            <Show when=move || owner.get()>
                <button class="plain small" on:click={let (d, p2) = (delete.clone(), p2.clone()); move |_| d(p2.clone())}>"Delete here"</button>
            </Show>
        </li>
    }
}

#[component]
fn Settings(site: String, cam: Camera, client: RwSignal<Option<Rc<Client>>, LocalStorage>) -> impl IntoView {
    let s = cam.settings;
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
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let settings = CameraSettings {
            between: if every.get_untracked() == 0 { Between::Nothing } else { Between::Pictures { every_s: every.get_untracked() } },
            max_height: height.get_untracked(),
            fps: fps.get_untracked().clamp(1, 30),
            audio: s.audio,
            pre_roll_s: pre.get_untracked().min(30),
            post_roll_s: post.get_untracked().min(30),
        };
        let (site, id) = (site.clone(), cam.id.clone());
        spawn_local(async move {
            let Some(c) = client.get_untracked() else { return };
            // through the server, the camera is named with its site
            let camera = if c.is_lan() { id } else { format!("{site}/{id}") };
            match c.act(Action::SetCamera { camera, name: name.get_untracked(), settings }).await {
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
                <button type="submit">"Save"</button> <span class="note">{note}</span>
            </form>
        </details>
    }
}
