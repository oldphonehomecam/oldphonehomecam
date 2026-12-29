//! The camera's stream in the page's video, its video track, and letting go of it.

use crate::adapters::camera::stream::Stream;
use crate::adapters::clock::sleep;
use crate::adapters::js::{failure, wait_any};
use crate::adapters::video_element::VideoElement;
use crate::models::failure::Failure;
use crate::models::res::Res;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::MediaStreamTrack;

impl Stream {
    /// Show it in the page's video (the preview).
    pub(crate) fn show_in(&self, video: &VideoElement) {
        video.set_src_object(Some(&self.0));
    }

    /// Show it in the page's video, once it has a picture; its video track.
    pub(crate) async fn play_in(&self, video: &VideoElement) -> Res<Track> {
        let track: MediaStreamTrack = self
            .0
            .get_video_tracks()
            .get(0)
            .dyn_into()
            .map_err(|_| Failure::NoVideo)?;
        video.set_src_object(Some(&self.0));
        video.set_muted(true);
        let _ = wait_any(video.play().map_err(failure)?).await;
        for _ in 0..50 {
            if video.video_width() > 0 {
                break;
            }
            sleep(100).await;
        }
        Ok(Track(track))
    }

    /// Let go of the camera.
    pub(crate) fn close(&self) {
        for t in self.0.get_tracks() {
            t.unchecked_into::<MediaStreamTrack>().stop();
        }
    }

    /// Let go of the camera without hearing it end ([`Track::when_ended`]).
    pub(crate) fn close_quietly(&self) {
        for t in self.0.get_tracks() {
            let t: MediaStreamTrack = t.unchecked_into();
            t.set_onended(None);
            t.stop();
        }
    }
}

/// The camera's video track.
pub(crate) struct Track(pub(crate) MediaStreamTrack);

impl Track {
    /// Call `f` when the camera goes away (unplugged, taken by another app), while the answer is kept.
    pub(crate) fn when_ended(&self, f: impl FnMut() + 'static) -> Ended {
        let f = Closure::<dyn FnMut()>::new(f);
        self.0.set_onended(Some(f.as_ref().unchecked_ref()));
        Ended { _f: f }
    }
}

/// Hears the camera go away while kept.
pub(crate) struct Ended {
    _f: Closure<dyn FnMut()>,
}
