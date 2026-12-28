//! What the pages ask of a day: its cameras, its videos, the one beside another.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::adapters::clock;
use crate::adapters::home_clock::midnight;
use crate::models::day_list::Vid;
use domain::{Ms, Recording};
use leptos::prelude::*;

impl DayVideos {
    pub(crate) fn tz(self) -> String {
        self.home.info.with_untracked(|s| s.tz.clone())
    }

    /// The home's cameras, by name.
    pub(crate) fn cameras(self) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = self.home.info.with(|s| {
            s.cameras
                .iter()
                .filter(|c| !c.pending)
                .map(|c| (c.id.clone(), c.name.clone()))
                .collect()
        });
        v.sort_by_key(|(_, name)| name.to_lowercase());
        v
    }

    pub(crate) fn name_of(self, camera: &str) -> String {
        self.home
            .info
            .with(|s| s.cameras.iter().find(|c| c.id == camera).map(|c| c.name.clone()))
            .unwrap_or_default()
    }

    pub(crate) fn name_now(self, camera: &str) -> String {
        untrack(|| self.name_of(camera))
    }

    /// The day's lists were read on this connection, not only kept from before.
    pub(crate) fn read_now(self) -> bool {
        self.whole_at.with_value(|w| !w.is_empty())
    }

    /// The lists as read now don't have this video any more.
    pub(crate) fn fresh_without(self, p: &Recording) -> bool {
        self.read_now()
            && !self
                .all
                .with_untracked(|v| v.iter().any(|v| v.p.id == p.id && v.p.camera == p.camera))
            && !self.waiting.with_untracked(|w| {
                w.as_ref()
                    .is_some_and(|w| w.iter().any(|v| v.p.id == p.id && v.p.camera == p.camera))
            })
    }

    /// The home's midnight now.
    pub(crate) fn today(self) -> Ms {
        midnight(self.ctx.now.get().max(clock::now_ms()), &self.tz())
    }

    pub(crate) fn is_today(self) -> bool {
        self.day.get() >= self.today()
    }

    pub(crate) fn home_id(self) -> String {
        self.home.info.with_untracked(|s| s.id.clone())
    }

    /// The day's videos from `camera`, or all.
    pub(crate) fn of(self, camera: Option<&str>) -> Vec<Vid> {
        self.all.with(|v| {
            v.iter()
                .filter(|v| camera.is_none_or(|c| c == v.p.camera))
                .cloned()
                .collect()
        })
    }

    /// The video beside `p`: the later one or the earlier one, from `camera` or any.
    pub(crate) fn beside(self, p: &Recording, camera: Option<&str>, later: bool) -> Option<Vid> {
        self.all.with(|v| {
            let of = |v: &&Vid| camera.is_none_or(|c| c == v.p.camera);
            let here = |v: &Vid| v.p.id == p.id && v.p.camera == p.camera;
            let i = v.iter().position(here);
            // one that isn't of this list (another day's): the nearest in time
            let i = i.unwrap_or_else(|| v.iter().position(|v| v.p.start < p.start).unwrap_or(v.len()));
            if later {
                v[..i].iter().rev().find(of).cloned()
            } else {
                v.get(i..)
                    .unwrap_or_default()
                    .iter()
                    .filter(|v| !here(v))
                    .find(of)
                    .cloned()
            }
        })
    }
}

/// How a video that has no end yet is: it still records, or it was cut short (the camera went away
/// before closing it: it makes one at a time).
pub(crate) fn is_recording(d: DayVideos, p: &Recording) -> bool {
    p.open
        && d.home
            .info
            .with(|s| s.cameras.iter().any(|c| c.id == p.camera && c.online))
        && d.all
            .with(|v| v.iter().find(|v| v.p.camera == p.camera).is_none_or(|v| v.p.id == p.id))
}
