//! A camera: its card in the overview (or, waiting to join, its waiting card), and its view (a day's periods, playback, live, recaps).

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Camera, CameraSettings, Kind, Ms, Period, Piece, Query, SiteInfo};

use super::settings::{Settings, cam_ref};
use super::time::{DAY, day_of, midnight, recap_file, stamp, time_of};
use super::{ClientSig, Ctx, Dot, HomeCtx, Pics, blob_url, card_sel, focus_soon, reason};
use crate::player::{Player, mime_of};
use crate::util::{self, Res};

/// A live segment waiting for the player: (is the init segment, its bytes).
pub(super) type Segment = (bool, Vec<u8>);

/// A camera in the overview's grid: its card, or, while it waits to join, a waiting card. The
/// same tile stays while the list is read again, so what it shows changes in place.
#[component]
pub(super) fn CamTile(home: HomeCtx, id: String, open: Callback<(SiteInfo, Camera)>) -> impl IntoView {
    let cam = Memo::new(move |prev: Option<&Camera>| {
        home.site.with(|s| s.cameras.iter().find(|c| c.id == id).cloned()).or_else(|| prev.cloned()).unwrap_or_else(|| Camera {
            id: id.clone(),
            name: String::new(),
            settings: CameraSettings::default(),
            seen: 0,
            online: false,
            pending: false,
        })
    });
    let pending = Memo::new(move |_| cam.with(|c| c.pending));
    // "✓ Added." for a moment once approved
    let added = RwSignal::new(false);
    move || {
        if pending.get() { view! { <WaitingCard home=home cam=cam added=added /> }.into_any() } else { view! { <CamCard home=home cam=cam added=added open=open /> }.into_any() }
    }
}

/// A card's picture: the newest of the last day.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Pic {
    Loading,
    /// its object URL and when it was taken
    Shown(String, Ms),
    /// none in the last day
    Empty,
    /// it didn't load
    Failed,
}

/// The card that opens a camera: its newest picture, its name, how it is.
#[component]
fn CamCard(home: HomeCtx, cam: Memo<Camera>, added: RwSignal<bool>, open: Callback<(SiteInfo, Camera)>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let pic = RwSignal::new(Pic::Loading);
    let fetching = StoredValue::new(false);
    let fetch = move || {
        let Some(c) = ctx.client.get_untracked() else { return };
        if fetching.get_value() {
            return;
        }
        fetching.set_value(true);
        let (site, camera) = (home.site.with_untracked(|s| s.id.clone()), cam.with_untracked(|c| c.id.clone()));
        spawn_local(async move {
            let now = util::now_ms();
            let stills: Res<Vec<Piece>> = c.query(Query::Stills { site, camera, from: now - DAY, to: now + 60_000 }).await;
            let next = match stills.map(|v| v.into_iter().max_by_key(|p| p.t0)) {
                Ok(Some(last)) => ctx.pics.url(&c, &last.hash).await.map(|u| Pic::Shown(u, last.t0)),
                Ok(None) => Some(Pic::Empty),
                Err(_) => None,
            };
            // a picture that didn't come keeps the one shown
            pic.try_update(|p| match next {
                Some(n) => *p = n,
                None if *p == Pic::Loading => *p = Pic::Failed,
                None => {}
            });
            fetching.try_set_value(false);
        });
    };
    // on each list read, a newer picture from a camera that is online
    Effect::new(move |_| {
        ctx.listed.track();
        let online = cam.with_untracked(|c| c.online);
        let due = match pic.get_untracked() {
            Pic::Loading => true,
            Pic::Shown(_, t0) => online && util::now_ms() - t0 > 120_000,
            Pic::Empty | Pic::Failed => online,
        };
        if due {
            fetch();
        }
    });
    // (dot, words, the end of its accessible name); seen from outside with the home offline,
    // the server says every camera is offline
    let state = Memo::new(move |_| {
        let c = cam.get();
        if !ctx.connected.get() {
            (Dot::Unknown, "Not known right now".to_string(), "status not known".to_string())
        } else if c.online && !home.offline() {
            (Dot::Ok, "Online".into(), "online".into())
        } else if c.settings.retired && !home.offline() {
            (Dot::Off, "Retired".into(), "retired".into())
        } else if c.seen > 0 && !home.offline() {
            let a = ctx.ago(c.seen, &home.tz());
            (Dot::Off, format!("Offline · seen {a}"), format!("offline, seen {a}"))
        } else {
            (Dot::Off, "Offline".into(), "offline".into())
        }
    });
    let id = cam.with_untracked(|c| c.id.clone());
    // no picture: none today from a camera that has sent some, or none ever
    let never = {
        let id = id.clone();
        move || home.health.with(|h| h.as_ref().and_then(|h| h.cameras.iter().find(|x| x.id == id)).and_then(|x| x.last_still).is_none_or(|t| t <= 0))
    };
    let shown = Memo::new(move |_| pic.with(|p| matches!(p, Pic::Shown(..))));
    let url = move || pic.with(|p| if let Pic::Shown(u, _) = p { u.clone() } else { String::new() });
    let age = move || {
        pic.with(|p| match p {
            Pic::Shown(_, t0) if util::now_ms() - t0 > 600_000 => Some(*t0),
            _ => None,
        })
        .map(|t0| view! { <span class="age">{ctx.ago(t0, &home.tz())}</span> })
    };
    let empty = move || match pic.get() {
        Pic::Empty if !never() => Some("No picture today"),
        Pic::Empty | Pic::Failed => Some("No picture yet"),
        Pic::Loading | Pic::Shown(..) => None,
    };
    let name = move || cam.with(|c| c.name.clone());
    let pick = move |_| open.run((home.site.get_untracked(), cam.get_untracked()));
    view! {
        <button class="bare cam" data-cam=id title=name aria-label=move || format!("{}, {}", name(), state.with(|s| s.2.clone())) on:click=pick>
            <span class="pic" class:sk=move || pic.with(|p| *p == Pic::Loading)>
                <Show when=move || shown.get()>
                    <img src=url alt="" on:error=move |_| pic.set(Pic::Failed) />
                </Show>
                {move || empty().map(|t| view! { <span>{t}</span> })}
                {age}
            </span>
            <span class="name">{name}</span>
            <span class="state" class:ok=move || state.with(|s| s.0 == Dot::Ok)>
                <i class=move || state.with(|s| s.0.class()) aria-hidden="true"></i>
                {move || state.with(|s| s.1.clone())}
            </span>
            <Show when=move || added.get()>
                <span class="added">"✓ Added."</span>
            </Show>
        </button>
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Idle,
    Approving,
    /// "Remove Porch?"
    Confirm,
    Removing,
}

/// A camera asking to join: the owner approves or removes it (two steps); anyone else sees it
/// waits.
#[component]
fn WaitingCard(home: HomeCtx, cam: Memo<Camera>, added: RwSignal<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let stage = RwSignal::new(Stage::Idle);
    let err = RwSignal::new(String::new());
    let root = NodeRef::<leptos::html::Div>::new();
    let id = cam.with_untracked(|c| c.id.clone());
    let name = move || cam.with(|c| c.name.clone());
    let here = format!(".cam.waiting[data-cam=\"{id}\"]");
    let act = {
        let (here, id) = (here.clone(), id.clone());
        move |approve: bool| {
            let Some(c) = ctx.client.get_untracked() else { return };
            let (site, camera_id, name) = (home.site.with_untracked(|s| s.id.clone()), id.clone(), name());
            let next = (!approve).then(|| next_focus(root));
            let here = here.clone();
            stage.set(if approve { Stage::Approving } else { Stage::Removing });
            err.set(String::new());
            spawn_local(async move {
                let camera = cam_ref(&c, &site, &camera_id);
                let r = c.act(if approve { Action::ApproveCamera { camera } } else { Action::RemoveCamera { camera } }).await;
                match r {
                    Ok(()) => {
                        added.try_set(approve);
                        ctx.reload().await;
                        ctx.frame.say(format!("{name} {}.", if approve { "added" } else { "removed" }), false);
                        if approve {
                            focus_soon(card_sel(&camera_id));
                            util::sleep(4_000).await;
                            added.try_set(false);
                        } else if let Some(next) = next {
                            focus_soon(next);
                        }
                    }
                    Err(e) => {
                        let what = if approve { "approve" } else { "remove" };
                        stage.try_set(if approve { Stage::Idle } else { Stage::Confirm });
                        err.try_set(format!("⚠ Couldn't {what}: {}. Try again.", reason(&e)));
                        focus_soon(format!("{here} {}", if approve { ".approve" } else { ".danger" }));
                    }
                }
            });
        }
    };
    let ask = {
        let here = here.clone();
        move |_| {
            err.set(String::new());
            stage.set(Stage::Confirm);
            focus_soon(format!("{here} .cancel"));
        }
    };
    let cancel = move || {
        err.set(String::new());
        stage.set(Stage::Idle);
        focus_soon(format!("{here} .remove"));
    };
    let keys = {
        let cancel = cancel.clone();
        move |e: leptos::ev::KeyboardEvent| {
            if e.key() == "Escape" && stage.get_untracked() == Stage::Confirm {
                cancel();
            }
        }
    };
    let blocked = move || home.blocked(ctx);
    let busy = move || matches!(stage.get(), Stage::Approving | Stage::Removing);
    let confirming = Memo::new(move |_| matches!(stage.get(), Stage::Confirm | Stage::Removing));
    let seen = move || {
        let (online, seen) = cam.with(|c| (c.online, c.seen));
        if online {
            "Connected now".to_string()
        } else if seen > 0 {
            format!("Last seen {}", ctx.ago(seen, &home.tz()))
        } else {
            "Not connected yet".into()
        }
    };
    let (approve, remove) = (act.clone(), act);
    let actions = move || {
        if !ctx.owner.get() {
            return view! { <p class="wait-note">"Waiting for the owner to approve."</p> }.into_any();
        }
        let why = move || {
            blocked().map(|lost| {
                view! {
                    <p class="wait-note">{if lost { "You can approve when the connection is back." } else { "You can approve when the home is back online." }}</p>
                }
            })
        };
        let error = move || (!err.with(String::is_empty)).then(|| view! { <p class="field-error" role="alert">{err.get()}</p> });
        let off = move || busy() || blocked().is_some();
        if confirming.get() {
            let (remove, cancel) = (remove.clone(), cancel.clone());
            view! {
                <div class="actions">
                    <p class="ask">{move || format!("Remove {}? It can ask to join again.", name())}</p>
                    {error}
                    {why}
                    <button class="danger" disabled=off aria-busy=move || (stage.get() == Stage::Removing).to_string() on:click=move |_| remove(false)>
                        {move || if stage.get() == Stage::Removing { "Removing…" } else { "Remove" }}
                    </button>
                    <button class="quiet cancel" disabled=busy on:click=move |_| cancel()>"Cancel"</button>
                </div>
            }
            .into_any()
        } else {
            let (approve, ask) = (approve.clone(), ask.clone());
            view! {
                <div class="actions">
                    {error}
                    {why}
                    <button class="approve" disabled=off aria-busy=move || (stage.get() == Stage::Approving).to_string() on:click=move |_| approve(true)>
                        {move || if stage.get() == Stage::Approving { "Approving…" } else { "Approve" }}
                    </button>
                    <button class="danger-secondary remove" disabled=off on:click=ask>"Remove"</button>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <div class="cam waiting" data-cam=id node_ref=root on:keydown=keys>
            <span class="pic">
                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" aria-hidden="true">
                    <path d="M3 8h3.5l2-2.5h7l2 2.5H21v11H3z"></path>
                    <circle cx="12" cy="13" r="3.5"></circle>
                </svg>
                <span>"New camera"</span>
            </span>
            <span class="name" title=name>{name}</span>
            <span class="badge warn">"Waiting to join"</span>
            <span class="seen">{seen}</span>
            {actions}
        </div>
    }
}

/// Where focus goes once this card has left: the next card (a waiting card's Approve), else
/// the grid's first card.
fn next_focus(root: NodeRef<leptos::html::Div>) -> String {
    let Some(me) = root.get_untracked() else { return "#page-title".into() };
    let pick = |e: web_sys::Element| {
        let id = e.get_attribute("data-cam").unwrap_or_default();
        if e.class_list().contains("waiting") { format!(".cam.waiting[data-cam=\"{id}\"] .approve") } else { card_sel(&id) }
    };
    if let Some(next) = me.next_element_sibling() {
        return pick(next);
    }
    match me.parent_element().and_then(|p| p.first_element_child()) {
        Some(first) if !first.is_same_node(Some(&me)) => pick(first),
        _ => "#page-title".into(),
    }
}

#[component]
pub(super) fn CamView(site: SiteInfo, cam: Camera, client: ClientSig, pics: Pics, owner: ReadSignal<bool>, removed: Callback<()>, back: Callback<()>) -> impl IntoView {
    let tz = site.tz.clone();
    let (home_keep, has_server) = (site.keep.places, site.server);
    let day = RwSignal::new(midnight(util::now_ms(), &tz));
    let (status, set_status) = signal(String::new());
    let (live, set_live) = signal(false);
    let st = CamState {
        site: site.id,
        camera: cam.id.clone(),
        name: cam.name.clone(),
        tz: tz.clone(),
        client,
        video: NodeRef::new(),
        player: StoredValue::new_local(None),
        epoch: StoredValue::new(0),
        live,
        set_live,
        playing: RwSignal::new(None),
        periods: RwSignal::new(vec![]),
        set_status,
    };
    st.load_periods(day);

    // closing the tab: tell the camera now, not when the connection times out
    let hide = window_event_listener(leptos::ev::pagehide, {
        let st = st.clone();
        move |_| st.stop_live()
    });
    on_cleanup({
        let st = st.clone();
        move || {
            hide.remove();
            st.stop_live();
        }
    });

    let online = cam.online;
    let (periods, playing, video) = (st.periods, st.playing, st.video);
    let (play, save, delete) = {
        let (a, b, c) = (st.clone(), st.clone(), st.clone());
        (move |p| a.play(p), move |p| b.save(p), move |p| c.delete(p))
    };
    view! {
        <section class="camview">
            <div class="head">
                <button class="plain back" on:click=move |_| back.run(())>"‹ Cameras"</button>
                <h2>{cam.name.clone()}</h2>
            </div>
            <video node_ref=video class="player" controls playsinline muted></video>
            <p class="note">{status}</p>
            <div class="bar">
                <button on:click={let st = st.clone(); move |_| st.go_live()} disabled=move || live.get() || !online>{if online { "Live" } else { "Offline" }}</button>
                <button class="plain" on:click={let tz = tz.clone(); move |_| day.update(|d| *d = midnight(*d - DAY / 2, &tz))}>"‹ day"</button>
                <b>{let tz = tz.clone(); move || day_of(day.get(), &tz)}</b>
                <button class="plain" on:click={let tz = tz.clone(); move |_| day.update(|d| *d = midnight(*d + DAY + DAY / 2, &tz))}>"day ›"</button>
            </div>
            <Recap site=st.site.clone() cam=cam.clone() tz=tz.clone() day=day client=client set_status=set_status />
            <ul class="periods">
                <For each=move || periods.get() key=|p| p.id.clone() let:p>
                    <PeriodRow p=p tz=tz.clone() online=online client=client pics=pics play=play.clone() save=save.clone() delete=delete.clone() owner=owner playing=playing />
                </For>
            </ul>
            <Show when=move || periods.get().is_empty()><p class="note">"Nothing recorded this day."</p></Show>
            <Show when=move || owner.get()>
                <Settings site=st.site.clone() cam=cam.clone() home_keep=home_keep has_server=has_server client=client removed=removed />
            </Show>
        </section>
    }
}

/// A camera view's state, and what its buttons do. The player shows a period or live video; the
/// newest request wins.
#[derive(Clone)]
struct CamState {
    site: String,
    camera: String,
    name: String,
    tz: String,
    client: ClientSig,
    video: NodeRef<leptos::html::Video>,
    player: StoredValue<Option<Rc<Player>>, LocalStorage>,
    /// a newer playback cancels an older one
    epoch: StoredValue<u32>,
    live: ReadSignal<bool>,
    set_live: WriteSignal<bool>,
    /// the period in the player
    playing: RwSignal<Option<String>>,
    /// the day's periods, newest first
    periods: RwSignal<Vec<Period>>,
    set_status: WriteSignal<String>,
}

impl CamState {
    /// The day's periods, again whenever the day changes.
    fn load_periods(&self, day: RwSignal<Ms>) {
        let st = self.clone();
        Effect::new(move |_| {
            let d = day.get();
            let st = st.clone();
            spawn_local(async move {
                let Some(c) = st.client.get_untracked() else { return };
                match c.query::<Vec<Period>>(Query::Periods { site: st.site.clone(), camera: st.camera.clone(), from: d, to: d + DAY }).await {
                    Ok(mut p) => {
                        // movement only (light changes and false starts keep no video)
                        p.retain(|p| p.open || p.kind == "motion" || p.kind == "large");
                        p.sort_by_key(|p| std::cmp::Reverse(p.start));
                        st.periods.set(p);
                    }
                    Err(e) => st.set_status.set(e),
                }
            });
        });
    }

    fn stop_live(&self) {
        if self.live.try_get_untracked() == Some(true) {
            if let Some(c) = self.client.get_untracked() {
                c.watch(&self.site, &self.camera, None);
            }
            self.set_live.set(false);
        }
    }

    /// Play a period: its init segment, then its chunks as they come.
    fn play(&self, p: Period) {
        self.stop_live();
        self.playing.set(Some(p.id.clone()));
        self.epoch.update_value(|g| *g += 1);
        let mine = self.epoch.get_value();
        let st = self.clone();
        spawn_local(async move {
            let (Some(c), Some(v)) = (st.client.get_untracked(), st.video.get_untracked()) else { return };
            let (player, epoch, tz) = (st.player, st.epoch, &st.tz);
            st.set_status.set(format!("loading {}…", time_of(p.start, tz)));
            let r: Res<()> = async {
                let mut pieces: Vec<Piece> = c.query(Query::PeriodPieces { site: st.site.clone(), camera: st.camera.clone(), period: p.id.clone() }).await?;
                pieces.sort_by_key(|x| x.seq);
                let (init, chunks) = pieces.split_first().ok_or("this period has no video")?;
                let init = c.fetch(&init.hash).await?;
                let mime = mime_of(&init).or_else(|| p.codec.map(|c| format!("video/mp4; codecs=\"{c}\""))).ok_or("unknown codec")?;
                let pl = Player::open(&v, &mime).await?;
                pl.append(&init).await?;
                player.set_value(Some(Rc::new(pl)));
                for (i, ch) in chunks.iter().enumerate() {
                    let b = c.fetch(&ch.hash).await?;
                    if epoch.try_get_value() != Some(mine) {
                        return Ok(());
                    }
                    let pl = player.try_get_value().flatten().ok_or("stopped")?;
                    pl.append(&b).await?;
                    if i == 0 {
                        pl.seek_start();
                    }
                }
                if let Some(pl) = player.try_get_value().flatten() {
                    pl.finish();
                }
                Ok(())
            }
            .await;
            if epoch.try_get_value() == Some(mine) {
                st.set_status.set(match r {
                    Ok(()) => format!("{} · {}", day_of(p.start, tz), time_of(p.start, tz)),
                    Err(e) => e,
                });
            }
        });
    }

    /// Live video: the camera's fragments, rebuilt from their parts and appended in order, until
    /// the view stops it or the video stops coming.
    fn go_live(&self) {
        self.epoch.update_value(|g| *g += 1);
        let (Some(c), Some(v)) = (self.client.get_untracked(), self.video.get_untracked()) else { return };
        self.playing.set(None);
        self.set_live.set(true);
        self.set_status.set("waiting for the camera…".into());
        self.player.set_value(None);
        let queue: Rc<RefCell<Vec<Segment>>> = Rc::default();
        let partial: Rc<RefCell<Vec<u8>>> = Rc::default();
        let (q, part) = (queue.clone(), partial);
        let last = Rc::new(std::cell::Cell::new(util::mono()));
        let l = last.clone();
        let mut init_flag = false;
        c.watch(
            &self.site,
            &self.camera,
            Some(Box::new(move |h, payload| {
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
            })),
        );
        let mine = self.epoch.get_value();
        let st = self.clone();
        spawn_local(async move {
            let (player, set_status) = (st.player, st.set_status);
            let mut opened = false;
            while st.epoch.try_get_value() == Some(mine) && st.live.try_get_untracked() == Some(true) {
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
                    st.stop_live();
                    set_status.set(why.into());
                    break;
                }
                let items: Vec<Segment> = std::mem::take(&mut *queue.borrow_mut());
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
                    } else if opened && let Some(pl) = player.try_get_value().flatten() {
                        let _ = pl.append(&bytes).await;
                    }
                }
                if opened && let Some(pl) = player.try_get_value().flatten() {
                    pl.follow().await;
                }
                util::sleep(100).await;
            }
        });
    }

    fn delete(&self, p: Period) {
        let st = self.clone();
        spawn_local(async move {
            let Some(c) = st.client.get_untracked() else { return };
            match c.act(Action::DeletePeriod { site: st.site.clone(), camera: st.camera.clone(), period: p.id.clone() }).await {
                Ok(()) => st.periods.update(|v| v.retain(|x| x.id != p.id)),
                Err(e) => st.set_status.set(e),
            }
        });
    }

    /// A period as one video file: its pieces joined (the same bytes playback appends).
    fn save(&self, p: Period) {
        let st = self.clone();
        let file = util::file_name(&self.name, &stamp(p.start, &self.tz, true), "mp4");
        spawn_local(async move {
            let Some(c) = st.client.get_untracked() else { return };
            st.set_status.set("preparing the file…".into());
            let r: Res<String> = async {
                let mut pieces: Vec<Piece> = c.query(Query::PeriodPieces { site: st.site.clone(), camera: st.camera.clone(), period: p.id.clone() }).await?;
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
                    st.set_status.set(format!("saved {file}"));
                    // the download has its copy once it starts
                    util::sleep(60_000).await;
                    let _ = web_sys::Url::revoke_object_url(&url);
                }
                Err(e) => st.set_status.set(e),
            }
        });
    }
}

/// The day's recap: picture and video, once the agent has built it, with buttons to save and
/// share them.
#[component]
fn Recap(site: String, cam: Camera, tz: String, day: RwSignal<Ms>, client: ClientSig, set_status: WriteSignal<String>) -> impl IntoView {
    // object URLs, and the same as files for the share sheet
    let recap = RwSignal::new((None::<String>, None::<String>));
    let recap_files = StoredValue::new_local(Vec::<wasm_bindgen::JsValue>::new());
    {
        let (id, name, tz) = (cam.id.clone(), cam.name.clone(), tz.clone());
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
                if let Some(b) = match newest(Kind::Recap) {
                    Some(p) => c.fetch(&p.hash).await.ok(),
                    None => None,
                } {
                    urls.0 = blob_url(&b, "image/jpeg");
                    files.extend(util::file(&b, &file("jpg"), "image/jpeg"));
                }
                if let Some(b) = match newest(Kind::RecapVideo) {
                    Some(p) => c.fetch(&p.hash).await.ok(),
                    None => None,
                } {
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
    move || {
        let (img, vid) = recap.get();
        let (pic_name, vid_name) = (recap_file(&cam.name, day.get(), &tz, "jpg"), recap_file(&cam.name, day.get(), &tz, "mp4"));
        (img.is_some() || vid.is_some()).then(|| {
            view! {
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
                            if let Err(e) = util::share(&files).await
                                && !e.contains("Abort") { set_status.set(e); }
                        })>"Share"</button>
                    })}
                </p>
            }
        })
    }
}

#[component]
#[allow(clippy::needless_pass_by_value, reason = "Leptos props are owned")]
pub(super) fn PeriodRow<P, S, D>(
    p: Period,
    tz: String,
    online: bool,
    client: ClientSig,
    pics: Pics,
    play: P,
    save: S,
    delete: D,
    owner: ReadSignal<bool>,
    playing: RwSignal<Option<String>>,
) -> impl IntoView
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
    // two clicks (like Remove camera): a delete reaches every place and has no undo; the
    // second click is asked for 5 s
    let (sure, set_sure) = signal(false);
    let del = move |_| {
        if sure.get_untracked() {
            return delete(p2.clone());
        }
        set_sure.set(true);
        spawn_local(async move {
            util::sleep(5000).await;
            set_sure.try_set(false);
        });
    };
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
                <button class="plain small" class:danger=sure on:click=del.clone()>{move || if sure.get() { "Click again to delete" } else { "Delete" }}</button>
            </Show>
        </li>
    }
}

/// A picture, or a same-sized placeholder saying `empty` (also when the picture won't decode).
pub(super) fn picture(img: ReadSignal<Option<String>>, set_img: WriteSignal<Option<String>>, empty: &'static str) -> impl IntoView {
    move || match img.get() {
        Some(u) => view! { <img src=u alt="" on:error=move |_| set_img.set(None) /> }.into_any(),
        None => view! { <div class="noimg">{empty}</div> }.into_any(),
    }
}
