//! How the home is doing: one sentence under its name, and what it opens, Things to check
//! (docs/design/01-home.md).

use leptos::prelude::*;
use proto::{Disk, Health};
use wasm_bindgen::JsCast;

use super::day::DayVideos;
use super::parts::{and, since};
use super::time::{gb, hm, short_day};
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
    pub detail: String,
    pub todo: String,
    pub lead: Lead,
}

/// When the account's saved videos go, once its plan ended: "14 Jan".
pub(super) fn plan_ended(ctx: Ctx) -> Option<String> {
    let since = ctx.account.with(|a| a.is_read_only().then_some(a.read_only_since)).filter(|_| !ctx.lan.get())?;
    let tz = ctx.sites.with(|v| v.first().map(|s| s.tz.clone())).unwrap_or_else(util::browser_tz);
    // "Thu 14 Jan" without its weekday
    Some(since.map_or_else(|| "30 days after it ended".into(), |s| short_day((s.saturating_add(READ_ONLY_GRACE_SECS) as i64) * 1000, &tz).split_once(' ').map_or_default(|(_, d)| d.to_string())))
}

/// The first of next month, when viewing starts anew: "1 Jan".
pub(super) fn next_month(ctx: Ctx) -> String {
    let c = super::time::clock(ctx.now.get(), "");
    let m = if c[1] == 12 { 1 } else { c[1] + 1 };
    let mid = proto::days_from_civil(if c[1] == 12 { c[0] + 1 } else { c[0] }, m, 1) * super::time::DAY + super::time::DAY / 2;
    short_day(mid, "UTC").split_once(' ').map_or_default(|(_, d)| d.to_string())
}

/// The home computer isn't there, seen from outside: since when, and how many of the home's cameras
/// record straight to the cloud and still work. None while it answers, or in a home without one.
pub(super) fn computer_offline(ctx: Ctx, home: HomeCtx) -> Option<(i64, usize)> {
    if ctx.lan.get() || !ctx.connected.get() || home.is_hosted_only(ctx) {
        return None;
    }
    // a home made on the web says so only in the list of homes
    let gone = home.meta(ctx).is_some_and(|m| m.has_agent && !m.agent_connected);
    (gone || home.offline()).then(|| (home.health.with(|h| h.as_ref().map_or(0, |h| h.at)), home.meta(ctx).map_or(0, |m| m.direct_cameras_online)))
}

/// What needs a look, the worst first; empty when nothing does. While the home computer is offline its
/// cameras being offline follows from it and isn't listed.
#[allow(clippy::too_many_lines, reason = "one closed list of problems, in order")]
pub(super) fn problems(ctx: Ctx, home: HomeCtx, h: &Health, tz: &str) -> Vec<Problem> {
    let mut v: Vec<Problem> = vec![];
    let add = |v: &mut Vec<Problem>, broken: bool, headline: String, detail: String, todo: &str, lead: Lead| v.push(Problem { broken, headline, detail, todo: todo.into(), lead });
    let hosted_only = home.is_hosted_only(ctx);
    let ended = plan_ended(ctx);
    if let Some(until) = &ended {
        let (what, more) = if util::in_app() {
            ("This account is paused", "Its cameras don't record, and there is no live video. Videos on a home computer stay.")
        } else {
            ("Your plan ended", "Cameras don't record to the cloud, and there is no live video. Videos on a home computer stay.")
        };
        add(&mut v, false, format!("{what}. Videos in the cloud stay until {until}"), more.into(), "", Lead::Nowhere);
    }
    let gone = computer_offline(ctx, home);
    if let Some((at, others)) = gone {
        let at = if at > 0 { format!(" since {}", since(at, tz)) } else { String::new() };
        let more = match others {
            0 => "Phones and laptops go on recording by themselves and send their videos later.".into(),
            1 => "1 camera records straight to the cloud and still works.".into(),
            n => format!("{n} cameras record straight to the cloud and still work."),
        };
        add(&mut v, true, format!("The home computer has been offline{at}"), more, "Check that it's on and has internet.", Lead::Nowhere);
    }
    if home.site.with(|s| !s.keep.places.camera && !s.keep.places.home && !s.keep.places.server) {
        add(&mut v, true, "No video is being kept".into(), String::new(), "Choose where to keep it.", Lead::Kept);
    }
    // cameras: offline ones, then those that send no picture, then those about to stop
    let up = ended.is_none() && gone.is_none();
    let settings = |id: &str| home.site.with(|s| s.cameras.iter().find(|c| c.id == id).map(|c| (c.settings.between, ctx.joined.with(|j| j.contains(id)))));
    let cameras: Vec<_> = h.cameras.iter().filter(|c| !c.pending && !c.retired).collect();
    for c in cameras.iter().filter(|c| up && !c.online) {
        if settings(&c.id).is_some_and(|s| s.1) {
            continue;
        }
        let lead = Lead::Camera(c.id.clone());
        if c.seen <= 0 {
            add(&mut v, true, format!("{} hasn't connected yet", c.name), String::new(), "Check that it's on and on the Wi-Fi, with the camera started.", lead);
            continue;
        }
        let (detail, todo) = offline_words(c);
        add(&mut v, true, format!("{} has been offline since {}", c.name, since(c.seen, tz)), detail, &todo, lead);
    }
    for c in cameras.iter().filter(|c| c.online) {
        let every = settings(&c.id).and_then(|s| if let proto::Between::Pictures { every_s } = s.0 { Some(i64::from(every_s)) } else { None });
        // while it records a video it takes no pictures: one that began after the last may go on
        let newest = c.last_still.max(c.last_period);
        let long = if c.last_period > c.last_still { 3_600_000 } else { 600_000 };
        if let (Some(every), Some(at)) = (every, newest.filter(|t| *t > 0))
            && h.at - at > (every * 5_000).max(long)
            // one that just came back has old pictures: this page has seen it connected long enough to know
            && ctx.there.with_value(|t| t.get(&c.id).is_some_and(|since| util::now_ms() - since > (every * 3_000).max(180_000)))
            && up
        {
            add(
                &mut v,
                false,
                format!("No picture from {} since {}", c.name, since(at, tz)),
                "It's connected, but sends none.".into(),
                "Check that nothing else uses its camera.",
                Lead::Camera(c.id.clone()),
            );
        }
    }
    if ctx.quota_hit.get() {
        add(
            &mut v,
            false,
            format!("This month's viewing is used up. Pictures and videos are back on {}", next_month(ctx)),
            "The cameras go on recording. On the home Wi-Fi there's no limit.".into(),
            "",
            Lead::Nowhere,
        );
    }
    for c in cameras.iter().filter(|c| c.online) {
        let p = c.power.unwrap_or_default();
        if p.low() {
            add(
                &mut v,
                false,
                format!("{} has {}% battery and isn't plugged in", c.name, p.battery.unwrap_or(0)),
                "It stops recording when the battery runs out.".into(),
                "Plug it in.",
                Lead::Camera(c.id.clone()),
            );
        } else if p.hot {
            add(&mut v, false, format!("{} is hot", c.name), "It records at lower quality to cool down.".into(), "Move it out of the sun or away from heat.", Lead::Camera(c.id.clone()));
        }
    }
    if ctx.no_owner.get() {
        add(&mut v, false, "Anyone on this Wi-Fi can add a camera".into(), "This home has no owner password.".into(), "Set it on the home computer, at http://localhost:8766.", Lead::Nowhere);
    }
    // with several computers: one that is off, while the home goes on
    for c in h.computers.iter().filter(|c| h.agent_online && c.code.is_none() && !c.online) {
        let at = format!("{}.", ago_or_never(ctx, c.seen, tz));
        if c.main {
            let who = h.computers.iter().find(|c| c.in_charge).map_or_else(|| "Another one".to_string(), |c| c.name.clone());
            add(&mut v, false, format!("The main computer, {}, is offline", c.name), format!("{at} {who} took over."), "Turn it on again: it catches up and goes on by itself.", Lead::Nowhere);
        } else {
            add(
                &mut v,
                false,
                format!("The spare computer, {}, is offline", c.name),
                format!("{at} Without it, nothing takes over if the main one stops."),
                "Check that it's on and on the home Wi-Fi.",
                Lead::Nowhere,
            );
        }
    }
    if !hosted_only && gone.is_none() {
        let d = &h.disk;
        if d.total > 0 && d.free < d.floor + d.total / 20 {
            let (what, more) = if d.free < d.floor {
                ("The home computer is full", "The oldest video is deleted to make room.".to_string())
            } else {
                ("The home computer is almost full", format!("{} left. When it's full, the oldest video goes first.", gb(d.free)))
            };
            add(&mut v, false, what.into(), more, "Keep videos for fewer days, or free some space there.", Lead::Kept);
        }
        if h.server_linked == Some(false) {
            add(&mut v, false, "The home computer can't reach the cloud".into(), "Videos wait at home and are sent when it can.".into(), "Check the home's internet.", Lead::Nowhere);
        } else if h.unsent > 500 {
            add(&mut v, false, "Still sending older videos to the cloud".into(), "As fast as the home's internet allows.".into(), "", Lead::Nowhere);
        }
    }
    // broken before to do, each in the order above; an ended plan explains the rest
    v.sort_by_key(|p| (ended.is_none() && !p.broken, false));
    v
}

/// Why a camera may be offline, and what to do: (detail, what to do).
pub(super) fn offline_words(c: &proto::CameraHealth) -> (String, String) {
    let p = c.power.unwrap_or_default();
    match p.battery {
        Some(b) if b <= 20 && p.charging != Some(true) => (format!("Its battery was at {b}% and it wasn't plugged in: it probably ran out."), "Plug it in and start the camera again.".into()),
        _ => ("A phone or laptop goes on recording by itself and sends the videos later.".into(), "Check that it's on, plugged in and on the Wi-Fi, with the camera started.".into()),
    }
}

/// How the home is, in a sentence: its icon's kind ("bad", "todo", "ok", "unknown"), the words, and more
/// after them.
fn sentence(ctx: Ctx, home: HomeCtx, list: &[Problem]) -> (&'static str, String, String) {
    if ctx.starting.get() || (ctx.connected.get() && (!ctx.fresh.get() || (home.health.with(Option::is_none) && !home.check_failed.get()))) {
        return ("unknown", "Checking…".into(), String::new());
    }
    if !ctx.connected.get() || home.health.with(Option::is_none) {
        return ("unknown", "Not known right now".into(), format!("last checked {}", since(ctx.listed_at.get(), &home.tz())));
    }
    if let Some(first) = list.first() {
        // several offline: one sentence for them
        let off: Vec<String> = list
            .iter()
            .filter(|p| p.broken && matches!(p.lead, Lead::Camera(_)))
            .filter_map(|p| if let Lead::Camera(id) = &p.lead { home.site.with(|s| s.cameras.iter().find(|c| c.id == *id).map(|c| c.name.clone())) } else { None })
            .collect();
        let kind = if first.broken { "bad" } else { "todo" };
        let (what, said) = match off.len() {
            2 if first.broken && matches!(first.lead, Lead::Camera(_)) => (format!("{} are offline", and(&off)), 2),
            n @ 3.. if first.broken && matches!(first.lead, Lead::Camera(_)) => (format!("{n} cameras are offline"), n),
            // shorter than on the sheet: it stands on one line
            _ => (first.headline.replace(" has been offline since", " offline since"), 1),
        };
        let more = list.len() - said;
        return (kind, what, if more > 0 { format!("and {more} more") } else { String::new() });
    }
    let names: Vec<String> = home.site.with(|s| s.cameras.iter().filter(|c| !c.pending && !c.settings.retired).map(|c| c.name.clone()).collect());
    // at home, cameras that record straight to the cloud aren't seen
    let all = if ctx.lan.get() && home.site.with(|s| s.server) { "" } else { "All " };
    let words = match names.as_slice() {
        [] => String::new(),
        [one] => format!("{one} is on"),
        [a, b] => format!("{a} and {b} are on"),
        v => format!("{all}{} cameras are on", v.len()),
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
    if seen > 0 { format!("Last heard {}", ctx.ago(seen, tz)) } else { "Not heard yet".into() }
}

/// A camera's state in More details: "Online · battery 54%, saving power", "Offline · seen 3 h
/// ago (battery was 100%)".
fn camera_now(ctx: Ctx, c: &proto::CameraHealth, tz: &str) -> String {
    let p = c.power.unwrap_or_default();
    if c.pending {
        return "Waits for the owner".into();
    }
    if !c.online {
        let state = if c.retired { "Put away" } else { "Offline" };
        let seen = if c.seen > 0 { format!(" · last heard {}", ctx.ago(c.seen, tz)) } else { String::new() };
        let battery = p.battery.map_or_default(|b| format!(" (battery was {b}%)"));
        return format!("{state}{seen}{battery}");
    }
    let mut parts = vec![];
    parts.extend(p.battery.map(|b| format!("battery {b}%{}", if p.charging == Some(true) { ", charging" } else { "" })));
    parts.extend(p.hot.then(|| "hot".to_string()));
    parts.extend(p.saver.then(|| "saving power".to_string()));
    if parts.is_empty() { "Connected".into() } else { format!("Connected · {}", parts.join(", ")) }
}

/// "Moved 1 min ago · picture just now"
fn camera_activity(ctx: Ctx, c: &proto::CameraHealth, tz: &str) -> String {
    let when = |t: Option<proto::Ms>| t.filter(|&t| t > 0).map(|t| ctx.ago(t, tz));
    let moved = when(c.last_period).map_or_else(|| "No movement yet".to_string(), |a| format!("Moved {a}"));
    let picture = when(c.last_still).map_or_else(|| "no picture yet".to_string(), |a| format!("picture {a}"));
    format!("{moved} · {picture}")
}

/// "173.6 GB free of 929.5 GB", and "Keeps 92.9 GB free. Video since Sun 13 Dec."
pub(super) fn space(d: &Disk, tz: &str) -> (String, String) {
    let since = d.oldest_video.map_or_default(|t| format!(" Videos back to {}.", short_day(t, tz)));
    (format!("{} free of {}", gb(d.free), gb(d.total)), format!("Keeps {} free.{since}", gb(d.floor)))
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
                    <Show when=move || named.get()><b translate="no">{move || n.home.site.with(|s| s.name.clone())}": "</b></Show>
                    <b>{move || what.with(|w| w.1.clone())}</b>
                    {move || what.with(|w| (!w.2.is_empty()).then(|| view! { <span>" · "{w.2.clone()}</span> }))}
                </span>
                <span class="go">{icon::next()}</span>
            </button>
            {move || moved.get().map(|v| {
                let open = last.map(|l| l.1);
                let words = format!("Last movement {}", v.time);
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
    let title_id = StoredValue::new(format!("checks-{}", home.site.with_untracked(|s| s.id.clone())));
    // how current the list is, when that isn't simply "checked just now": (sign, headline, line, "Try now")
    let state = move || -> Option<(&'static str, &'static str, String, bool)> {
        if !ctx.connected.get() {
            let headline = if ctx.starting.get() { "Checking…" } else { "Not known right now" };
            return Some(("unknown", headline, format!("Last checked {}.", since(ctx.listed_at.get(), &home.tz())), false));
        }
        if home.health.with(Option::is_none) {
            return Some(if home.check_failed.get() {
                ("unknown", "Couldn't check", "The cameras may still work. It tries again in a minute.".into(), true)
            } else {
                ("unknown", "Checking…", String::new(), false)
            });
        }
        n.list.with(Vec::is_empty).then(|| ("ok", "Nothing to check", String::new(), false))
    };
    let state = Memo::new(move |_| state());
    // a camera that waits: the owner is asked on the page; here anyone reads what it waits for
    let waiting = move || home.site.with(|s| s.cameras.iter().filter(|c| c.pending).map(|c| c.name.clone()).collect::<Vec<_>>());
    let lead = move |l: Lead| match l {
        Lead::Camera(id) => {
            let name = home.site.with_untracked(|s| s.cameras.iter().find(|c| c.id == id).map(|c| c.name.clone()))?;
            Some(view! { <button type="button" class="quiet" on:click=move |_| { n.sheet.close(); let id = id.clone(); set_timeout(move || open_camera.run(id.clone()), std::time::Duration::from_millis(60)); }>{format!("Open {name}")}</button> }.into_any())
        }
        Lead::Kept if ctx.owner.get() => Some(view! { <a class="button quiet" href=format!("{}#kept", util::settings_url())>"How long videos are kept"</a> }.into_any()),
        Lead::Kept => Some(view! { <p class="hint">"The owner can change this."</p> }.into_any()),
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
                    <h2 id=title_id.get_value()>"Things to check"</h2>
                    <button type="button" class="bare square" title="Close" aria-label="Close" on:click=move |_| n.sheet.close()>{icon::close()}</button>
                </div>
                <Show when=move || ctx.sites.with(|v| v.len() > 1)><p class="hint" translate="no">{move || home.site.with(|s| s.name.clone())}</p></Show>
                <ul class="problems">
                    {move || state.get().map(|(kind, headline, line, again): (&'static str, &'static str, String, bool)| view! {
                        <li class=format!("problem {kind}")>
                            <span class="ico">{sign(kind)}</span>
                            <div>
                                <h3>{headline}</h3>
                                {(!line.is_empty()).then(|| view! { <p>{line}</p> })}
                                {again.then(|| view! { <button type="button" class="quiet" on:click=move |_| home.load_health(ctx)>"Try now"</button> })}
                            </div>
                        </li>
                    })}
                    {move || n.list.get().into_iter().map(problem).collect_view()}
                    {move || (!ctx.owner.get()).then(|| waiting().into_iter().map(|w| view! { <li class="problem"><span class="ico">{sign("unknown")}</span><div><h3>{format!("{w} waits for the owner")}</h3></div></li> }).collect_view())}
                </ul>
                <Show when=move || home.health.with(Option::is_some)>
                    <button type="button" class="quiet" aria-expanded=move || more.get().to_string() on:click=move |_| more.update(|m| *m = !*m)>
                        {move || if more.get() { "Technical details ▴" } else { "Technical details ▾" }}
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
    let hosted_only = home.is_hosted_only(ctx);
    let hybrid_online = home.hybrid_offline_cloud_cams(ctx);
    let agent_up = h.agent_online && hybrid_online == 0;
    let (home_space, home_keeps) = space(&h.disk, &tz);
    let at = h.at;
    view! {
        <div class="more">
            {(!hosted_only && !agent_up).then(|| {
                let tz = tz.clone();
                view! { <p class="hint strong">{move || format!("From the home's last report, {} ({}).", hm(at, &tz), ctx.ago(at, &tz))}</p> }
            })}
            <dl class="facts">
                <dt>"Connection"</dt>
                <dd>{move || if ctx.lan.get() { "Watching on the home Wi-Fi" } else { "Watching over the internet" }}</dd>
                {(!hosted_only).then(|| {
                    let tz_pc = tz.clone();
                    let home_space = home_space.clone();
                    let home_keeps = home_keeps.clone();
                    view! {
                        <dt>"Home computer"</dt>
                        <dd>{move || if agent_up && h.agent_started > 0 {
                            format!("Running, started {}", ctx.ago(h.agent_started, &tz_pc))
                        } else if agent_up {
                            "Running".into()
                        } else {
                            format!("Offline, last heard {}", ctx.ago(h.at, &tz_pc))
                        }}</dd>
                        <dt>"Copies to the cloud"</dt>
                        <dd>{match h.server_linked {
                            Some(true) if h.unsent > 500 => "Still sending older videos",
                            Some(true) => "Up to date",
                            Some(false) => "The home computer can't reach the cloud",
                            None => "None: videos stay at home",
                        }}</dd>
                        <dt>"Space at home"</dt>
                        <dd>{home_space}<span class="hint block">{home_keeps}</span></dd>
                    }
                })}
                {(!hosted_only && !h.lan.is_empty()).then(|| view! {
                    <dt>"Address on the home Wi-Fi"</dt>
                    <dd>{h.lan.iter().map(|u| view! { <a class="block" href=u.clone()>{u.clone()}</a> }).collect_view()}</dd>
                })}
            </dl>
            <h3>"Cameras"</h3>
            <ul class="cam-rows">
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
