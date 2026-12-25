//! A camera in the overview: its card, or, waiting to join, its waiting card. Its view is
//! view.rs.

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, Camera, CameraSettings, Ms, Piece, Query};

use super::settings::cam_ref;
use super::time::DAY;
use super::{Ctx, Dot, HomeCtx, Pick, card_sel, focus_soon, plan_link, reason, visible};
use crate::client::Client;
use crate::util::{self, Res};

/// How a camera is: (dot, words, the end of its accessible name). Seen from outside with the
/// home offline, the server says every camera is offline, so that isn't said.
pub(super) fn cam_state(ctx: Ctx, home: HomeCtx, c: &Camera) -> (Dot, String, String) {
    if ctx.starting.get() {
        (Dot::Unknown, "Checking…".to_string(), "checking".to_string())
    } else if !ctx.connected.get() {
        (Dot::Unknown, "Not known right now".to_string(), "status not known".to_string())
    } else if c.online && !home.offline() {
        (Dot::Ok, "Online".into(), "online".into())
    } else if c.settings.retired && !home.offline() {
        (Dot::Off, "Retired".into(), "retired".into())
    } else if c.seen > 0 && !home.offline() {
        let a = ctx.ago(c.seen, &home.tz());
        (Dot::Danger, format!("Offline · seen {a}"), format!("offline, seen {a}"))
    } else {
        (Dot::Danger, "Offline".into(), "offline".into())
    }
}

/// A camera in the overview's grid: its card, or, while it waits to join, a waiting card. The
/// same tile stays while the list is read again, so what it shows changes in place.
#[component]
pub(super) fn CamTile(home: HomeCtx, id: String, open: Callback<Pick>) -> impl IntoView {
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
    /// transient network/decode failure
    Failed,
    /// monthly viewing allowance reached
    Quota,
}

/// A camera's newest picture of the last day. The list has one a minute: first only where the
/// newest should be, and the whole day when it isn't there.
async fn newest_still(c: &Client, site: String, cam: &Camera) -> Res<Option<Piece>> {
    let now = util::now_ms();
    let end = now + 60_000;
    let likely = if cam.online { (now - 5 * 60_000, end) } else { (cam.seen - 10 * 60_000, cam.seen + 60_000) };
    let day = (now - DAY, end);
    for (from, to) in [likely, day] {
        if from < day.0 {
            continue;
        }
        let v: Vec<Piece> = c.query(Query::Stills { site: site.clone(), camera: cam.id.clone(), from, to }).await?;
        if let Some(p) = v.into_iter().max_by_key(|p| p.t0) {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

fn is_quota_err(e: &str) -> bool {
    let l = e.to_lowercase();
    l.contains("limit reached") || l.contains("quota") || l.contains("egress") || l.contains("402")
}

/// The card that opens a camera: its newest picture, its name, how it is.
#[component]
fn CamCard(home: HomeCtx, cam: Memo<Camera>, added: RwSignal<bool>, open: Callback<Pick>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    // back from another page: the one it had
    let had = cam.with_untracked(|c| ctx.pics.latest.with_untracked(|m| m.get(&c.id).cloned()));
    let pic = RwSignal::new(had.map_or(Pic::Loading, |(u, at)| Pic::Shown(u, at)));
    let fetching = StoredValue::new(false);
    let fetch = move || {
        let Some(c) = ctx.client.get_untracked() else { return };
        if fetching.get_value() {
            return;
        }
        fetching.set_value(true);
        let (site, camera) = (home.site.with_untracked(|s| s.id.clone()), cam.get_untracked());
        spawn_local(async move {
            let next = match newest_still(&c, site, &camera).await {
                Ok(Some(last)) => match ctx.pics.url_res(&c, &last.hash).await {
                    Ok(u) => {
                        ctx.pics.replace_latest(&camera.id, &last.hash, &u, last.t0);
                        Some(Pic::Shown(u, last.t0))
                    }
                    Err(e) if is_quota_err(&e) => {
                        ctx.quota_hit.try_set(true);
                        Some(Pic::Quota)
                    }
                    Err(_) => None,
                },
                Ok(None) => Some(Pic::Empty),
                Err(e) if is_quota_err(&e) => {
                    ctx.quota_hit.try_set(true);
                    Some(Pic::Quota)
                }
                Err(_) => None,
            };
            // a picture that didn't come keeps the one shown (unless it hit quota)
            pic.try_update(|p| match next {
                Some(n) => *p = n,
                None if *p == Pic::Loading => *p = Pic::Failed,
                None => {}
            });
            fetching.try_set_value(false);
        });
    };
    // on each list read (or tab returning visible), a newer picture from a camera that is online
    Effect::new(move |_| {
        ctx.listed.track();
        ctx.connects.track();
        ctx.vis_tick.track();
        if !visible() {
            return;
        }
        let online = cam.with_untracked(|c| c.online);
        let due = match pic.get_untracked() {
            Pic::Loading => true,
            Pic::Shown(_, t0) => online && util::now_ms() - t0 > 120_000,
            Pic::Empty | Pic::Failed => online,
            Pic::Quota => false,
        };
        if due {
            fetch();
        }
    });
    // just approved: the camera comes back on its next try
    let state = Memo::new(move |_| cam.with(|c| if added.get() && !c.online && ctx.connected.get() { (Dot::Unknown, "Joining…".into(), "joining".into()) } else { cam_state(ctx, home, c) }));
    let off = Memo::new(move |_| state.with(|s| s.0 == Dot::Danger));
    // under the name: "Offline" is on the picture, so this says since when, or why
    let line = move || {
        if !off.get() {
            return state.with(|s| s.1.clone());
        }
        let seen = cam.with(|c| c.seen);
        if home.offline() {
            "The home is offline".into()
        } else if seen > 0 {
            format!("Last seen {}", ctx.ago(seen, &home.tz()))
        } else {
            "Not seen yet".into()
        }
    };
    let id = cam.with_untracked(|c| c.id.clone());
    // no picture: none today from a camera that has sent some, or none ever
    let never = {
        let id = id.clone();
        move || home.health.with(|h| h.as_ref().and_then(|h| h.cameras.iter().find(|x| x.id == id)).and_then(|x| x.last_still).is_none_or(|t| t <= 0))
    };
    let shown = Memo::new(move |_| pic.with(|p| matches!(p, Pic::Shown(..))));
    let url = move || pic.with(|p| if let Pic::Shown(u, _) = p { u.clone() } else { String::new() });
    // Read ctx.now unconditionally so the badge reactively appears once a still ages past 10 minutes
    let age = move || {
        let now = ctx.now.get();
        pic.with(|p| match p {
            Pic::Shown(_, t0) if now.saturating_sub(*t0) > 600_000 => Some(*t0),
            _ => None,
        })
        .map(|t0| view! { <span class="age">{ctx.ago(t0, &home.tz())}</span> })
    };
    let placeholder = move || match pic.get() {
        Pic::Empty if !never() => Some(("No picture today", false)),
        Pic::Empty => Some(("No picture yet", false)),
        Pic::Failed => Some(("Couldn't load picture", false)),
        Pic::Quota => Some(("Monthly viewing limit reached", true)),
        Pic::Loading | Pic::Shown(..) => None,
    };
    let name = move || cam.with(|c| c.name.clone());
    let pick = move |_| open.run((home, cam.with_untracked(|c| c.id.clone())));
    view! {
        <button class="bare cam" class:offline=off data-cam=id title=name aria-label=move || format!("{}, {}", name(), state.with(|s| s.2.clone())) on:click=pick>
            <span class="pic" class:sk=move || pic.with(|p| *p == Pic::Loading)>
                <Show when=move || shown.get()>
                    <img src=url alt="" on:error=move |_| pic.set(Pic::Failed) />
                </Show>
                {move || if off.get() {
                    view! {
                        <span class="off-cover">
                            <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M9.5 5.5h6l2 2.5H21v10M18 19H3V8h3.5M9.6 10.6a3.5 3.5 0 0 0 4.8 4.8M3 3l18 18"></path>
                            </svg>
                            "Offline"
                        </span>
                    }.into_any()
                } else {
                    view! {
                        {placeholder().map(|(t, is_quota)| view! { <span class:pic-quota=is_quota>{t}</span> })}
                        {age()}
                    }.into_any()
                }}
            </span>
            <span class="name">{name}</span>
            <span class="state" class:ok=move || state.with(|s| s.0 == Dot::Ok) class:danger=off>
                <i class=move || state.with(|s| s.0.class()) aria-hidden="true"></i>
                {line}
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
                            // read the list often until it is online (it says "Joining…")
                            for _ in 0..30 {
                                util::sleep(2_000).await;
                                ctx.reload().await;
                                if ctx.sites.with_untracked(|v| v.iter().flat_map(|s| &s.cameras).any(|c| c.id == camera_id && c.online)) {
                                    break;
                                }
                            }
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
            if ctx.is_read_only() {
                return Some(
                    view! {
                        <p class="wait-note">{util::or_in_app("Renew plan to approve cameras. ", "This account is read-only for now: it can't approve cameras.")}{plan_link("Renew plan", "")}</p>
                    }
                    .into_any(),
                );
            }
            blocked().map(|lost| {
                view! {
                    <p class="wait-note">{if lost { "You can approve when the connection is back." } else { "You can approve when the home is back online." }}</p>
                }
                .into_any()
            })
        };
        let error = move || (!err.with(String::is_empty)).then(|| view! { <p class="field-error" role="alert">{err.get()}</p> });
        let off = move || busy() || ctx.is_read_only() || blocked().is_some();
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
