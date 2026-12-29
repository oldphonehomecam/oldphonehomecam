//! What needs a look with the whole home: its plan, its home computer, where its videos are kept, its
//! viewing, its owner.

use crate::actions::checks::look::Look;
use crate::actions::homes::plan::next_month;
use crate::actions::wording::times::since;
use crate::adapters::android;
use crate::locales::{fill, w};
use crate::models::problem::{Lead, Problem};
use leptos::prelude::*;

impl Look<'_> {
    /// The account's plan ended; its videos go on the day `until`.
    pub(crate) fn plan(&mut self, until: &str) {
        let (what, more) = if android::in_app() {
            (w().health.this_account_is_paused, w().camera_health.paused_detail)
        } else {
            (w().health.your_plan_ended, w().camera_health.plan_ended_detail)
        };
        self.add(
            false,
            fill(
                w().health.cloud_videos_stay_until,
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
            0 => w().camera_health.computer_offline_detail.into(),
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
            todo: w().camera_health.computer_offline_todo.into(),
            lead: Lead::Nowhere,
        });
    }

    /// No video is kept anywhere: not on the cameras, the home computer or the cloud.
    pub(crate) fn kept_nowhere(&mut self) {
        let headline = self.home.info.with(|s| {
            if s.retention.places.camera || s.retention.places.home || s.retention.places.cloud {
                return None;
            }
            let active: Vec<&str> = s
                .cameras
                .iter()
                .filter(|c| !c.pending && !c.settings.retired)
                .map(|c| c.name.as_str())
                .collect();
            Some(match active.as_slice() {
                [only] => fill(w().health.nothing_from_camera_kept, &[("name", only)]),
                _ => w().health.no_video_is_being_kept.into(),
            })
        });
        if let Some(headline) = headline {
            self.add(
                true,
                headline,
                String::new(),
                w().health.choose_where_to_keep_it,
                Lead::Kept,
            );
        }
    }

    /// This month's viewing is used up.
    pub(crate) fn viewing_used_up(&mut self) {
        if self.ctx.quota_hit.get() {
            self.add(
                false,
                fill(w().health.viewing_used_up, &[("value", &next_month(self.ctx))]),
                w().health.viewing_used_up_detail.into(),
                "",
                Lead::Nowhere,
            );
        }
    }

    /// The home has no owner: anyone can add to it.
    pub(crate) fn no_owner(&mut self) {
        if self.ctx.no_owner.get() {
            self.add(
                false,
                w().health.anyone_can_add.into(),
                w().health.no_owner_detail.into(),
                w().health.no_owner_todo,
                Lead::Nowhere,
            );
        }
    }
}
