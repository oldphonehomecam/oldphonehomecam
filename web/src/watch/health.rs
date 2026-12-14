//! How the home is doing: the health panel.

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Disk, Health, Query};

use super::ClientSig;
use super::time::{ago, ago_or_never, day_of, gb};

/// What needs a look, in words; empty when all is well.
pub(super) fn problems(h: &Health) -> Vec<String> {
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
    // waiting for approval, or retired by the owner and gone: nothing to check
    for c in h.cameras.iter().filter(|c| !c.pending && (c.online || !c.retired)) {
        let p = c.power.unwrap_or_default();
        if !c.online {
            let battery = p.battery.filter(|_| p.low()).map_or_default(|b| format!(", battery was {b}%"));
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
pub(super) fn camera_now(c: &proto::CameraHealth) -> String {
    let state = if c.pending {
        "waiting for approval"
    } else if c.online {
        "online"
    } else if c.retired {
        "retired"
    } else {
        "offline"
    };
    let Some(p) = c.power.filter(|p| p.battery.is_some() || p.hot) else { return state.into() };
    let mut parts = vec![];
    parts.extend(p.battery.map(|b| format!("battery {b}%{}", if p.charging == Some(true) { ", charging" } else { "" })));
    parts.extend(p.hot.then(|| "hot".to_string()));
    parts.extend(p.saver.then(|| "saving power".to_string()));
    format!("{state} · {}", parts.join(", "))
}

pub(super) fn disk_line(d: &Disk, tz: &str) -> String {
    let back = d.oldest_video.map_or_default(|t| format!(" · video since {}", day_of(t, tz)));
    format!("{} free of {} (keeps {} free){back}", gb(d.free), gb(d.total), gb(d.floor))
}

/// How the home is doing: the agent, its link to the server, disks, and each camera's last
/// recording. Shown folded, with a one-line summary.
#[component]
pub(super) fn HealthPanel(site: String, tz: String, client: ClientSig) -> impl IntoView {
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
        <details class="health" on:toggle=move |_| load()>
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
                        {(!h.lan.is_empty()).then(|| view! {
                            <tr><th>"At home"</th><td>{h.lan.iter().map(|u| view! { <a href=u.clone()>{u.clone()}</a> " " }).collect_view()}</td></tr>
                        })}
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
