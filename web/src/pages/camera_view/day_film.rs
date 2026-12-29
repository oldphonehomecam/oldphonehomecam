//! The camera's own film of a day: read, and played.

use crate::actions::playback::about_video::with_camera_day;
use crate::adapters::object_url::blob_url;
use crate::adapters::video_element;
use crate::models::failure::Failure;
use crate::models::stage::Mode;
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::past_problem::past_error;
use crate::pages::camera_view::state::V;
use domain::Ms;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl V {
    pub(crate) fn play_summary(self) {
        let Some(s) = self.film.sum.get_untracked() else { return };
        if self.stage.mode.get_untracked() == Mode::Summary(s.day) {
            return;
        }
        self.stop_live(false);
        let mine = self.reset(Mode::Summary(s.day));
        self.stage.poster.set(s.url.clone());
        if s.video.is_none() {
            return;
        }
        spawn_local(async move {
            let r = self.summary_url().await;
            if self.playback.epoch.try_get_value() != Some(mine) {
                return;
            }
            match (r, self.stage.video.get_untracked()) {
                (Ok(u), Some(v)) => {
                    v.set_src(&u);
                    video_element::play(&v);
                }
                (Err(e), _) => self.stage.note.set(Some(past_error(&e, &self.name.get_untracked()))),
                _ => {}
            }
        });
    }

    /// The summary video as a file.
    pub(crate) async fn summary_bytes(self, hash: &str, day: Ms) -> Result<Vec<u8>, VideoProblem> {
        let mp4 = self.client().ok_or(Failure::Unreachable)?.fetch(hash).await?;
        Ok(with_camera_day(
            mp4,
            day,
            &self.name.get_untracked(),
            &self.home_name(),
            &self.tz(),
        ))
    }

    /// The summary video, as an object URL (fetched once).
    pub(crate) async fn summary_url(self) -> Result<String, VideoProblem> {
        if let Some(u) = self.film.sum_video.try_get_value().flatten() {
            return Ok(u);
        }
        let (hash, day) = self
            .film
            .sum
            .try_with_untracked(|s| s.as_ref().and_then(|s| Some((s.video.clone()?, s.day))))
            .flatten()
            .ok_or(VideoProblem::Gone)?;
        let u = blob_url(&self.summary_bytes(&hash, day).await?, "video/mp4")?;
        self.film.sum_video.try_set_value(Some(u.clone()));
        Ok(u)
    }
}
