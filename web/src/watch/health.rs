//! How the home is doing: the bell beside its name, and the notifications it opens.

use leptos::prelude::*;
use proto::{Disk, Health};
use wasm_bindgen::JsCast;

use super::time::{gb, hm, short_day};
use super::{Ctx, Dot, HomeCtx, history_go, push_url};
use crate::util;

/// Something that needs a look, in words: what, more about it, what to do.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Problem {
    /// the home or a camera is offline: shown in red
    pub danger: bool,
    pub headline: String,
    pub detail: String,
    pub todo: &'static str,
}

fn cloud_cams_phrase(k: usize) -> String {
    if k == 1 { "1 cloud camera".into() } else { format!("{k} cloud cameras") }
}

/// What needs a look; empty when all is well. While the home computer is offline (and not a hybrid
/// home with online cloud cameras), its cameras being offline follows from it and isn't listed.
pub(super) fn problems(ctx: Ctx, home: HomeCtx, h: &Health, tz: &str) -> Vec<Problem> {
    let mut v = vec![];
    let hosted_only = home.is_hosted_only(ctx);
    let hybrid_online = home.hybrid_offline_cloud_cams(ctx);
    let lan = ctx.lan.get();
    let mut add = |danger: bool, headline: String, detail: String, todo: &'static str| v.push(Problem { danger, headline, detail, todo });
    if !hosted_only {
        if hybrid_online > 0 {
            let cams = cloud_cams_phrase(hybrid_online);
            add(
                false,
                "Home computer is offline".into(),
                format!("Last heard {} ({}). {cams} still online.", ctx.ago(h.at, tz), hm(h.at, tz)),
                "Check that the home computer is on and has internet. Cloud cameras keep recording meanwhile.",
            );
        } else if !h.agent_online {
            add(
                true,
                "The home is offline".into(),
                format!("Last heard {} ({}).", ctx.ago(h.at, tz), hm(h.at, tz)),
                "Check that the home computer is on and has internet. Cameras show again when it's back.",
            );
        }
    }
    let disks: [(Option<&Disk>, bool); 2] = if hosted_only { [(None, true), (h.server_disk.as_ref(), false)] } else { [(Some(&h.disk), true), (h.server_disk.as_ref(), false)] };
    for (d, is_home) in disks {
        let Some(d) = d.filter(|d| d.total > 0) else { continue };
        let (title_full, title_almost, todo) = if is_home {
            ("Space at home is full", "Space at home is almost full", "Keep video at home for fewer days in Settings, under Video kept, or free up space on the home computer.")
        } else if lan {
            ("Space on the server is full", "Space on the server is almost full", "Keep video on the server for fewer days in Settings, under Video kept.")
        } else {
            ("Cloud storage is full", "Cloud storage is almost full", "Keep video in the cloud for fewer days in Settings, under Video kept.")
        };
        if d.free < d.floor {
            add(false, title_full.into(), "The oldest video is being deleted to make room.".into(), todo);
        } else if d.free < d.floor + d.total / 20 {
            add(false, title_almost.into(), format!("{} free.", gb(d.free)), todo);
        }
    }
    if !hosted_only && h.agent_online && hybrid_online == 0 && h.server_linked == Some(false) {
        add(false, "The home can't reach the server".into(), "Video waits at home and is sent when the link is back.".into(), "Check the home's internet.");
    }
    if !hosted_only && h.unsent > 500 {
        add(
            false,
            format!("{} videos still to send to the server", h.unsent),
            "The home sends them as fast as its internet allows.".into(),
            "Nothing to do unless this number keeps growing; then check the home's internet.",
        );
    }
    // with several computers: one that is off, while the home goes on
    for c in h.computers.iter().filter(|c| h.agent_online && c.code.is_none() && !c.online) {
        let since = format!("{}.", ago_or_never(ctx, c.seen, tz));
        if c.main {
            let who = h.computers.iter().find(|c| c.in_charge).map_or_else(|| "Another one".to_string(), |c| c.name.clone());
            add(false, format!("The main computer, {}, is off", c.name), format!("{since} {who} took over."), "Turn it on again: it catches up and goes on by itself.");
        } else {
            add(false, format!("The spare computer, {}, is off", c.name), format!("{since} Without it, nothing takes over if the main one stops."), "Check that it's on and on the home Wi-Fi.");
        }
    }
    let home_up = hosted_only || (h.agent_online && hybrid_online == 0);
    // waiting to join, or retired by the owner and gone: nothing to check
    for c in h.cameras.iter().filter(|c| !c.pending && (c.online || !c.retired)) {
        let p = c.power.unwrap_or_default();
        if !c.online && home_up {
            let detail = if c.seen > 0 { format!("Last seen {}.", ctx.ago(c.seen, tz)) } else { "It hasn't connected yet.".into() };
            let battery = p.battery.map_or_default(|b| format!(" Battery was {b}%."));
            add(true, format!("{} is offline", c.name), detail + &battery, "Check that it's on, plugged in, and has the camera page or app open.");
        } else if c.online && p.low() {
            add(false, format!("{}'s battery is low ({}%)", c.name, p.battery.unwrap_or(0)), "It stops recording when the battery runs out.".into(), "Plug it in.");
        } else if c.online && p.hot {
            add(false, format!("{} is hot", c.name), "It records at lower quality to cool down.".into(), "Move it out of the sun or away from heat.");
        }
    }
    v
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
        return "Waiting to join".into();
    }
    if !c.online {
        let state = if c.retired { "Retired" } else { "Offline" };
        let seen = if c.seen > 0 { format!(" · seen {}", ctx.ago(c.seen, tz)) } else { String::new() };
        let battery = p.battery.map_or_default(|b| format!(" (battery was {b}%)"));
        return format!("{state}{seen}{battery}");
    }
    let mut parts = vec![];
    parts.extend(p.battery.map(|b| format!("battery {b}%{}", if p.charging == Some(true) { ", charging" } else { "" })));
    parts.extend(p.hot.then(|| "hot".to_string()));
    parts.extend(p.saver.then(|| "saving power".to_string()));
    if parts.is_empty() { "Online".into() } else { format!("Online · {}", parts.join(", ")) }
}

/// "Moved 1 min ago · picture just now"
fn camera_activity(ctx: Ctx, c: &proto::CameraHealth, tz: &str) -> String {
    let when = |t: Option<proto::Ms>| t.filter(|&t| t > 0).map(|t| ctx.ago(t, tz));
    let moved = when(c.last_period).map_or_else(|| "No movement yet".to_string(), |a| format!("Moved {a}"));
    let picture = when(c.last_still).map_or_else(|| "no picture yet".to_string(), |a| format!("picture {a}"));
    format!("{moved} · {picture}")
}

/// "173.6 GB free of 929.5 GB", and "Keeps 92.9 GB free. Video since Sun 13 Dec."
fn space(d: &Disk, tz: &str) -> (String, String) {
    let since = d.oldest_video.map_or_default(|t| format!(" Video since {}.", short_day(t, tz)));
    (format!("{} free of {}", gb(d.free), gb(d.total)), format!("Keeps {} free.{since}", gb(d.floor)))
}

/// The home's notifications: what needs a look now (nothing is kept once it's solved), and the
/// drawer that lists it, opened by the [`Bell`].
#[derive(Clone, Copy)]
pub(super) struct Notifications {
    home: HomeCtx,
    list: Memo<Vec<Problem>>,
    open: RwSignal<bool>,
}

impl Notifications {
    pub(super) fn new(ctx: Ctx, home: HomeCtx) -> Self {
        let list = Memo::new(move |_| home.health.with(|h| h.as_ref().map_or_default(|h| problems(ctx, home, h, &home.tz()))));
        let open = RwSignal::new(false);
        // the phone's back gesture closes the drawer and stays on the page
        let popped = window_event_listener(leptos::ev::popstate, move |_| open.set(false));
        on_cleanup(move || popped.remove());
        Self { home, list, open }
    }

    fn show(self, ctx: Ctx) {
        push_url(&util::window().location().href().unwrap_or_default());
        self.open.set(true);
        self.home.load_health(ctx);
    }

    /// From the drawer itself: its history entry goes too.
    fn close(self) {
        if self.open.get_untracked() {
            self.open.set(false);
            history_go(-1);
        }
    }
}

/// The bell beside the home's name, with how many things need a look.
#[component]
pub(super) fn Bell(n: Notifications) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    // what was seen before the connection went isn't news
    let count = Memo::new(move |_| if ctx.connected.get() { n.list.with(Vec::len) } else { 0 });
    let label = move || match n.list.with(|l| l.first().map(|p| p.headline.clone())) {
        Some(first) if count.get() > 1 => format!("Notifications: {first} and {} more", count.get() - 1),
        Some(first) if count.get() == 1 => format!("Notifications: {first}"),
        _ => "Notifications".into(),
    };
    view! {
        <button type="button" class="icon-btn bell" title="Notifications" aria-label=label aria-haspopup="dialog" on:click=move |_| n.show(ctx)>
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M6 10a6 6 0 0 1 12 0c0 5 2 6.5 2 6.5H4S6 15 6 10M10 20a2.2 2.2 0 0 0 4 0"></path>
            </svg>
            {move || (count.get() > 0).then(|| view! {
                <span class="count" class:danger=move || n.list.with(|l| l.iter().any(|p| p.danger)) aria-hidden="true">{count}</span>
            })}
        </button>
    }
}

/// What the bell opens: each thing to check and what to do, or that all is well (or not known);
/// then More details. A drawer from the right, over the page: the browser's own modal dialog, which
/// keeps the focus in it and gives it back to the bell.
#[component]
pub(super) fn NotificationDrawer(n: Notifications) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = n.home;
    let more = RwSignal::new(false);
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    Effect::new(move |_| {
        let open = n.open.get();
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
            n.close();
        }
    };
    let title_id = StoredValue::new(format!("notifications-{}", home.site.with_untracked(|s| s.id.clone())));
    // how current the list is, when that isn't simply "checked just now": (dot, headline, line, "Try now")
    let state = move || -> Option<(Dot, &'static str, String, bool)> {
        if !ctx.connected.get() {
            let headline = if ctx.starting.get() { "Checking…" } else { "Not connected" };
            return Some((Dot::Unknown, headline, format!("Showing what we saw {}.", ctx.ago(ctx.listed_at.get(), &home.tz())), false));
        }
        if home.health.with(Option::is_none) {
            return Some(if home.check_failed.get() {
                (Dot::Unknown, "Couldn't check the home", "The cameras may still work. Trying again in a minute.".into(), true)
            } else {
                (Dot::Unknown, "Checking…", String::new(), false)
            });
        }
        n.list.with(Vec::is_empty).then(|| (Dot::Ok, "All good", "Nothing to check.".into(), false))
    };
    let state = Memo::new(move |_| state());
    let checked = move || {
        // with the home offline, "Last heard" says it
        let at = home.health.with(|h| h.as_ref().map(|h| h.at)).filter(|_| ctx.connected.get() && !home.offline())?;
        let ago = if home.checking.get() { "Checking…".to_string() } else { format!("Checked {}.", ctx.ago(at, &home.tz())) };
        Some(if home.check_failed.get() { format!("{ago} The last check failed.") } else { ago })
    };
    let problem = |p: Problem| {
        view! {
            <li class="problem">
                <i class=if p.danger { Dot::Danger.class() } else { Dot::Warn.class() } aria-hidden="true"></i>
                <div>
                    <p class="h" class:danger=p.danger>{p.headline}</p>
                    <p class="d">{p.detail}</p>
                    <p class="t">{p.todo}</p>
                </div>
            </li>
        }
    };
    view! {
        <dialog class="side" node_ref=dialog aria-labelledby=title_id.get_value() on:click=beside on:cancel=move |e: web_sys::Event| { e.prevent_default(); n.close(); } on:close=move |_| n.close()>
            <Show when=move || n.open.get()>
            <div class="side-body">
                <div class="head">
                    <h2 id=title_id.get_value()>"Notifications"</h2>
                    <button type="button" class="icon-btn" title="Close" aria-label="Close" on:click=move |_| n.close()>
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"></path></svg>
                    </button>
                </div>
                <p class="hint">{move || ctx.sites.with(|v| v.len() > 1).then(|| format!("{}. ", home.site.with(|s| s.name.clone())))}{checked}</p>
                {move || state.get().map(|(dot, headline, line, again)| view! {
                    <div class="problem">
                        <i class=dot.class() aria-hidden="true"></i>
                        <div>
                            <p class="h">{headline}</p>
                            <p class="t">{line}</p>
                            {again.then(|| view! { <button type="button" class="quiet fold-btn" on:click=move |_| home.load_health(ctx)>"Try now"</button> })}
                        </div>
                    </div>
                })}
                <Show when=move || !n.list.with(Vec::is_empty)>
                    <ul class="problems">{move || n.list.get().into_iter().map(problem).collect_view()}</ul>
                </Show>
                <Show when=move || home.health.with(Option::is_some)>
                    <button type="button" class="quiet fold-btn" aria-expanded=move || more.get().to_string() on:click=move |_| more.update(|m| *m = !*m)>
                        {move || if more.get() { "More details ▴" } else { "More details ▾" }}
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
    let storage_label = if ctx.lan.get_untracked() { "Space on the server" } else { "Cloud storage" };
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
                        <dt>"Server link"</dt>
                        <dd>{match h.server_linked {
                            Some(true) if h.unsent > 0 => format!("Linked, {} videos to send", h.unsent),
                            Some(true) => "Linked, everything sent".into(),
                            Some(false) => format!("Not linked, {} videos waiting", h.unsent),
                            None => "None: this home has no server".into(),
                        }}</dd>
                        <dt>"Space at home"</dt>
                        <dd>{home_space}<span class="hint block">{home_keeps}</span></dd>
                    }
                })}
                {h.server_disk.as_ref().map(|d| {
                    let (a, b) = space(d, &tz);
                    view! { <dt>{storage_label}</dt><dd>{a}<span class="hint block">{b}</span></dd> }
                })}
                {(!hosted_only && !h.lan.is_empty()).then(|| view! {
                    <dt>"Open at home"</dt>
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
