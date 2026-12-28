//! The technical details under the things to check.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::wording::camera_states::{camera_activity, camera_now, space};
use crate::actions::wording::times::hm;
use crate::locales::{fill, w};
use domain::Health;
use leptos::prelude::*;

/// The plumbing, in plain words: how this page watches, the home computer (if linked/LAN), the
/// link to the server, space, addresses at home, and each camera.
#[component]
#[allow(clippy::needless_pass_by_value, reason = "Leptos props are owned")]
pub(crate) fn MoreDetails(home: HomeCtx, h: Health, tz: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let cloud_only = home.is_cloud_only(ctx);
    let hybrid_online = home.hybrid_offline_cloud_cameras(ctx);
    let computer_up = h.computer_online && hybrid_online == 0;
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
                {(!cloud_only).then(|| computer_facts(ctx, &h, &tz, computer_up))}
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

/// The home computer: how it is, its copies to the cloud, its space.
pub(crate) fn computer_facts(ctx: Ctx, h: &Health, tz: &str, computer_up: bool) -> impl IntoView + use<> {
    let (home_space, home_keeps) = space(&h.disk, tz);
    let tz = tz.to_string();
    let (at, started) = (h.at, h.computer_started);
    view! {
        <dt>{w().health.home_computer}</dt>
        <dd>{move || if computer_up && started > 0 {
            fill(w().health.running_started, &[("time", &ctx.ago(started, &tz))])
        } else if computer_up {
            w().health.running.into()
        } else {
            fill(w().camera_health.offline_last_heard, &[("time", &ctx.ago(at, &tz))])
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
}
