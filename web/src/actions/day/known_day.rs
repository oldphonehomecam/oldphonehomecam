//! What is known of a day: its videos shown, or waiting to be.

use crate::actions::day::day_videos::DayVideos;
use crate::models::day_list::Vid;
use domain::{Ms, Recording};
use leptos::prelude::*;

impl DayVideos {
    /// Everything known of the day, shown or waiting.
    pub(crate) fn known(self) -> Vec<Recording> {
        let of = |v: &Vec<Vid>| v.iter().map(|v| v.p.clone()).collect();
        self.waiting
            .with_untracked(|w| w.as_ref().map(of))
            .unwrap_or_else(|| self.all.with_untracked(of))
    }

    pub(crate) fn newest_known(self, camera: &str) -> Option<Ms> {
        let of = |v: &Vec<Vid>| v.iter().find(|v| v.p.camera == camera).map(|v| v.p.start);
        self.waiting
            .with_untracked(|w| w.as_ref().map(of))
            .unwrap_or_else(|| self.all.with_untracked(of))
    }
}
