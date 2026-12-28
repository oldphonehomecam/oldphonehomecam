//! What the stage says: the message on the picture, and the line under it.

use crate::actions::day::ask_day::is_recording;
use crate::actions::wording::days::day_label;
use crate::actions::wording::times::hm;
use crate::actions::wording::videos::seen_words;
use crate::locales::{fill, w};
use crate::models::day_list::Load;
use crate::models::stage::{Mode, Note, note};
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

impl V {
    /// The picture's message, and whether the picture dims under it.
    pub(crate) fn message(self) -> Option<(Note, bool)> {
        if let Some(n) = self.stage.note.get() {
            return Some((n, true));
        }
        let (frame, slow) = (self.stage.frame.get(), self.stage.slow.get());
        match self.stage.mode.get() {
            Mode::Idle if !self.d.is_today() => {
                let none = self.d.state.get() == Load::Ready;
                none.then(|| {
                    (
                        note(
                            fill(
                                w().view.no_videos_from_on,
                                &[
                                    ("name", &self.name.get()),
                                    (
                                        "date",
                                        &day_label(self.d.day.get(), &self.tz(), self.ctx.now.get(), true),
                                    ),
                                ],
                            ),
                            "",
                            false,
                        ),
                        true,
                    )
                })
            }
            Mode::Idle => Some((
                self.blocked()
                    .unwrap_or_else(|| note(w().view.pick_a_video_below_or, "", false)),
                true,
            )),
            Mode::Live => (!frame && slow).then(|| {
                (
                    note(fill(w().view.connecting_to, &[("name", &self.name.get())]), "", false),
                    true,
                )
            }),
            Mode::Past(_) if !frame => slow.then(|| (note(w().view.loading_the_video, "", false), true)),
            Mode::Still(_) | Mode::Past(_) | Mode::Summary(_) => None,
        }
    }

    /// What the stage shows, in a line: its strong part, and the rest.
    pub(crate) fn shows(self) -> (String, String) {
        let tz = self.tz();
        match self.stage.mode.get() {
            Mode::Live if self.stage.frame.get() => (w().view.live.into(), String::new()),
            Mode::Live => (String::new(), w().view.connecting.into()),
            Mode::Still(p) | Mode::Past(p) => {
                let mut rest = vec![];
                if p.open {
                    rest.push(if is_recording(self.d, &p) {
                        w().view.recording.into()
                    } else {
                        w().view.the_end_is_missing.to_string()
                    });
                }
                rest.extend(Some(seen_words(&p, false)).filter(|s| !s.is_empty()));
                (
                    hm(p.start, &tz),
                    if rest.is_empty() {
                        String::new()
                    } else {
                        fill(w().view.status_suffix, &[("status", &rest.join(w().shared.middle_dot))])
                    },
                )
            }
            Mode::Summary(_) => (w().view.the_day_in_10_seconds.into(), String::new()),
            Mode::Idle => (String::new(), String::new()),
        }
    }
}
