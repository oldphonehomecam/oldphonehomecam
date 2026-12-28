//! Saves or shares a video.

use crate::actions::playback::about_video::with_recording;
use crate::actions::wording::times::hm;
use crate::adapters::home_clock::stamp;
use crate::adapters::object_url::blob_url;
use crate::adapters::page::focus_soon;
use crate::adapters::{clock, files};
use crate::locales::{fill, w};
use crate::models::video_job::{Job, VideoJob};
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::state::V;
use crate::services::file_name::file_name;
use domain::Recording;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;

impl V {
    /// A recording as one video file, from 0:00; the row counts the pieces fetched.
    pub(crate) async fn video_bytes(self, p: &Recording) -> Result<Vec<u8>, VideoProblem> {
        let c = self.client().ok_or("disconnected")?;
        let pieces = self.pieces(&c, p).await?;
        let mut bytes = vec![];
        for (i, x) in pieces.iter().enumerate() {
            match self.here.try_with_value(|h| h.get(&x.hash).cloned()).flatten() {
                Some(b) => bytes.extend_from_slice(&b),
                None => bytes.extend(c.fetch(&x.hash).await?),
            }
            self.job(&p.id, |j| {
                j.line = fill(
                    w().video_file.getting_the_video_ready,
                    &[("value", &((i + 1) * 100 / pieces.len()))],
                );
            });
        }
        if bytes.is_empty() {
            return Err(VideoProblem::Gone);
        }
        // from 0:00 in any player (recorder videos keep their place in the recording)
        let bytes = media::from_zero(&bytes).unwrap_or(bytes);
        Ok(with_recording(
            bytes,
            p,
            &self.d.name_now(&p.camera),
            &self.home_name(),
            &self.tz(),
        ))
    }

    pub(crate) fn save(self, p: Recording) {
        let time = hm(p.start, &self.tz());
        let file = file_name(&self.d.name_now(&p.camera), &stamp(p.start, &self.tz(), true), "mp4");
        self.job(&p.id, |j| {
            *j = Job {
                busy: Some(VideoJob::Save),
                line: w().video_file.getting_the_video_ready_0.into(),
                ..Job::default()
            }
        });
        spawn_local(async move {
            match self
                .video_bytes(&p)
                .await
                .and_then(|b| blob_url(&b, "video/mp4").ok_or(VideoProblem::MakeFile))
            {
                Ok(url) => {
                    files::save(&url, &file);
                    self.done(
                        &p.id,
                        w().video_file.look_in_your_downloads,
                        fill(w().view.saved_time, &[("time", &time)]),
                    );
                    // the download has its copy once it starts
                    clock::sleep(60_000).await;
                    let _ = web_sys::Url::revoke_object_url(&url);
                }
                Err(e) => self.failed(&p.id, w().video_file.save_failed, e),
            }
        });
    }

    /// Share in two steps: the file is made ("Preparing…"), then "Share now" opens the share
    /// sheet (browsers allow it only right after a tap). `key` names the row ("summary").
    pub(crate) fn share(
        self,
        key: String,
        title: String,
        make: impl AsyncFnOnce() -> Result<Vec<JsValue>, VideoProblem> + 'static,
    ) {
        if self.jobs.with_untracked(|j| j.get(&key).is_some_and(|j| j.ready)) {
            let files = self.files.with_value(|f| f.get(&key).cloned().unwrap_or_default());
            spawn_local(async move {
                match files::share(&files, &title).await {
                    Err(e) if !e.contains("Abort") => self.failed(&key, w().video_file.share_failed, e.into()),
                    _ => self.job(&key, |j| *j = Job::default()),
                }
            });
            return;
        }
        // made within the last minute: ready at once
        if self.files.with_value(|f| f.contains_key(&key)) {
            self.job(&key, |j| {
                *j = Job {
                    line: w().video_file.ready_tap_share_now.into(),
                    ready: true,
                    ..Job::default()
                }
            });
            focus_soon(".line2 .share");
            return;
        }
        self.job(&key, |j| {
            *j = Job {
                busy: Some(VideoJob::Share),
                line: w().video_file.getting_the_video_ready_0.into(),
                ..Job::default()
            }
        });
        spawn_local(async move {
            match make().await {
                Ok(f) => {
                    if !self.alive() {
                        return;
                    }
                    self.files.update_value(|m| {
                        m.insert(key.clone(), f);
                    });
                    self.job(&key, |j| {
                        *j = Job {
                            line: w().video_file.ready_tap_share_now.into(),
                            ready: true,
                            ..Job::default()
                        }
                    });
                    self.ctx.frame.say(w().video_file.the_video_is_ready_to, false);
                    focus_soon(".line2 .share");
                    clock::sleep(60_000).await;
                    self.files.try_update_value(|m| m.remove(&key));
                    self.jobs.try_update(|j| {
                        if j.get(&key).is_some_and(|j| j.ready) {
                            j.remove(&key);
                        }
                    });
                }
                Err(e) => self.failed(&key, w().video_file.share_failed, e),
            }
        });
    }
}

/// This browser can hand a video file to the share sheet.
pub(crate) fn can_share_videos() -> bool {
    thread_local! { static CAN: bool = files::file(&[], "v.mp4", "video/mp4").is_some_and(|f| files::can_share(&[f])) }
    CAN.with(|c| *c)
}
