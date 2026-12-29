//! Plays a camera's live video.

use crate::adapters::clock;
use crate::adapters::player::open::{Player, mime_of};
use crate::models::stage::Mode;
use crate::pages::camera_view::live_parts::Segment;
use crate::pages::camera_view::past_problem::past_error;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::rc::Rc;

impl V {
    /// Live video: the camera's fragments, rebuilt from their parts and appended in order, until
    /// stopped or the video stops coming.
    pub(crate) fn start_live(self) {
        let (Some(c), Some(video)) = (self.client(), self.stage.video.get_untracked()) else {
            return;
        };
        let mine = self.reset(Mode::Live);
        let (queue, last) = self.receive_live(&c);
        let name = self.name.get_untracked();
        spawn_local(async move {
            let mut opened = false;
            let began = clock::mono();
            while self.playback.epoch.try_get_value() == Some(mine) {
                if let Some(n) = self.live_trouble(&c, opened, last.get(), began, &name) {
                    self.end_live(&c, n);
                    break;
                }
                let items: Vec<Segment> = std::mem::take(&mut *queue.borrow_mut());
                for (is_init, bytes) in items {
                    if is_init {
                        let Some(mime) = mime_of(&bytes) else { continue };
                        if !self.open_live(&video, &mime, &bytes, mine, &name).await {
                            return;
                        }
                        opened = true;
                    } else if opened && let Some(pl) = self.playback.player.try_get_value().flatten() {
                        let _ = pl.append(&bytes).await;
                    }
                }
                if opened && let Some(pl) = self.playback.player.try_get_value().flatten() {
                    pl.follow().await;
                }
                clock::sleep(100).await;
            }
        });
    }

    /// The player for what `init` says is coming; false when live is over.
    pub(crate) async fn open_live(
        self,
        video: &web_sys::HtmlVideoElement,
        mime: &str,
        init: &[u8],
        mine: u32,
        name: &str,
    ) -> bool {
        let pl = Player::open(video, mime).await;
        if let Ok(pl) = &pl {
            let _ = pl.append(init).await;
        }
        if self.playback.epoch.try_get_value() != Some(mine) {
            return false;
        }
        match pl {
            Ok(pl) => {
                self.playback.player.set_value(Some(Rc::new(pl)));
                true
            }
            Err(e) => {
                self.stop_live(false);
                self.stage.note.set(Some(past_error(&e, name)));
                false
            }
        }
    }
}
