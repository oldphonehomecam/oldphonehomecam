//! How the home is doing: one sentence under its name, and what it opens, Things to check
//! (docs/design/01-home.md).

use crate::locales::{fill, w};

use domain::{Disk, Health};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::day::DayVideos;
use super::parts::{and, since};
use super::time::{gb, hm, month_day, short_day};
use super::{Ctx, HomeCtx, READ_ONLY_GRACE_SECS, icon};
use crate::layer::Layer;
use crate::util;

/// Where a thing to check leads.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Lead {
    Nowhere,
    /// a camera, by its id
    Camera(String),
    /// how long videos are kept
    Kept,
}

/// Something that needs a look, in words: what, more about it, what to do.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Problem {
    /// something doesn't work now, or video is lost; else it works and needs someone
    pub broken: bool,
    pub headline: String,
    short_headline: Option<String>,
    pub detail: String,
    pub todo: String,
    pub lead: Lead,
}

/// When the account's saved videos go, once its plan ended: "14 Jan".
pub(super) fn plan_ended(ctx: Ctx) -> Option<String> {
    let since = ctx.account.with(|a| a.is_read_only().then_some(a.read_only_since)).filter(|_| !ctx.lan.get())?;
    let tz = ctx.homes.with(|v| v.first().map(|s| s.tz.clone())).unwrap_or_else(util::browser_tz);
    // "Thu 14 Jan" without its weekday
    Some(since.map_or_else(|| w().health.health_30_days_after_it_ended.into(), |s| month_day((s.saturating_add(READ_ONLY_GRACE_SECS) as i64) * 1000, &tz)))
}

/// The first of next month, when viewing starts anew: "1 Jan".
pub(super) fn next_month(ctx: Ctx) -> String {
    let c = super::time::clock(ctx.now.get(), "");
    let m = if c[1] == 12 { 1 } else { c[1] + 1 };
    let mid = domain::days_from_civil(if c[1] == 12 { c[0] + 1 } else { c[0] }, m, 1) * super::time::DAY + super::time::DAY / 2;
    month_day(mid, "UTC")
}

/// The home computer isn't there, seen from outside: since when, and how many of the home's cameras
/// record straight to the cloud and still work. None while it answers, or in a home without one.
pub(super) fn computer_offline(ctx: Ctx, home: HomeCtx) -> Option<(i64, usize)> {
    if ctx.lan.get() || !ctx.connected.get() || home.is_cloud_only(ctx) {
        return None;
    }
    // a home made on the web says so only in the list of homes
    let gone = home.meta(ctx).is_some_and(|m| m.has_computer && !m.computer_connected);
    (gone || home.offline()).then(|| (home.health.with(|h| h.as_ref().map_or(0, |h| h.at)), home.meta(ctx).map_or(0, |m| m.direct_cameras_online)))
}

/// What needs a look, the worst first; empty when nothing does. While the home computer is offline its
/// cameras being offline follows from it and isn't listed.
#[allow(clippy::too_many_lines, reason = "one closed list of problems, in order")]
pub(super) fn problems(ctx: Ctx, home: HomeCtx, h: &Health, tz: &str) -> Vec<Problem> {
    let mut v: Vec<Problem> = vec![];
    let add =
        |v: &mut Vec<Problem>, broken: bool, headline: String, detail: String, todo: &str, lead: Lead| v.push(Problem { broken, headline, short_headline: None, detail, todo: todo.into(), lead });
    let cloud_only = home.is_cloud_only(ctx);
    let ended = plan_ended(ctx);
    if let Some(until) = &ended {
        let (what, more) = if util::in_app() {
            (w().health.this_account_is_paused, w().camera_health.its_cameras_dont_record_and)
        } else {
            (w().health.your_plan_ended, w().camera_health.cameras_dont_record_to_the)
        };
        add(&mut v, false, fill(w().health.videos_in_the_cloud_stay, &[("what", &what), ("until", &until)]), more.into(), "", Lead::Nowhere);
    }
    let gone = computer_offline(ctx, home);
    if let Some((at, others)) = gone {
        let time = (at > 0).then(|| since(at, tz));
        let more = match others {
            0 => w().camera_health.phones_and_laptops_go_on.into(),
            n if crate::locales::lang().one(n as i64) => fill(w().camera_health.cloud_cameras_one, &[("n", &n)]),
            n => fill(w().camera_health.cloud_cameras_other, &[("n", &n)]),
        };
        let headline = time.as_ref().map_or_else(|| w().health.home_computer_offline.to_string(), |time| fill(w().health.home_computer_offline_since, &[("time", time)]));
        let short_headline = time.map(|time| fill(w().health.home_computer_offline_short, &[("time", &time)]));
        v.push(Problem { broken: true, headline, short_headline, detail: more, todo: w().camera_health.check_that_its_on_and.into(), lead: Lead::Nowhere });
    }
    if home.info.with(|s| !s.retention.places.camera && !s.retention.places.home && !s.retention.places.cloud) {
        add(&mut v, true, w().health.no_video_is_being_kept.into(), String::new(), w().health.choose_where_to_keep_it, Lead::Kept);
    }
    // cameras: offline ones, then those that send no picture, then those about to stop
    let up = ended.is_none() && gone.is_none();
    let settings = |id: &str| home.info.with(|s| s.cameras.iter().find(|c| c.id == id).map(|c| (c.settings.between, ctx.joined.with(|j| j.contains(id)))));
    let cameras: Vec<_> = h.cameras.iter().filter(|c| !c.pending && !c.retired).collect();
    for c in cameras.iter().filter(|c| up && !c.online) {
        if settings(&c.id).is_some_and(|s| s.1) {
            continue;
        }
        let lead = Lead::Camera(c.id.clone());
        if c.seen <= 0 {
            add(&mut v, true, fill(w().camera_health.hasnt_connected_yet, &[("name", &c.name)]), String::new(), w().camera_health.check_that_its_on_and_2, lead);
            continue;
        }
        let (detail, todo) = offline_words(c);
        let time = since(c.seen, tz);
        let args: &[(&str, &dyn std::fmt::Display)] = &[("name", &c.name), ("time", &time)];
        v.push(Problem { broken: true, headline: fill(w().camera_health.has_been_offline_since, args), short_headline: Some(fill(w().camera_health.short_offline, args)), detail, todo, lead });
    }
    for c in cameras.iter().filter(|c| c.online) {
        let every = settings(&c.id).and_then(|s| if let domain::Between::Pictures { every_s } = s.0 { Some(i64::from(every_s)) } else { None });
        // while it records a video it takes no pictures: one that began after the last may go on
        let newest = c.last_still.max(c.last_recording);
        let long = if c.last_recording > c.last_still { 3_600_000 } else { 600_000 };
        if let (Some(every), Some(at)) = (every, newest.filter(|t| *t > 0))
            && h.at - at > (every * 5_000).max(long)
            // one that just came back has old pictures: this page has seen it connected long enough to know
            && ctx.there.with_value(|t| t.get(&c.id).is_some_and(|since| util::now_ms() - since > (every * 3_000).max(180_000)))
            && up
        {
            add(
                &mut v,
                false,
                fill(w().camera_health.no_picture_from_since, &[("name", &c.name), ("time", &since(at, tz))]),
                w().camera_health.its_connected_but_sends_none.into(),
                w().camera_health.check_that_nothing_else_uses,
                Lead::Camera(c.id.clone()),
            );
        }
    }
    if ctx.quota_hit.get() {
        add(&mut v, false, fill(w().health.this_months_viewing_is_used, &[("value", &next_month(ctx))]), w().health.the_cameras_go_on_recording.into(), "", Lead::Nowhere);
    }
    for c in cameras.iter().filter(|c| c.online) {
        let p = c.power.unwrap_or_default();
        if p.low() {
            add(
                &mut v,
                false,
                fill(w().camera_health.has_battery_and_isnt_plugged, &[("name", &c.name), ("value2", &p.battery.unwrap_or(0))]),
                w().camera_health.it_stops_recording_when_the.into(),
                w().camera_health.plug_it_in,
                Lead::Camera(c.id.clone()),
            );
        } else if p.hot {
            add(
                &mut v,
                false,
                fill(w().camera_health.is_hot, &[("name", &c.name)]),
                w().camera_health.it_records_at_lower_quality.into(),
                w().camera_health.move_it_out_of_the,
                Lead::Camera(c.id.clone()),
            );
        }
    }
    if ctx.no_owner.get() {
        add(&mut v, false, w().health.anyone_on_this_wi_fi.into(), w().health.this_home_has_no_owner.into(), w().health.set_it_on_the_home, Lead::Nowhere);
    }
    // with several computers: one that is off, while the home goes on
    for c in h.computers.iter().filter(|c| h.computer_online && c.code.is_none() && !c.online) {
        let at = format!("{}.", ago_or_never(ctx, c.seen, tz));
        if c.main {
            let who = h.computers.iter().find(|c| c.in_charge).map_or_else(|| w().health.another_one.to_string(), |c| c.name.clone());
            add(
                &mut v,
                false,
                fill(w().health.the_main_computer_is_offline, &[("name", &c.name)]),
                fill(w().health.took_over, &[("at", &at), ("who", &who)]),
                w().camera_health.turn_it_on_again_it,
                Lead::Nowhere,
            );
        } else {
            add(
                &mut v,
                false,
                fill(w().health.the_spare_computer_is_offline, &[("name", &c.name)]),
                fill(w().health.without_it_nothing_takes_over, &[("at", &at)]),
                w().camera_health.check_that_its_on_and_3,
                Lead::Nowhere,
            );
        }
    }
    if !cloud_only && gone.is_none() {
        let d = &h.disk;
        if d.total > 0 && d.free < d.floor + d.total / 20 {
            let (what, more) = if d.free < d.floor {
                (w().health.the_home_computer_is_full, w().health.the_oldest_video_is_deleted.to_string())
            } else {
                (w().health.the_home_computer_is_almost, fill(w().camera_health.left_when_its_full_the, &[("size", &gb(d.free))]))
            };
            add(&mut v, false, what.into(), more, w().health.keep_videos_for_fewer_days, Lead::Kept);
        }
        if h.cloud_linked == Some(false) {
            add(&mut v, false, w().health.the_home_computer_cant_reach.into(), w().health.videos_wait_at_home_and.into(), w().camera_health.check_the_homes_internet, Lead::Nowhere);
        } else if h.unsent > 500 {
            add(&mut v, false, w().camera_health.still_sending_older_videos_to.into(), w().camera_health.as_fast_as_the_homes.into(), "", Lead::Nowhere);
        }
    }
    // broken before to do, each in the order above; an ended plan explains the rest
    v.sort_by_key(|p| (ended.is_none() && !p.broken, false));
    v
}

/// Why a camera may be offline, and what to do: (detail, what to do).
pub(super) fn offline_words(c: &domain::CameraHealth) -> (String, String) {
    let p = c.power.unwrap_or_default();
    match p.battery {
        Some(b) if b <= 20 && p.charging != Some(true) => (fill(w().camera_health.its_battery_was_at_and, &[("b", &b)]), w().camera_health.plug_it_in_and_start.into()),
        _ => (w().camera_health.a_phone_or_laptop_goes.into(), w().camera_health.check_that_its_on_plugged.into()),
    }
}

/// How the home is, in a sentence: its icon's kind ("bad", "todo", "ok", "unknown"), the words, and more
/// after them.
fn sentence(ctx: Ctx, home: HomeCtx, list: &[Problem]) -> (&'static str, String, String) {
    if ctx.starting.get() || (ctx.connected.get() && (!ctx.fresh.get() || (home.health.with(Option::is_none) && !home.check_failed.get()))) {
        return ("unknown", w().health.checking.into(), String::new());
    }
    if !ctx.connected.get() || home.health.with(Option::is_none) {
        return ("unknown", w().health.not_known_right_now.into(), fill(w().health.last_checked, &[("time", &since(ctx.listed_at.get(), &home.tz()))]));
    }
    if let Some(first) = list.first() {
        // several offline: one sentence for them
        let off: Vec<String> = list
            .iter()
            .filter(|p| p.broken && matches!(p.lead, Lead::Camera(_)))
            .filter_map(|p| if let Lead::Camera(id) = &p.lead { home.info.with(|s| s.cameras.iter().find(|c| c.id == *id).map(|c| c.name.clone())) } else { None })
            .collect();
        let kind = if first.broken { "bad" } else { "todo" };
        let (what, said) = match off.len() {
            2 if first.broken && matches!(first.lead, Lead::Camera(_)) => (fill(w().camera_health.are_offline, &[("value", &and(&off))]), 2),
            n @ 3.. if first.broken && matches!(first.lead, Lead::Camera(_)) => (fill(w().camera_health.cameras_are_offline, &[("n", &n)]), n),
            // shorter than on the sheet: it stands on one line
            _ => (first.short_headline.as_ref().unwrap_or(&first.headline).clone(), 1),
        };
        let more = list.len() - said;
        return (kind, what, if more > 0 { fill(w().health.and_more, &[("more", &more)]) } else { String::new() });
    }
    let names: Vec<String> = home.info.with(|s| s.cameras.iter().filter(|c| !c.pending && !c.settings.retired).map(|c| c.name.clone()).collect());
    // at home, cameras that record straight to the cloud aren't seen
    let count = if ctx.lan.get() && home.info.with(|s| s.cloud) { w().camera_health.cameras_are_on } else { w().camera_health.all_cameras_on };
    let words = match names.as_slice() {
        [] => String::new(),
        [one] => fill(w().camera_health.is_on, &[("one", &one)]),
        [a, b] => fill(w().camera_health.and_are_on, &[("a", &a), ("b", &b)]),
        v => fill(count, &[("n", &v.len())]),
    };
    if names.is_empty() {
        return ("none", String::new(), String::new());
    }
    ("ok", words, String::new())
}

fn sign(kind: &str) -> AnyView {
    match kind {
        "bad" => icon::offline().into_any(),
        "todo" => icon::todo().into_any(),
        "ok" => icon::fine().into_any(),
        _ => icon::unknown().into_any(),
    }
}

/// "Last heard 3 h ago", or that it wasn't yet.
pub(super) fn ago_or_never(ctx: Ctx, seen: i64, tz: &str) -> String {
    if seen > 0 { fill(w().camera_health.last_heard, &[("time", &ctx.ago(seen, tz))]) } else { w().camera_health.not_heard_yet.into() }
}

/// A camera's state in More details: "Online · battery 54%, saving power", "Offline · seen 3 h
/// ago (battery was 100%)".
fn camera_now(ctx: Ctx, c: &domain::CameraHealth, tz: &str) -> String {
    let p = c.power.unwrap_or_default();
    if c.pending {
        return w().camera_health.waits_for_the_owner.into();
    }
    if !c.online {
        let state = if c.retired { w().camera_health.put_away } else { w().health.offline };
        let seen = if c.seen > 0 { fill(w().camera_health.last_heard_2, &[("time", &ctx.ago(c.seen, tz))]) } else { String::new() };
        let battery = p.battery.map_or_default(|b| fill(w().camera_health.battery_was, &[("b", &b)]));
        return fill(w().camera_health.camera_offline_status, &[("state", &state), ("last_heard", &seen), ("battery", &battery)]);
    }
    let mut parts = vec![];
    parts.extend(p.battery.map(|b| fill(if p.charging == Some(true) { w().camera_health.battery_charging } else { w().camera_health.battery }, &[("b", &b)])));
    parts.extend(p.hot.then(|| w().camera_trouble.hot.to_string()));
    parts.extend(p.saver.then(|| w().camera_health.saving_power.to_string()));
    if parts.is_empty() { w().health.connected.into() } else { fill(w().health.connected_2, &[("value", &parts.join(w().shared.list_separator))]) }
}

/// "Moved 1 min ago · picture just now"
fn camera_activity(ctx: Ctx, c: &domain::CameraHealth, tz: &str) -> String {
    let when = |t: Option<domain::Ms>| t.filter(|&t| t > 0).map(|t| ctx.ago(t, tz));
    let moved = when(c.last_recording).map_or_else(|| w().camera_health.no_movement_yet.to_string(), |a| fill(w().camera_health.moved, &[("a", &a)]));
    let picture = when(c.last_still).map_or_else(|| w().camera_health.no_picture_yet.to_string(), |a| fill(w().camera_health.picture, &[("a", &a)]));
    fill(w().camera_health.camera_activity, &[("moved", &moved), ("picture", &picture)])
}

/// "173.6 GB free of 929.5 GB", and "Keeps 92.9 GB free. Video since Sun 13 Dec."
pub(super) fn space(d: &Disk, tz: &str) -> (String, String) {
    let floor = gb(d.floor);
    let more = d.oldest_video.map_or_else(|| fill(w().health.disk_retention, &[("floor", &floor)]), |t| fill(w().health.disk_retention_oldest, &[("floor", &floor), ("date", &short_day(t, tz))]));
    (fill(w().health.free_of, &[("size", &gb(d.free)), ("size2", &gb(d.total))]), more)
}

/// What needs a look now (nothing is kept once it's solved), and the sheet that lists it.
#[derive(Clone, Copy)]
pub(super) struct Checks {
    home: HomeCtx,
    pub list: Memo<Vec<Problem>>,
    sheet: Layer,
}

impl Checks {
    pub(super) fn new(ctx: Ctx, home: HomeCtx) -> Self {
        let list = Memo::new(move |_| if ctx.connected.get() { home.health.with(|h| h.as_ref().map_or_default(|h| problems(ctx, home, h, &home.tz()))) } else { vec![] });
        Self { home, list, sheet: Layer::new() }
    }

    fn show(self, ctx: Ctx) {
        self.sheet.open();
        self.home.load_health(ctx);
    }
}

/// The sentence under the home's name: is everything all right? It opens Things to check. When all is
/// fine, beside it, when something last moved: that opens the video.
#[component]
pub(super) fn Sentence(
    n: Checks,
    /// the home's name before it, with several
    named: Signal<bool>,
    /// today's videos, and what opens one
    #[prop(optional)]
    last: Option<(DayVideos, Callback<super::day::Vid>)>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let what = Memo::new(move |_| n.list.with(|l| sentence(ctx, n.home, l)));
    let moved = Memo::new(move |_| {
        let (day, _) = last?;
        (what.with(|w| w.0 == "ok") && day.state.get() == super::day::Load::Ready).then(|| day.all.with(|v| v.first().cloned())).flatten()
    });
    view! {
        <div class="status-row" class:hidden-all=move || what.with(|w| w.0 == "none")>
            <button type="button" class=move || format!("bare status {}", what.with(|w| w.0)) aria-haspopup="dialog" on:click=move |_| n.show(ctx)>
                <span class="ico">{move || sign(what.with(|w| w.0))}</span>
                <span class="t">
                    <Show when=move || named.get()><b translate="no">{move || n.home.info.with(|s| s.name.clone())}": "</b></Show>
                    <b>{move || what.with(|w| w.1.clone())}</b>
                    {move || what.with(|w| (!w.2.is_empty()).then(|| view! { <span>" · "{w.2.clone()}</span> }))}
                </span>
                <span class="go">{icon::next()}</span>
            </button>
            {move || moved.get().map(|v| {
                let open = last.map(|l| l.1);
                let words = fill(w().camera_health.last_movement, &[("value", &v.time)]);
                view! { <button type="button" class="quiet moved" on:click=move |_| { if let Some(f) = open { f.run(v.clone()); } }>{words}</button> }
            })}
        </div>
    }
}

/// What the sentence opens: each thing to check and what to do; then the technical details. A sheet
/// from the right, over the page: the browser's own modal dialog, which keeps the focus in it and
/// gives it back.
#[component]
pub(super) fn ChecksSheet(n: Checks, open_camera: Callback<String>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = n.home;
    let more = RwSignal::new(false);
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    Effect::new(move |_| {
        let open = n.sheet.is_open();
        let Some(d) = dialog.get() else { return };
        if open && !d.open() {
            let _ = d.show_modal();
        } else if !open && d.open() {
            d.close();
        }
    });
    // on the page beside it: the dialog itself, not something in it
    let beside = move |e: leptos::ev::MouseEvent| {
        if e.target().and_then(|t| t.dyn_into::<web_sys::HtmlDialogElement>().ok()).is_some() {
            n.sheet.close();
        }
    };
    let title_id = StoredValue::new(format!("checks-{}", home.info.with_untracked(|s| s.id.clone())));
    // how current the list is, when that isn't simply "checked just now": (sign, headline, line, "Try now")
    let state = move || -> Option<(&'static str, &'static str, String, bool)> {
        if !ctx.connected.get() {
            let headline = if ctx.starting.get() { w().health.checking } else { w().health.not_known_right_now };
            return Some(("unknown", headline, fill(w().health.last_checked_2, &[("time", &since(ctx.listed_at.get(), &home.tz()))]), false));
        }
        if home.health.with(Option::is_none) {
            return Some(if home.check_failed.get() {
                ("unknown", w().health.couldnt_check, w().health.the_cameras_may_still_work.into(), true)
            } else {
                ("unknown", w().health.checking, String::new(), false)
            });
        }
        n.list.with(Vec::is_empty).then(|| ("ok", w().health.nothing_to_check, String::new(), false))
    };
    let state = Memo::new(move |_| state());
    // a camera that waits: the owner is asked on the page; here anyone reads what it waits for
    let waiting = move || home.info.with(|s| s.cameras.iter().filter(|c| c.pending).map(|c| c.name.clone()).collect::<Vec<_>>());
    let lead = move |l: Lead| match l {
        Lead::Camera(id) => {
            let name = home.info.with_untracked(|s| s.cameras.iter().find(|c| c.id == id).map(|c| c.name.clone()))?;
            Some(view! { <button type="button" class="quiet" on:click=move |_| { n.sheet.close(); let id = id.clone(); set_timeout(move || open_camera.run(id.clone()), std::time::Duration::from_millis(60)); }>{fill(w().health.open, &[("name", &name)])}</button> }.into_any())
        }
        Lead::Kept if ctx.owner.get() => Some(view! { <a class="button quiet" href=format!("{}#kept", util::settings_url())>{w().health.how_long_videos_are_kept}</a> }.into_any()),
        Lead::Kept => Some(view! { <p class="hint">{w().health.the_owner_can_change_this}</p> }.into_any()),
        Lead::Nowhere => None,
    };
    let problem = move |p: Problem| {
        view! {
            <li class=if p.broken { "problem bad" } else { "problem todo" }>
                <span class="ico">{sign(if p.broken { "bad" } else { "todo" })}</span>
                <div>
                    <h3>{p.headline}</h3>
                    {(!p.detail.is_empty()).then(|| view! { <p>{p.detail}</p> })}
                    {(!p.todo.is_empty()).then(|| view! { <p>{p.todo}</p> })}
                    {lead(p.lead)}
                </div>
            </li>
        }
    };
    view! {
        <dialog class="side" node_ref=dialog aria-labelledby=title_id.get_value() on:click=beside on:cancel=move |e: web_sys::Event| { e.prevent_default(); n.sheet.close(); }>
            <Show when=move || n.sheet.is_open()>
            <div class="side-body">
                <div class="head">
                    <h2 id=title_id.get_value()>{w().health.things_to_check}</h2>
                    <button type="button" class="bare square" title=w().shared.close aria-label=w().shared.close on:click=move |_| n.sheet.close()>{icon::close()}</button>
                </div>
                <Show when=move || ctx.homes.with(|v| v.len() > 1)><p class="hint" translate="no">{move || home.info.with(|s| s.name.clone())}</p></Show>
                <ul class="problems">
                    {move || state.get().map(|(kind, headline, line, again): (&'static str, &'static str, String, bool)| view! {
                        <li class=format!("problem {kind}")>
                            <span class="ico">{sign(kind)}</span>
                            <div>
                                <h3>{headline}</h3>
                                {(!line.is_empty()).then(|| view! { <p>{line}</p> })}
                                {again.then(|| view! { <button type="button" class="quiet" on:click=move |_| home.load_health(ctx)>{w().health.try_now}</button> })}
                            </div>
                        </li>
                    })}
                    {move || n.list.get().into_iter().map(problem).collect_view()}
                    {move || (!ctx.owner.get()).then(|| waiting().into_iter().map(|name| view! { <li class="problem"><span class="ico">{sign("unknown")}</span><div><h3>{fill(w().camera_health.waits_for_the_owner_2, &[("w", &name)])}</h3></div></li> }).collect_view())}
                </ul>
                <Show when=move || home.health.with(Option::is_some)>
                    <button type="button" class="quiet" aria-expanded=move || more.get().to_string() on:click=move |_| more.update(|m| *m = !*m)>
                        {move || if more.get() { w().health.technical_details } else { w().health.technical_details_2 }}
                    </button>
                    <Show when=move || more.get()>
                        {move || home.health.get().map(|h| view! { <MoreDetails home=home h=h tz=home.tz() /> })}
                    </Show>
                </Show>
            </div>
            </Show>
        </dialog>
    }
}

/// The plumbing, in plain words: how this page watches, the home computer (if linked/LAN), the
/// link to the server, space, addresses at home, and each camera.
#[component]
#[allow(clippy::needless_pass_by_value, reason = "Leptos props are owned")]
fn MoreDetails(home: HomeCtx, h: Health, tz: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let cloud_only = home.is_cloud_only(ctx);
    let hybrid_online = home.hybrid_offline_cloud_cameras(ctx);
    let computer_up = h.computer_online && hybrid_online == 0;
    let (home_space, home_keeps) = space(&h.disk, &tz);
    let at = h.at;
    view! {
        <div class="more">
            {(!cloud_only && !computer_up).then(|| {
                let tz = tz.clone();
                view! { <p class="hint strong">{move || fill(w().health.from_the_homes_last_report, &[("time", &hm(at, &tz)), ("time2", &ctx.ago(at, &tz))])}</p> }
            })}
            <dl class="facts">
                <dt>{w().health.connection}</dt>
                <dd>{move || if ctx.lan.get() { w().health.watching_on_the_home_wi } else { w().health.watching_over_the_internet }}</dd>
                {(!cloud_only).then(|| {
                    let tz_pc = tz.clone();
                    let home_space = home_space.clone();
                    let home_keeps = home_keeps.clone();
                    view! {
                        <dt>{w().health.home_computer}</dt>
                        <dd>{move || if computer_up && h.computer_started > 0 {
                            fill(w().health.running_started, &[("time", &ctx.ago(h.computer_started, &tz_pc))])
                        } else if computer_up {
                            w().health.running.into()
                        } else {
                            fill(w().camera_health.offline_last_heard, &[("time", &ctx.ago(h.at, &tz_pc))])
                        }}</dd>
                        <dt>{w().health.copies_to_the_cloud}</dt>
                        <dd>{match h.cloud_linked {
                            Some(true) if h.unsent > 500 => w().camera_health.still_sending_older_videos,
                            Some(true) => w().health.up_to_date,
                            Some(false) => w().health.the_home_computer_cant_reach,
                            None => w().health.none_videos_stay_at_home,
                        }}</dd>
                        <dt>{w().health.space_at_home}</dt>
                        <dd>{home_space}<span class="hint block">{home_keeps}</span></dd>
                    }
                })}
                {(!cloud_only && !h.lan.is_empty()).then(|| view! {
                    <dt>{w().health.address_on_the_home_wi}</dt>
                    <dd>{h.lan.iter().map(|u| view! { <a class="block" href=u.clone()>{u.clone()}</a> }).collect_view()}</dd>
                })}
            </dl>
            <h3>{w().shared.cameras}</h3>
            <ul class="camera-rows">
                {h.cameras.iter().map(|c| {
                    let (c, tz) = (c.clone(), tz.clone());
                    view! {
                        <li>
                            <p class="name">{c.name.clone()}</p>
                            <p>{let (c, tz) = (c.clone(), tz.clone()); move || camera_now(ctx, &c, &tz)}</p>
                            {(!c.pending).then(|| view! { <p class="hint">{move || camera_activity(ctx, &c, &tz)}</p> })}
                        </li>
                    }
                }).collect_view()}
            </ul>
        </div>
    }
}
