//! How the home is doing: the status card and its details.

use leptos::prelude::*;
use proto::{Disk, Health};

use super::time::{gb, hm, short_day};
use super::{Ctx, Dot, HomeCtx};

/// Something that needs a look, in words: what, more about it, what to do, and the short form
/// for the status card's second line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Problem {
    /// the home computer is offline (the one problem in the danger color)
    pub home_offline: bool,
    pub headline: String,
    pub detail: String,
    pub todo: &'static str,
    pub short: String,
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
    let mut add = |headline: String, detail: String, todo: &'static str, short: String| v.push(Problem { home_offline: false, headline, detail, todo, short });
    if !hosted_only {
        if hybrid_online > 0 {
            let cams = cloud_cams_phrase(hybrid_online);
            add(
                "Home computer is offline".into(),
                format!("Last heard {} ({}). {cams} still online.", ctx.ago(h.at, tz), hm(h.at, tz)),
                "Check that the home computer is on and has internet. Cloud cameras keep recording meanwhile.",
                format!("{cams} still online · last heard {}", ctx.ago(h.at, tz)),
            );
        } else if !h.agent_online {
            add(
                "The home is offline".into(),
                format!("Last heard {} ({}).", ctx.ago(h.at, tz), hm(h.at, tz)),
                "Check that the home computer is on and has internet. Cameras show again when it's back.",
                String::new(),
            );
        }
    }
    let disks: [(Option<&Disk>, bool); 2] = if hosted_only { [(None, true), (h.server_disk.as_ref(), false)] } else { [(Some(&h.disk), true), (h.server_disk.as_ref(), false)] };
    for (d, is_home) in disks {
        let Some(d) = d.filter(|d| d.total > 0) else { continue };
        let (title_full, title_almost, todo) = if is_home {
            ("Space at home is full", "Space at home is almost full", "Keep video at home for fewer days in Video kept, or free up space on the home computer.")
        } else if lan {
            ("Space on the server is full", "Space on the server is almost full", "Keep video on the server for fewer days in Video kept.")
        } else {
            ("Cloud storage is full", "Cloud storage is almost full", "Keep video in the cloud for fewer days in Video kept.")
        };
        if d.free < d.floor {
            add(title_full.into(), "The oldest video is being deleted to make room.".into(), todo, "Deleting the oldest video".into());
        } else if d.free < d.floor + d.total / 20 {
            add(title_almost.into(), format!("{} free.", gb(d.free)), todo, format!("{} free", gb(d.free)));
        }
    }
    if !hosted_only && h.agent_online && hybrid_online == 0 && h.server_linked == Some(false) {
        add("The home can't reach the server".into(), "Video waits at home and is sent when the link is back.".into(), "Check the home's internet.", "Video waits at home".into());
    }
    if !hosted_only && h.unsent > 500 {
        add(
            format!("{} videos still to send to the server", h.unsent),
            "The home sends them as fast as its internet allows.".into(),
            "Nothing to do unless this number keeps growing; then check the home's internet.",
            "Sending".into(),
        );
    }
    let home_up = hosted_only || (h.agent_online && hybrid_online == 0);
    // waiting to join, or retired by the owner and gone: nothing to check
    for c in h.cameras.iter().filter(|c| !c.pending && (c.online || !c.retired)) {
        let p = c.power.unwrap_or_default();
        if !c.online && home_up {
            let (detail, short) = if c.seen > 0 {
                let ago = ctx.ago(c.seen, tz);
                (format!("Last seen {ago}."), format!("Seen {ago}"))
            } else {
                ("It hasn't connected yet.".into(), "Not seen yet".into())
            };
            let battery = p.battery.map_or_default(|b| format!(" Battery was {b}%."));
            add(format!("{} is offline", c.name), detail + &battery, "Check that it's on, plugged in, and has the camera page or app open.", short);
        } else if c.online && p.low() {
            add(format!("{}'s battery is low ({}%)", c.name, p.battery.unwrap_or(0)), "It stops recording when the battery runs out.".into(), "Plug it in.", "Plug it in".into());
        } else if c.online && p.hot {
            add(format!("{} is hot", c.name), "It records at lower quality to cool down.".into(), "Move it out of the sun or away from heat.", "Recording at lower quality".into());
        }
    }
    if let Some(p) = v.first_mut().filter(|_| !hosted_only && hybrid_online == 0 && !h.agent_online) {
        p.home_offline = true;
    }
    v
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

/// The home's status in one line and a sentence (opens to the details). The first matching
/// rule wins: not connected, not known yet, couldn't check, home offline, problems, all good.
#[component]
pub(super) fn StatusCard(home: HomeCtx, several: Memo<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let open = RwSignal::new(false);
    let more = RwSignal::new(false);
    // the cameras that should be online, and those that are (from the list)
    let counts = move || {
        home.site.with(|s| {
            let live: Vec<_> = s.cameras.iter().filter(|c| !c.pending && !c.settings.retired).collect();
            (live.iter().filter(|c| c.online).count(), live.len(), s.cameras.iter().filter(|c| c.pending).count())
        })
    };
    let online_line = move || match counts() {
        (_, 0, 0) => "No cameras yet".to_string(),
        (_, 0, 1) => "1 camera waiting to join".into(),
        (_, 0, w) => format!("{w} cameras waiting to join"),
        (1, 1, _) => "1 camera online".into(),
        (k, n, _) if k == n => format!("{n} cameras online"),
        (k, n, _) => format!("{k} of {n} cameras online"),
    };
    let checked = move |h: &Health| {
        let mut s = if home.checking.get() { "checking…".to_string() } else { format!("checked {}", ctx.ago(h.at, &home.tz())) };
        if home.check_failed.get() {
            s.push_str(" · last check failed");
        }
        s
    };
    // (dot, headline, second line, the headline in the danger color, "Try now")
    let summary = move || -> (Dot, String, String, bool, bool) {
        if !ctx.connected.get() {
            let headline = if ctx.starting.get() { "Checking…" } else { "Not connected" };
            return (Dot::Unknown, headline.into(), format!("Showing what we saw {}.", ctx.ago(ctx.listed_at.get(), &home.tz())), false, false);
        }
        let Some(h) = home.health.get() else {
            return if home.check_failed.get() {
                (Dot::Unknown, "Couldn't check the home".into(), "Cameras below may still work. Trying again in a minute.".into(), false, true)
            } else {
                let line = if counts().1 == 0 { String::new() } else { online_line() };
                (Dot::Unknown, "Checking…".into(), line, false, false)
            };
        };
        let tz = home.tz();
        let hosted_only = home.is_hosted_only(ctx);
        let hybrid_online = home.hybrid_offline_cloud_cams(ctx);
        if !hosted_only && hybrid_online > 0 {
            return (Dot::Warn, "Home computer is offline".into(), format!("{} still online · last heard {}", cloud_cams_phrase(hybrid_online), ctx.ago(h.at, &tz)), false, false);
        }
        let list = problems(ctx, home, &h, &tz);
        match list.as_slice() {
            _ if !hosted_only && !h.agent_online => (Dot::Danger, "The home is offline".into(), format!("Last heard {} · cameras show again when it's back", ctx.ago(h.at, &tz)), true, false),
            [] => (Dot::Ok, "All good".into(), format!("{} · {}", online_line(), checked(&h)), false, false),
            [p] => (Dot::Warn, p.headline.clone(), format!("{} · {}", p.short, checked(&h)), false, false),
            [p, rest @ ..] => (Dot::Warn, format!("{} things to check", rest.len() + 1), format!("{} and {} more · {}", p.headline, rest.len(), checked(&h)), false, false),
        }
    };
    let summary = Memo::new(move |_| summary());
    let toggle = move |_| {
        open.update(|o| *o = !*o);
        if open.get_untracked() {
            home.load_health(ctx);
        }
    };
    let details_id = move || format!("status-{}", home.site.with(|s| s.id.clone()));
    view! {
        <Show when=move || !several.get()>
            <h2 class="sr">"Home status"</h2>
        </Show>
        <div class="status-card">
            <button class="bare fold-head" aria-expanded=move || open.get().to_string() aria-controls=details_id on:click=toggle>
                <i class=move || summary.with(|s| s.0.class()) aria-hidden="true"></i>
                <span class="text">
                    <span class="headline" class:danger=move || summary.with(|s| s.3)>{move || summary.with(|s| s.1.clone())}</span>
                    <span class="sub">{move || summary.with(|s| s.2.clone())}</span>
                </span>
                <span class="fold-hint">{move || if open.get() { "Hide ▴" } else { "Details ▾" }}</span>
            </button>
            <Show when=move || summary.with(|s| s.4)>
                <div class="try"><button class="quiet" on:click=move |_| home.load_health(ctx)>"Try now"</button></div>
            </Show>
            <Show when=move || open.get()>
                <StatusDetails home=home id=details_id() more=more />
            </Show>
        </div>
    }
}

/// Inside the open status card: what to check and what to do, then More details.
#[component]
fn StatusDetails(home: HomeCtx, id: String, more: RwSignal<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let list = move || {
        home.health.with(|h| h.as_ref().map(|h| problems(ctx, home, h, &home.tz()))).map(|list| {
            if list.is_empty() {
                return view! { <p class="hint">"Nothing to check."</p> }.into_any();
            }
            view! {
                <ul class="problems">{list.into_iter().map(|p| view! {
                    <li class="problem">
                        <i class=if p.home_offline { Dot::Danger.class() } else { Dot::Warn.class() } aria-hidden="true"></i>
                        <div>
                            <p class="h">{p.headline}</p>
                            <p class="d">{p.detail}</p>
                            <p class="t">{p.todo}</p>
                        </div>
                    </li>
                }).collect_view()}</ul>
            }
            .into_any()
        })
    };
    view! {
        <div class="details" id=id>
            <Show when=move || !ctx.connected.get()>
                <p class="hint strong">{move || format!("What we saw {}.", ctx.ago(ctx.listed_at.get(), &home.tz()))}</p>
            </Show>
            {list}
            <Show when=move || home.health.with(Option::is_some)>
                <button class="quiet fold-btn" aria-expanded=move || more.get().to_string() on:click=move |_| more.update(|m| *m = !*m)>
                    {move || if more.get() { "More details ▴" } else { "More details ▾" }}
                </button>
                <Show when=move || more.get()>
                    {move || home.health.get().map(|h| view! { <MoreDetails home=home h=h tz=home.tz() /> })}
                </Show>
            </Show>
        </div>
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
            <p class="hint">{let tz = tz.clone(); move || format!("Checked {}.", ctx.ago(at, &tz))}</p>
        </div>
    }
}
