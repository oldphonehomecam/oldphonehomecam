//! A camera's live video as it arrives: its parts, made whole again, waiting for the player.

use crate::adapters::clock;
use crate::adapters::store::client::Client;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// A live segment waiting for the player: (is the init segment, its bytes).
pub(crate) type Segment = (bool, Vec<u8>);

impl V {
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
}
