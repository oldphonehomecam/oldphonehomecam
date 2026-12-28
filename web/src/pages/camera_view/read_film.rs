//! Finds the camera's own film of a day.

use crate::adapters::home_clock::DAY;
use crate::models::stage::Sum;
use crate::pages::camera_view::state::V;
use domain::{Kind, Piece};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Query;

impl V {
    /// The camera's own film of the day, if its home computer made one.
    pub(crate) fn read_summary(self) {
        let (camera, d) = (self.id.get(), self.d.day.get());
        if self
            .film
            .sum_of
            .with_value(|s| s.as_ref().is_some_and(|s| s.0 == camera && s.1 == d))
        {
            return;
        }
        let Some(c) = self.client() else { return };
        self.film.sum_of.set_value(Some((camera.clone(), d)));
        self.film.sum.set(None);
        if let Some(u) = self.film.sum_video.get_value() {
            let _ = web_sys::Url::revoke_object_url(&u);
            self.film.sum_video.set_value(None);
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
                Err(e) => return leptos::logging::log!("day recap: {e:?}"),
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
                .film
                .sum_of
                .try_with_value(|s| s.as_ref().is_some_and(|s| s.0 == camera && s.1 == d))
                == Some(true)
            {
                self.film.sum.set(Some(Sum {
                    day: d,
                    pic,
                    url,
                    video,
                }));
            }
        });
    }
}
