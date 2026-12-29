//! Shares a video: the file is made first, then the share sheet opens on a tap.

use crate::adapters::page::focus_soon;
use crate::adapters::{clock, share_sheet};
use crate::locales::w;
use crate::models::failure::Failure;
use crate::models::video_job::{Job, VideoJob};
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;

impl V {
    /// Share in two steps: the file is made ("Preparing…"), then "Share now" opens the share
    /// sheet (browsers allow it only right after a tap). `key` names the row ("summary").
    pub(crate) fn share(
        self,
        key: String,
        title: String,
        make: impl AsyncFnOnce() -> Result<Vec<JsValue>, VideoProblem> + 'static,
    ) {
        let (jobs, files) = (self.saving.jobs, self.saving.files);
        if jobs.with_untracked(|j| j.get(&key).is_some_and(|j| j.ready)) {
            self.share_made(key, title);
            return;
        }
        // made within the last minute: ready at once
        if files.with_value(|f| f.contains_key(&key)) {
            self.job(&key, share_now);
            focus_soon(".line2 .share");
            return;
        }
        self.job(&key, |j| {
            *j = Job {
                busy: Some(VideoJob::Share),
                line: w().video_file.getting_the_video_ready_start.into(),
                ..Job::default()
            }
        });
        spawn_local(async move {
            match make().await {
                Ok(f) => {
                    if !self.alive() {
                        return;
                    }
                    files.update_value(|m| {
                        m.insert(key.clone(), f);
                    });
                    self.job(&key, share_now);
                    self.ctx.frame.say(w().video_file.ready_to_share, false);
                    focus_soon(".line2 .share");
                    clock::sleep(60_000).await;
                    files.try_update_value(|m| m.remove(&key));
                    jobs.try_update(|j| {
                        if j.get(&key).is_some_and(|j| j.ready) {
                            j.remove(&key);
                        }
                    });
                }
                Err(e) => self.failed(&key, w().video_file.share_failed, &e),
            }
        });
    }

    /// "Share now" was tapped: the share sheet, with the file made.
    fn share_made(self, key: String, title: String) {
        let files = self
            .saving
            .files
            .with_value(|f| f.get(&key).cloned().unwrap_or_default());
        spawn_local(async move {
            match share_sheet::share(&files, &title).await {
                Err(e) if e != Failure::Cancelled => self.failed(&key, w().video_file.share_failed, &e.into()),
                _ => self.job(&key, |j| *j = Job::default()),
            }
        });
    }
}

/// The file is ready: "Share now".
fn share_now(j: &mut Job) {
    *j = Job {
        line: w().video_file.ready_tap_share_now.into(),
        ready: true,
        ..Job::default()
    };
}

/// This browser can hand a video file to the share sheet.
pub(crate) fn can_share_videos() -> bool {
    thread_local! { static CAN: bool = share_sheet::file(&[], "v.mp4", "video/mp4").is_some_and(|f| share_sheet::can_share(&[f])) }
    CAN.with(|c| *c)
}
