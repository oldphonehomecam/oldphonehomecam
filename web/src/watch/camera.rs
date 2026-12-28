//! A camera on the first page: its tile, live a tap away; and one that asks to join. Its view is view.rs.

use crate::locales::{fill, rich, w};

use domain::{Camera, Ms, Piece};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::{Action, Query};

use super::day::DayVideos;
use super::health::{computer_offline, next_month};
use super::parts::{Ask, since};
use super::settings::camera_ref;
use super::time::DAY;
use super::{Ctx, HomeCtx, card_sel, focus_soon, icon, reason, visible};
use crate::client::Client;
use crate::layer::Layer;
use crate::util::{self, Res};

/// A camera that isn't there, in short: "offline since 10:24", "put away", "hasn't connected yet"; none while
/// it's fine, or while we can't know.
pub(super) fn exception(ctx: Ctx, home: HomeCtx, c: &Camera, heading: bool) -> Option<String> {
    if c.pending {
        return Some(if heading { w().tiles.wants_to_join_heading } else { w().tiles.camera_wants_to_join }.into());
    }
    if c.settings.retired {
        return Some(if heading { w().tiles.put_away_heading } else { w().tiles.put_away }.into());
    }
    if c.online || !ctx.connected.get() || !ctx.fresh.get() {
        return None;
    }
    if ctx.joined.with(|j| j.contains(&c.id)) {
        return Some(if heading { w().tiles.joining_heading } else { w().tiles.joining }.into());
    }
    Some(if computer_offline(ctx, home).is_some() {
        if heading { w().tiles.home_offline_heading } else { w().tiles.home_offline }.into()
    } else if c.seen > 0 {
        fill(if heading { w().tiles.offline_since_heading } else { w().tiles.offline_since }, &[("time", &since(c.seen, &home.tz()))])
    } else {
        if heading { w().tiles.never_connected_heading } else { w().tiles.never_connected }.into()
    })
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
pub(super) async fn newest_still(c: &Client, home_id: String, camera: &Camera) -> Res<Option<Piece>> {
    let now = util::now_ms();
    let end = now + 60_000;
    let likely = if camera.online { (now - 5 * 60_000, end) } else { (camera.seen - 10 * 60_000, camera.seen + 60_000) };
    let day = (now - DAY, end);
    for (from, to) in [likely, day] {
        if from < day.0 {
            continue;
        }
        let v: Vec<Piece> = c.query(Query::Stills { home_id: home_id.clone(), camera: camera.id.clone(), from, to }).await?;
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

/// A camera now: its newest picture with its name on it, and only what's out of the ordinary. It opens the
/// camera, live.
#[component]
#[allow(clippy::too_many_lines, reason = "the picture's states, one after the other")]
pub(super) fn Tile(home: HomeCtx, id: String, today: DayVideos, open: Callback<String>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let camera = {
        let id = id.clone();
        Memo::new(move |prev: Option<&Camera>| {
            home.info.with(|s| s.cameras.iter().find(|c| c.id == id).cloned()).or_else(|| prev.cloned()).unwrap_or_else(|| Camera { id: id.clone(), ..Camera::default() })
        })
    };
    // back from another page: the one it had
    let had = camera.with_untracked(|c| ctx.pics.latest.with_untracked(|m| m.get(&c.id).cloned()));
    let pic = RwSignal::new(had.map_or(Pic::Loading, |(u, at)| Pic::Shown(u, at)));
    let fetching = StoredValue::new(false);
    let fetch = move || {
        let Some(c) = ctx.client.get_untracked() else { return };
        if fetching.get_value() {
            return;
        }
        fetching.set_value(true);
        let (home_id, camera) = (home.info.with_untracked(|s| s.id.clone()), camera.get_untracked());
        // one that keeps no pictures between videos has its videos'
        let moved = today.all.with_untracked(|v| v.iter().find(|v| v.p.camera == camera.id && v.p.picture.is_some()).map(|v| (v.p.picture.clone().unwrap_or_default(), v.p.start)));
        spawn_local(async move {
            let newest = match newest_still(&c, home_id, &camera).await {
                Ok(still) => Ok(still.map(|s| (s.hash, s.t0)).into_iter().chain(moved).max_by_key(|x| x.1)),
                Err(e) => Err(e),
            };
            let next = match newest {
                Ok(Some((hash, at))) => match ctx.pics.url_res(&c, &hash).await {
                    Ok(u) => {
                        ctx.pics.replace_latest(&camera.id, &hash, &u, at);
                        Some(Pic::Shown(u, at))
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
            // a picture that didn't come keeps the one shown (unless the month's viewing is used up)
            pic.try_update(|p| match next {
                Some(n) => *p = n,
                None if *p == Pic::Loading => *p = Pic::Failed,
                None => {}
            });
            fetching.try_set_value(false);
        });
    };
    // on each list read (or the page seen again), a newer picture from a camera that is there
    Effect::new(move |_| {
        ctx.listed.track();
        ctx.connects.track();
        ctx.vis_tick.track();
        if !visible() {
            return;
        }
        let online = camera.with_untracked(|c| c.online);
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
    let joining = Memo::new(move |_| camera.with(|c| !c.online && ctx.joined.with(|j| j.contains(&c.id))));
    // what's out of the ordinary; nothing while we can't know
    let off = Memo::new(move |_| {
        ctx.connected.get() && ctx.fresh.get() && !joining.get() && camera.with(|c| !c.online && !c.settings.retired) || computer_offline(ctx, home).is_some() && camera.with(|c| !c.online)
    });
    let records = {
        let id = id.clone();
        Memo::new(move |_| ctx.connected.get() && camera.with(|c| c.online) && today.all.with(|v| v.iter().find(|v| v.p.camera == id).is_some_and(|v| v.p.open)))
    };
    let age = Memo::new(move |_| {
        let now = ctx.now.get();
        pic.with(|p| if let Pic::Shown(_, t0) = p { (now - t0 > 600_000).then(|| ctx.ago(*t0, &home.tz())) } else { None })
    });
    let name = move || camera.with(|c| c.name.clone());
    let label = move || {
        let name = name();
        let template = if off.get() {
            let seen = camera.with(|c| c.seen);
            if seen > 0 {
                return fill(w().tiles.live_offline, &[("name", &name), ("time", &since(seen, &home.tz()))]);
            }
            w().tiles.live_never
        } else if joining.get() {
            w().tiles.live_joining
        } else if records.get() {
            w().tiles.live_recording
        } else {
            w().tiles.live_plain
        };
        fill(template, &[("name", &name)])
    };
    let flag = move || {
        if off.get() {
            Some(view! { <span class="flag bad">{icon::offline()}{w().tiles.offline}</span> }.into_any())
        } else if joining.get() {
            Some(view! { <span class="flag">{w().tiles.joining_2}</span> }.into_any())
        } else if records.get() {
            Some(view! { <span class="flag rec">{w().tiles.recording}</span> }.into_any())
        } else {
            age.get().map(|a| view! { <span class="flag">{a}</span> }.into_any())
        }
    };
    let words = move || match pic.get() {
        Pic::Empty => Some(w().tiles.no_picture_today.to_string()),
        Pic::Failed => Some(w().tiles.the_picture_didnt_load.into()),
        Pic::Quota => Some(fill(w().tiles.no_picture_until, &[("value", &next_month(ctx))])),
        Pic::Loading | Pic::Shown(..) => None,
    };
    let url = Memo::new(move |_| pic.with(|p| if let Pic::Shown(u, _) = p { Some(u.clone()) } else { None }));
    view! {
        <button type="button" class="bare tile" class:offline=off data-camera=id.clone() title=name aria-label=label on:click=move |_| open.run(id.clone())>
            <span class="pic" class:sk=move || pic.with(|p| *p == Pic::Loading)>
                {move || url.get().map(|u| view! { <img src=u alt="" on:error=move |_| pic.set(Pic::Failed) /> })}
                {move || words().map(|w| view! { <span class="none">{w}</span> })}
            </span>
            {flag}
            <span class="name" translate="no">{name}</span>
        </button>
    }
}

/// How a camera that asks to join stands with the owner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Idle,
    Adding,
    /// "Not mine": asks once, since it takes going to that device to undo it
    Refusing,
}

/// The cameras that ask to join: the owner says of one at a time whether it's theirs.
#[component]
pub(super) fn JoinRequests(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let waiting = Memo::new(move |_| home.info.with(|s| s.cameras.iter().filter(|c| c.pending).map(|c| c.id.clone()).collect::<Vec<_>>()));
    let first = Memo::new(move |_| waiting.with(|w| w.first().cloned()));
    let more = Memo::new(move |_| waiting.with(Vec::len).saturating_sub(1));
    move || {
        let id = first.get().filter(|_| ctx.owner.get())?;
        Some(view! { <JoinRequest home=home id=id more=more /> })
    }
}

#[component]
pub(super) fn JoinRequest(home: HomeCtx, id: String, more: Memo<usize>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let stage = RwSignal::new(Stage::Idle);
    let busy = RwSignal::new(false);
    let err = RwSignal::new(String::new());
    let ask = Layer::new().on_close(move || {
        stage.set(Stage::Idle);
        focus_soon(".ask .no");
    });
    let name = {
        let id = id.clone();
        Memo::new(move |was: Option<&String>| home.info.with(|s| s.cameras.iter().find(|c| c.id == id).map(|c| c.name.clone())).or_else(|| was.cloned()).unwrap_or_default())
    };
    let id = StoredValue::new(id);
    let act = move |add: bool| {
        let Some(c) = ctx.client.get_untracked() else { return };
        let (home_id, camera_id, name) = (home.info.with_untracked(|s| s.id.clone()), id.get_value(), name.get_untracked());
        busy.set(true);
        err.set(String::new());
        if add {
            stage.set(Stage::Adding);
        }
        spawn_local(async move {
            let camera = camera_ref(&c, &home_id, &camera_id);
            let r = c.act(if add { Action::ApproveCamera { camera } } else { Action::RemoveCamera { camera } }).await;
            match r {
                Ok(()) => {
                    ctx.frame.say(if add { fill(w().tiles.added, &[("name", &name)]) } else { fill(w().tiles.turned_away, &[("name", &name)]) }, false);
                    if !add {
                        ask.close();
                        ctx.reload().await;
                        focus_soon("#page-title");
                        return;
                    }
                    ctx.joined.update(|j| {
                        j.insert(camera_id.clone());
                    });
                    ctx.reload().await;
                    focus_soon(card_sel(&camera_id));
                    // the camera comes back on its next try: the list is read often until it's there
                    for _ in 0..60 {
                        util::sleep(2_000).await;
                        ctx.reload().await;
                        if ctx.homes.with_untracked(|v| v.iter().flat_map(|s| &s.cameras).any(|c| c.id == camera_id && c.online)) {
                            break;
                        }
                    }
                    ctx.joined.update(|j| {
                        j.remove(&camera_id);
                    });
                }
                Err(e) => {
                    busy.try_set(false);
                    if add {
                        stage.try_set(Stage::Idle);
                    }
                    err.try_set(fill(w().tiles.that_didnt_work_try_again, &[("value", &reason(&e))]));
                }
            }
        });
    };
    // why it can't be answered now
    let blocked = move || {
        if ctx.is_read_only() {
            Some(w().tiles.this_account_cant_add_cameras)
        } else if home.fixed_from_here(ctx) {
            Some(w().tiles.you_can_add_it_at)
        } else {
            home.blocked(ctx).map(|lost| if lost { w().tiles.you_can_add_it_when } else { w().tiles.you_can_add_it_when_2 })
        }
    };
    let actions = move || {
        match (blocked(), stage.get()) {
        (Some(why), _) => view! { <p class="hint">{why}</p> }.into_any(),
        (None, Stage::Refusing) => view! {
            <Ask question=fill(w().tiles.turn_away_to_ask_again, &[("name", &name.get_untracked())]) keep=w().tiles.keep_it_waiting act=w().tiles.turn_away acting=w().tiles.turning_away
                busy=busy.into() error=err on_keep=Callback::new(move |()| ask.close()) on_act=Callback::new(move |()| act(false)) />
        }
        .into_any(),
        (None, s) => view! {
            <Show when=move || !err.with(String::is_empty)><p class="field-error" role="alert">{err}</p></Show>
            <div class="actions">
                <button type="button" class="yes" disabled=busy aria-busy=move || busy.get().to_string() on:click=move |_| act(true)>{if s == Stage::Adding { w().tiles.adding } else { w().tiles.add_it }}</button>
                <button type="button" class="quiet no" disabled=busy on:click=move |_| { err.set(String::new()); stage.set(Stage::Refusing); ask.open(); }>{w().tiles.not_mine}</button>
            </div>
        }
        .into_any(),
    }
    };
    view! {
        <div class="ask" role="group" aria-label=move || fill(w().tiles.tile_wants_to_join, &[("name", &name.get())])>
            <p>{rich(w().tiles.join_prompt, |key| (key == "name").then(|| view! { <b translate="no">{name}</b> }.into_any()))}{move || (more.get() > 0).then(|| fill(w().tiles.more_after_it, &[("value", &more.get())]))}</p>
            {actions}
        </div>
    }
}
