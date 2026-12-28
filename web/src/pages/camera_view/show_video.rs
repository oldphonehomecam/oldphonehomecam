//! A video of the list on the stage, and the one beside it.

use crate::adapters::address::replace_url;
use crate::adapters::home_clock::stamp;
use crate::models::day_list::Vid;
use crate::models::stage::Mode;
use crate::models::want::Want;
use crate::pages::camera_view::follow_page::doc;
use crate::pages::camera_view::state::V;
use domain::Recording;
use leptos::prelude::*;

impl V {
    /// The video on the stage.
    pub(crate) fn video_on(self) -> Option<Recording> {
        self.stage.mode.with(|m| {
            if let Mode::Still(p) | Mode::Past(p) = m {
                Some(p.clone())
            } else {
                None
            }
        })
    }

    /// The camera whose videos the list shows: none, all of them.
    pub(crate) fn listed(self) -> Option<String> {
        if self.all.get() { None } else { Some(self.id.get()) }
    }

    /// The address follows what shows, without a new step.
    pub(crate) fn follow_address(self) {
        let today = untrack(|| self.d.is_today());
        let w = Want {
            camera: self.id.get_untracked(),
            day: (!today).then(|| stamp(self.d.day.get_untracked(), &self.tz(), false)),
            video: untrack(|| self.video_on()).map(|p| p.id),
            all: self.all.get_untracked(),
            settings: false,
            play: false,
        };
        self.at.set_value(w.camera.clone());
        replace_url(&w.url());
    }

    /// Another camera on the stage, the day and the list as they are.
    pub(crate) fn turn_to(self, camera: &str) {
        if self.id.get_untracked() != camera {
            self.stop_live(false);
            self.id.set(camera.into());
        }
    }

    /// A video of the list: on the stage, playing (or still, `!play`).
    pub(crate) fn show_video(self, v: Vid, play: bool) {
        self.turn_to(&v.p.camera);
        self.d.reveal(&v);
        if play {
            self.play(v.p, false);
        } else {
            self.stop_live(false);
            self.reset(Mode::Still(v.p.clone()));
            self.picture_of(&v.p);
        }
        self.follow_address();
    }

    /// The video beside the one on the stage, from the cameras the list shows.
    pub(crate) fn step(self, later: bool) {
        let Some(p) = untrack(|| self.video_on()) else { return };
        let camera = untrack(|| self.listed());
        if let Some(v) = self.d.beside(&p, camera.as_deref(), later) {
            let sel = crate::actions::day::go_to_video::vid_sel(&v.p);
            self.show_video(v, true);
            request_animation_frame(move || {
                if let Some(e) = doc().query_selector(&sel).ok().flatten() {
                    let o = web_sys::ScrollIntoViewOptions::new();
                    o.set_block(web_sys::ScrollLogicalPosition::Nearest);
                    e.scroll_into_view_with_scroll_into_view_options(&o);
                }
            });
        }
    }
}
