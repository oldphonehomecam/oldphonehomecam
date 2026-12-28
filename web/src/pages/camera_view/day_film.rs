//! The camera's own film of a day: read, and played.

use crate::actions::playback::about_video::with_camera_day;
use crate::adapters::home_clock::DAY;
use crate::adapters::object_url::blob_url;
use crate::adapters::video_element;
use crate::models::stage::{Mode, Sum};
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::blocked::past_error;
use crate::pages::camera_view::state::V;
use domain::{Kind, Ms, Piece};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Query;

impl V {
    pub(crate) fn play_summary(self) {
        let Some(s) = self.sum.get_untracked() else { return };
        if self.mode.get_untracked() == Mode::Summary(s.day) {
            return;
        }
        self.stop_live(false);
        let mine = self.reset(Mode::Summary(s.day));
        self.poster.set(s.url.clone());
        if s.video.is_none() {
            return;
        }
        spawn_local(async move {
            let r = self.summary_url().await;
            if self.epoch.try_get_value() != Some(mine) {
                return;
            }
            match (r, self.video.get_untracked()) {
                (Ok(u), Some(v)) => {
                    v.set_src(&u);
                    video_element::play(&v);
                }
                (Err(e), _) => self.note.set(Some(past_error(e, &self.name.get_untracked()))),
                _ => {}
            }
        });
    }

    /// The summary video as a file.
    pub(crate) async fn summary_bytes(self, hash: &str, day: Ms) -> Result<Vec<u8>, VideoProblem> {
        let mp4 = self.client().ok_or("disconnected")?.fetch(hash).await?;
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
        if let Some(u) = self.sum_video.try_get_value().flatten() {
            return Ok(u);
        }
        let (hash, day) = self
            .sum
            .try_with_untracked(|s| s.as_ref().and_then(|s| Some((s.video.clone()?, s.day))))
            .flatten()
            .ok_or(VideoProblem::Gone)?;
        let u = blob_url(&self.summary_bytes(&hash, day).await?, "video/mp4").ok_or(VideoProblem::MakeFile)?;
        self.sum_video.try_set_value(Some(u.clone()));
        Ok(u)
    }

    /// The camera's own film of the day, if its home computer made one.
    pub(crate) fn read_summary(self) {
        let (camera, d) = (self.id.get(), self.d.day.get());
        if self
            .sum_of
            .with_value(|s| s.as_ref().is_some_and(|s| s.0 == camera && s.1 == d))
        {
            return;
        }
        let Some(c) = self.client() else { return };
        self.sum_of.set_value(Some((camera.clone(), d)));
        self.sum.set(None);
        if let Some(u) = self.sum_video.get_value() {
            let _ = web_sys::Url::revoke_object_url(&u);
            self.sum_video.set_value(None);
        }
        let q = Query::Recaps {
            home_id: self.home_id(),
            camera: camera.clone(),
            from: d,
            to: d + DAY / 2,
        };
        spawn_local(async move {
            let pieces: Vec<Piece> = match c.query(q).await {
                Ok(p) => p,
                Err(e) => return leptos::logging::log!("day recap: {e}"),
            };
            // the newest build of each
            let newest = |k: Kind| {
                pieces
                    .iter()
                    .filter(|p| p.kind == k)
                    .max_by_key(|p| p.seq)
                    .map(|p| p.hash.clone())
            };
            let (pic, video) = (newest(Kind::Recap), newest(Kind::RecapVideo));
            if pic.is_none() && video.is_none() {
                return;
            }
            let url = match &pic {
                Some(h) => self.ctx.pics.url(&c, h).await,
                None => None,
            };
            if self
                .sum_of
                .try_with_value(|s| s.as_ref().is_some_and(|s| s.0 == camera && s.1 == d))
                == Some(true)
            {
                self.sum.set(Some(Sum {
                    day: d,
                    pic,
                    url,
                    video,
                }));
            }
        });
    }
}
