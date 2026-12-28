//! When live can't be watched, and what the view says of a video that doesn't play.

use crate::actions::checks::camera_problems::offline_words;
use crate::actions::homes::computer_offline::computer_offline;
use crate::actions::homes::plan::plan_ended;
use crate::actions::wording::times::since;
use crate::adapters::page::visible;
use crate::adapters::{android, js, page};
use crate::locales::{fill, w};
use crate::models::stage::{Note, note};
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

/// What waits for the connection.
pub(crate) fn lost_connection(line: &str) -> Note {
    Note {
        connection_lost: true,
        ..note(w().view.not_connected, line, false)
    }
}

/// The browser asks to save data.
pub(crate) fn save_data() -> bool {
    js::get(&js::get(&page::window().navigator(), "connection"), "saveData").as_bool() == Some(true)
}

impl V {
    /// When live can't be watched now, said on the picture: what, and what to do.
    pub(crate) fn blocked(self) -> Option<Note> {
        let name = self.name.get();
        let Some((online, retired, seen)) = self
            .camera
            .with(|c| c.as_ref().map(|c| (c.online, c.settings.retired, c.seen)))
        else {
            return Some(note(fill(w().view.was_removed, &[("name", &name)]), "", false));
        };
        let tz = self.tz();
        if self.ctx.starting.get() {
            Some(note(w().view.connecting, "", false))
        } else if !self.ctx.connected.get() {
            Some(lost_connection(w().view.live_comes_back_when_the))
        } else if plan_ended(self.ctx).is_some() {
            Some(note(
                if android::in_app() {
                    w().view.live_video_is_off_for
                } else {
                    w().view.live_video_is_off_since
                },
                w().view.its_videos_below_play_as,
                false,
            ))
        } else if self.ctx.quota_hit.get() {
            Some(note(
                w().view.this_months_viewing_is_used,
                fill(
                    w().view.pictures_and_videos_are_back,
                    &[("value", &crate::actions::homes::plan::next_month(self.ctx))],
                ),
                false,
            ))
        } else if online {
            None
        } else if let Some((at, _)) = computer_offline(self.ctx, self.home) {
            let title = if at > 0 {
                fill(w().health.home_computer_offline_since, &[("time", &since(at, &tz))])
            } else {
                w().health.home_computer_offline.into()
            };
            Some(note(title, w().view.check_that_its_on_and, false))
        } else if retired {
            Some(note(
                fill(w().view.is_put_away, &[("name", &name)]),
                w().view.its_videos_below_play_as,
                false,
            ))
        } else if seen <= 0 {
            Some(note(
                fill(w().view.hasnt_connected_yet, &[("name", &name)]),
                w().view.check_that_its_on_and_2,
                false,
            ))
        } else {
            let id = self.id.get();
            let words = self.home.health.with(|h| {
                h.as_ref()
                    .and_then(|h| h.cameras.iter().find(|c| c.id == id).map(offline_words))
            });
            let line =
                words.map_or_default(|(why, todo)| fill(w().view.offline_details, &[("todo", &todo), ("why", &why)]));
            Some(note(
                fill(w().view.offline_since, &[("time", &since(seen, &tz))]),
                line,
                false,
            ))
        }
    }

    /// Live may start now (by itself: `auto`, which also respects the browser saving data).
    pub(crate) fn can_live(self, auto: bool) -> bool {
        untrack(|| self.blocked()).is_none() && visible() && !(auto && save_data())
    }
}

/// A video's problem, on the picture.
pub(crate) fn past_error(error: VideoProblem, name: &str) -> Note {
    let unsupported = || {
        note(
            w().view.this_browser_cant_play_this,
            w().view.try_another_browser_or_save,
            false,
        )
    };
    let missing = || {
        note(
            w().view.this_browser_cant_play_these,
            w().view.use_the_latest_safari_chrome,
            false,
        )
    };
    let failed = |line| note(w().view.this_video_didnt_play, line, true);
    match error {
        VideoProblem::Gone => note(w().view.this_video_is_gone, w().view.it_was_deleted_to_make, false),
        VideoProblem::HomeOffline => note(w().view.this_video_is_on_the, w().view.it_plays_when_the_home, false),
        VideoProblem::CameraOffline => note(
            fill(w().view.this_video_is_on, &[("name", &name)]),
            fill(w().view.is_offline_it_plays_when, &[("name", &name)]),
            false,
        ),
        VideoProblem::MissingPiece => note(
            w().view.part_of_this_video_didnt,
            w().view.the_connection_may_be_slow,
            true,
        ),
        VideoProblem::Disconnected => lost_connection(w().view.the_video_plays_when_the),
        VideoProblem::MissingMediaSource => missing(),
        VideoProblem::MissingSourceBuffer => failed(w().errors.player_context_error.into()),
        VideoProblem::UnsupportedCodec => unsupported(),
        VideoProblem::MakeFile => failed(w().video_file.make_file_sentence.into()),
        VideoProblem::BufferFull => failed(w().view.buffer_full.into()),
        VideoProblem::Other(detail) if detail.contains("Media Source") => missing(),
        VideoProblem::Other(detail) if detail.contains("cannot play") || detail.contains("codec") => unsupported(),
        VideoProblem::Other(detail) => failed(crate::actions::wording::reasons::reason_sentence(&detail)),
    }
}
