//! How a video's job goes: under way, done or failed.

use crate::actions::wording::reasons::reason;
use crate::adapters::clock;
use crate::locales::{fill, w};
use crate::models::video_job::Job;
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl V {
    /// A reply's error, as the end of "Couldn't save: …".
    pub(crate) fn why(self, error: VideoProblem) -> String {
        match error {
            VideoProblem::Gone => w().view.this_video_is_gone_2.into(),
            VideoProblem::HomeOffline => w().view.its_kept_at_home_and.into(),
            VideoProblem::CameraOffline => fill(
                w().view.its_kept_on_which_is,
                &[(
                    "name",
                    &self
                        .name
                        .try_get_untracked()
                        .unwrap_or_else(|| w().view.the_camera.into()),
                )],
            ),
            VideoProblem::MissingPiece => w().view.part_of_it_didnt_arrive.into(),
            VideoProblem::MakeFile => w().video_file.the_file_couldnt_be_made.into(),
            VideoProblem::BufferFull => w().errors.player_no_room_for_more_video.into(),
            VideoProblem::Disconnected => w().watch.the_connection_was_lost.into(),
            VideoProblem::MissingMediaSource => w().errors.player_this_browser_cannot_play_video.into(),
            VideoProblem::MissingSourceBuffer => w().errors.player_no_addsourcebuffer.into(),
            VideoProblem::UnsupportedCodec => w().view.unknown_codec.into(),
            VideoProblem::Other(detail) => reason(&detail),
        }
    }

    pub(crate) fn job(self, id: &str, f: impl FnOnce(&mut Job)) {
        self.jobs.try_update(|j| f(j.entry(id.to_string()).or_default()));
    }

    /// A job ended well: its line for a while (`text`), and said.
    pub(crate) fn done(self, id: &str, text: &'static str, say: String) {
        self.job(id, |j| {
            *j = Job {
                line: text.into(),
                tone: "ok",
                ..Job::default()
            }
        });
        self.ctx.frame.say(say, false);
        let id = id.to_string();
        spawn_local(async move {
            clock::sleep(4000).await;
            self.jobs.try_update(|j| {
                if j.get(&id).is_some_and(|j| j.tone == "ok") {
                    j.remove(&id);
                }
            });
        });
    }

    /// A job failed: "⚠ Couldn't <what>: <reason>. Try again." on its row, said at once.
    pub(crate) fn failed(self, id: &str, template: &str, e: VideoProblem) {
        let line = fill(template, &[("error", &self.why(e))]);
        self.ctx.frame.say(line.clone(), true);
        self.job(id, |j| {
            *j = Job {
                line,
                tone: "err",
                ..Job::default()
            }
        });
    }
}
