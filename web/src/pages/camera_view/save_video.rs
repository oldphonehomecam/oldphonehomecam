//! Saves a video: one file of its pieces, from 0:00, in the downloads.

use crate::actions::playback::about_video::with_recording;
use crate::actions::wording::times::hm;
use crate::adapters::home_clock::stamp;
use crate::adapters::object_url::blob_url;
use crate::adapters::{clock, files};
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::models::video_job::{Job, VideoJob};
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::state::V;
use crate::services::file_name::file_name;
use domain::Recording;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl V {
    /// A recording as one video file, from 0:00; the row counts the pieces fetched.
    pub(crate) async fn video_bytes(self, p: &Recording) -> Result<Vec<u8>, VideoProblem> {
        let c = self.client().ok_or(Failure::Unreachable)?;
        let pieces = self.pieces(&c, p).await?;
        let mut bytes = vec![];
        for (i, x) in pieces.iter().enumerate() {
            match self.playback.here.try_with_value(|h| h.get(&x.hash).cloned()).flatten() {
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
                line: w().video_file.getting_the_video_ready_start.into(),
                ..Job::default()
            }
        });
        spawn_local(async move {
            match self.video_bytes(&p).await.and_then(|b| Ok(blob_url(&b, "video/mp4")?)) {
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
                Err(e) => self.failed(&p.id, w().video_file.save_failed, &e),
            }
        });
    }
}
