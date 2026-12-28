//! Fetches the day's film once, then plays, shares or saves it.

use crate::actions::playback::about_video::with_day;
use crate::actions::recap::film_file::{FilmFile, FilmStep};
use crate::adapters::files;
use crate::adapters::object_url::blob_url;
use crate::locales::{fill, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;

impl FilmFile {
    pub(crate) fn done(self, then: FilmStep) {
        let Self { url, line, name, .. } = self;
        match then {
            FilmStep::Play => self.playing.set(true),
            FilmStep::Share => line.set(Some((w().recap.ready_tap_share_now.into(), false))),
            FilmStep::Save => {
                if let Some(u) = url.get_untracked() {
                    files::save(&u, &name.get_value());
                    line.set(Some((w().recap.look_in_your_downloads.into(), false)));
                }
            }
        }
    }

    /// Fetch it once, then go on.
    pub(crate) fn start(self, then: FilmStep) {
        let Self {
            url,
            file,
            busy,
            line,
            ready,
            gone,
            ..
        } = self;
        if busy.get_untracked() {
            return;
        }
        if url.with_untracked(Option::is_some) {
            self.done(then);
            return;
        }
        busy.set(true);
        line.set(Some((w().recap.getting_the_film.into(), false)));
        spawn_local(async move {
            let got = self.fetch().await;
            // the page closed meanwhile
            if gone.try_get_value() != Some(false) {
                if let Ok((u, _)) = got {
                    let _ = web_sys::Url::revoke_object_url(&u);
                }
                return;
            }
            busy.set(false);
            match got {
                Ok((u, f)) => {
                    line.set(None);
                    ready.set(f.is_some());
                    file.set_value(f);
                    url.set(Some(u));
                    self.done(then);
                }
                Err(e) => line.set(Some((
                    fill(
                        w().recap.the_film_didnt_come_try,
                        &[("value", &crate::actions::wording::reasons::reason(&e))],
                    ),
                    true,
                ))),
            }
        });
    }

    pub(crate) async fn fetch(self) -> Result<(String, Option<JsValue>), String> {
        let c = self.ctx.client_soon().await.ok_or("disconnected")?;
        let bytes = c.fetch(&self.hash.get_value()).await?;
        let bytes = self.about.with_value(|(r, home, tz)| with_day(bytes, r, home, tz));
        let u = blob_url(&bytes, "video/mp4").ok_or_else(|| w().recap.the_file_couldnt_be_made)?;
        Ok((u, files::file(&bytes, &self.name.get_value(), "video/mp4")))
    }

    pub(crate) fn share(self) {
        let Self { file, line, title, .. } = self;
        let Some(f) = file.get_value() else {
            return self.start(FilmStep::Share);
        };
        spawn_local(async move {
            match files::share(&[f], &title.get_value()).await {
                Err(e) if !e.contains("Abort") => {
                    line.try_set(Some((w().recap.it_couldnt_be_shared_save.to_string(), true)))
                }
                _ => line.try_set(None),
            };
        });
    }
}
