//! Plays a camera's live video.

use crate::adapters::clock;
use crate::adapters::player::open::{Player, mime_of};
use crate::adapters::store::client::Client;
use crate::models::stage::Mode;
use crate::pages::camera_view::blocked::past_error;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// A live segment waiting for the player: (is the init segment, its bytes).
pub(crate) type Segment = (bool, Vec<u8>);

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

    /// Ask for the camera's live video: what arrives, whole again, and when its last part came.
    pub(crate) fn receive_live(self, c: &Client) -> (Rc<RefCell<Vec<Segment>>>, Rc<Cell<f64>>) {
        let queue: Rc<RefCell<Vec<Segment>>> = Rc::default();
        let partial: Rc<RefCell<Vec<u8>>> = Rc::default();
        let last = Rc::new(Cell::new(clock::mono()));
        let (q, l) = (queue.clone(), last.clone());
        let mut init_flag = false;
        c.watch(
            &self.home_id(),
            &self.id.get_untracked(),
            Some(Box::new(move |h, payload| {
                l.set(clock::mono());
                let mut b = partial.borrow_mut();
                if h.off == 0 {
                    b.clear();
                    init_flag = h.init;
                } else if b.len() as u64 != h.off {
                    b.clear(); // lost a part: wait for the next fragment
                    return;
                }
                b.extend_from_slice(payload);
                if b.len() as u64 >= h.total {
                    q.borrow_mut().push((init_flag, std::mem::take(&mut *b)));
                }
            })),
        );
        (queue, last)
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
