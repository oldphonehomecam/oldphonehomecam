//! Goes to an hour or a video of the list.

use crate::actions::day::day_videos::DayVideos;
use crate::adapters::page;
use crate::adapters::page::{calm, focus};
use crate::models::day_list::Vid;
use crate::services::day_groups::WHOLE;
use domain::Recording;
use leptos::prelude::*;

impl DayVideos {
    /// Hour `h` whole from now on, or the nearest one with videos from `camera` (ties: the later one);
    /// which. The list goes there.
    pub(crate) fn jump(self, h: usize, camera: Option<&str>) -> Option<usize> {
        let to = self.all.with_untracked(|v| {
            v.iter()
                .filter(|v| camera.is_none_or(|c| c == v.p.camera))
                .map(|v| v.hour)
                .min_by_key(|&x| (x.abs_diff(h), std::cmp::Reverse(x)))
        })?;
        self.open_hour(to);
        request_animation_frame(move || {
            let doc = page::window().document();
            let found = doc.as_ref().and_then(|d| {
                d.get_element_by_id(&format!("hour-{to}"))
                    .or_else(|| d.query_selector(&format!(".vid[data-hour=\"{to}\"]")).ok().flatten())
            });
            if let Some(el) = found {
                let o = web_sys::ScrollIntoViewOptions::new();
                o.set_block(web_sys::ScrollLogicalPosition::Start);
                o.set_behavior(if calm() {
                    web_sys::ScrollBehavior::Auto
                } else {
                    web_sys::ScrollBehavior::Smooth
                });
                el.scroll_into_view_with_scroll_into_view_options(&o);
            }
        });
        Some(to)
    }

    pub(crate) fn open_hour(self, h: usize) {
        self.whole.update(|w| {
            *w.entry(h).or_default() += WHOLE;
        });
    }

    /// The hour a video is in shows it: whole, if it's behind "3 more".
    pub(crate) fn reveal(self, v: &Vid) {
        let (hour, sel) = (v.hour, vid_sel(&v.p));
        request_animation_frame(move || {
            if page::window()
                .document()
                .and_then(|d| d.query_selector(&sel).ok().flatten())
                .is_none()
            {
                self.open_hour(hour);
            }
        });
    }
}

/// What finds a video's picture on the page.
pub(crate) fn vid_sel(p: &Recording) -> String {
    format!(".vid[data-camera=\"{}\"][data-id=\"{}\"]", p.camera, p.id)
}

/// Put focus on a video's picture, if it's on the page.
pub(crate) fn focus_vid(p: &Recording) -> bool {
    focus(&vid_sel(p))
}
