//! What needs a look in a home, the worst first.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::computer_offline::computer_offline;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::homes::plan::{next_month, plan_ended};
use crate::actions::wording::times::since;
use crate::adapters::android;
use crate::locales::{fill, w};
use crate::models::problem::{Lead, Problem};
use domain::Health;
use leptos::prelude::*;

/// What needs a look, the worst first; empty when nothing does. While the home computer is offline its
/// cameras being offline follows from it and isn't listed.
pub(crate) fn problems(ctx: Ctx, home: HomeCtx, h: &Health, tz: &str) -> Vec<Problem> {
    let cloud_only = home.is_cloud_only(ctx);
    let ended = plan_ended(ctx);
    let gone = computer_offline(ctx, home);
    let mut l = Look {
        ctx,
        home,
        h,
        tz,
        up: ended.is_none() && gone.is_none(),
        v: vec![],
    };
    if let Some(until) = &ended {
        l.plan(until);
    }
    if let Some((at, others)) = gone {
        l.computer_gone(at, others);
    }
    if home
        .info
        .with(|s| !s.retention.places.camera && !s.retention.places.home && !s.retention.places.cloud)
    {
        l.add(
            true,
            w().health.no_video_is_being_kept.into(),
            String::new(),
            w().health.choose_where_to_keep_it,
            Lead::Kept,
        );
    }
    // cameras: offline ones, then those that send no picture, then those about to stop
    let up = l.up;
    let cameras: Vec<_> = h.cameras.iter().filter(|c| !c.pending && !c.retired).collect();
    for c in cameras.iter().filter(|c| up && !c.online) {
        l.offline(c);
    }
    for c in cameras.iter().filter(|c| c.online) {
        l.no_picture(c);
    }
    if ctx.quota_hit.get() {
        l.add(
            false,
            fill(w().health.this_months_viewing_is_used, &[("value", &next_month(ctx))]),
            w().health.the_cameras_go_on_recording.into(),
            "",
            Lead::Nowhere,
        );
    }
    for c in cameras.iter().filter(|c| c.online) {
        l.power(c);
    }
    if ctx.no_owner.get() {
        l.add(
            false,
            w().health.anyone_on_this_wi_fi.into(),
            w().health.this_home_has_no_owner.into(),
            w().health.set_it_on_the_home,
            Lead::Nowhere,
        );
    }
    // with several computers: one that is off, while the home goes on
    for c in h
        .computers
        .iter()
        .filter(|c| h.computer_online && c.code.is_none() && !c.online)
    {
        l.spare_gone(c);
    }
    if !cloud_only && gone.is_none() {
        l.space_and_link();
    }
    // broken before to do, each in the order above; an ended plan explains the rest
    l.v.sort_by_key(|p| (ended.is_none() && !p.broken, false));
    l.v
}

/// A look over a home, for its problems.
pub(crate) struct Look<'a> {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) h: &'a Health,
    pub(crate) tz: &'a str,
    /// the plan goes on and the home computer is there: cameras answer for themselves
    pub(crate) up: bool,
    pub(crate) v: Vec<Problem>,
}

impl Look<'_> {
    pub(crate) fn add(&mut self, broken: bool, headline: String, detail: String, todo: &str, lead: Lead) {
        self.v.push(Problem {
            broken,
            headline,
            short_headline: None,
            detail,
            todo: todo.into(),
            lead,
        });
    }

    /// The account's plan ended; its videos go on the day `until`.
    pub(crate) fn plan(&mut self, until: &str) {
        let (what, more) = if android::in_app() {
            (
                w().health.this_account_is_paused,
                w().camera_health.its_cameras_dont_record_and,
            )
        } else {
            (w().health.your_plan_ended, w().camera_health.cameras_dont_record_to_the)
        };
        self.add(
            false,
            fill(
                w().health.videos_in_the_cloud_stay,
                &[("what", &what), ("until", &until)],
            ),
            more.into(),
            "",
            Lead::Nowhere,
        );
    }

    /// The home computer is offline since `at`; `others`: the cameras that go on without it.
    pub(crate) fn computer_gone(&mut self, at: i64, others: usize) {
        let time = (at > 0).then(|| since(at, self.tz));
        let more = match others {
            0 => w().camera_health.phones_and_laptops_go_on.into(),
            n if crate::locales::lang().one(n as i64) => fill(w().camera_health.cloud_cameras_one, &[("n", &n)]),
            n => fill(w().camera_health.cloud_cameras_other, &[("n", &n)]),
        };
        let headline = time.as_ref().map_or_else(
            || w().health.home_computer_offline.to_string(),
            |time| fill(w().health.home_computer_offline_since, &[("time", time)]),
        );
        let short_headline = time.map(|time| fill(w().health.home_computer_offline_short, &[("time", &time)]));
        self.v.push(Problem {
            broken: true,
            headline,
            short_headline,
            detail: more,
            todo: w().camera_health.check_that_its_on_and.into(),
            lead: Lead::Nowhere,
        });
    }
}
