//! How a video's job goes: under way, done or failed.

use crate::actions::wording::video_reasons::video_reason;
use crate::adapters::clock;
use crate::locales::{fill, w};
use crate::models::video_job::Job;
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl V {
    pub(crate) fn job(self, id: &str, f: impl FnOnce(&mut Job)) {
        self.saving.jobs.try_update(|j| f(j.entry(id.to_string()).or_default()));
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
            self.saving.jobs.try_update(|j| {
                if j.get(&id).is_some_and(|j| j.tone == "ok") {
                    j.remove(&id);
                }
            });
        });
    }

    /// A job failed: "⚠ Couldn't <what>: <reason>. Try again." on its row, said at once.
    pub(crate) fn failed(self, id: &str, template: &str, e: &VideoProblem) {
        let camera = self
            .name
            .try_get_untracked()
            .unwrap_or_else(|| w().view.the_camera.into());
        let line = fill(template, &[("error", &video_reason(e, &camera))]);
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
