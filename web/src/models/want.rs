//! What to open of a home: a camera, a day, a video; and how the address says it.

use crate::models::day_list::Vid;

/// What to open: a camera, live or on a day, or one of its videos; with the list of all cameras under
/// it, or its own.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct Want {
    pub camera: String,
    /// `2026-12-22`; none: today
    pub day: Option<String>,
    pub video: Option<String>,
    pub all: bool,
    pub settings: bool,
    /// play the video at once: it was tapped (a link shows it still)
    pub play: bool,
}

impl Want {
    pub(crate) fn url(&self) -> String {
        let part = |k: &str, v: &Option<String>| v.as_ref().map_or_default(|v| format!("&{k}={v}"));
        format!(
            "#camera={}{}{}{}{}",
            self.camera,
            part("day", &self.day),
            part("video", &self.video),
            if self.all { "&all" } else { "" },
            if self.settings { "&settings" } else { "" }
        )
    }

    /// One of a day's videos, tapped among all cameras' (or `all: false`, its camera's).
    pub(crate) fn video(v: &Vid, day: Option<String>, all: bool) -> Self {
        Self {
            camera: v.p.camera.clone(),
            day,
            video: Some(v.p.id.clone()),
            all,
            settings: false,
            play: true,
        }
    }
}
