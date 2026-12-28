//! Sends what was chosen, one request at a time.

use crate::actions::saving::answered::Next;
use crate::actions::saving::change::{Change, Store};
use crate::actions::saving::kept::lost;
use crate::actions::saving::progress::How;
use crate::actions::saving::saver::Saver;
use crate::adapters::clock;
use crate::models::failure::Failure;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl<S: Store> Saver<S> {
    pub(crate) fn go(self) {
        if self.busy.get_value() {
            return;
        }
        self.busy.set_value(true);
        self.turn.update_value(|t| *t += 1);
        let (mine, store) = (self.turn.get_value(), self.store.get_value());
        spawn_local(async move {
            // what was chosen meanwhile goes as one
            while let Some(batch) = self.chosen.try_get_untracked().filter(|b| !b.is_empty()) {
                let Some(mut v) = untrack(|| store.read()) else { break };
                for c in &batch {
                    c.put(&mut v);
                }
                self.sent.set_value(batch.clone());
                self.mark(&batch, &How::Saving);
                self.wait_long(mine, batch.clone());
                let r = store.send(v).await;
                match self.turn.try_get_value() {
                    // the page is gone: its next one says what failed
                    None => {
                        return if let Err(e) = r {
                            lost(&store, &batch, e == Failure::Unreachable);
                        };
                    }
                    Some(t) if t != mine => return,
                    Some(_) => {}
                }
                match self.answered(&store, &batch, mine, r).await {
                    Next::Batch => {}
                    Next::Stop => break,
                    Next::GivenUp => return,
                }
            }
            self.sent.try_set_value(vec![]);
            self.busy.try_set_value(false);
        });
    }

    pub(crate) fn wait_long(self, mine: u32, batch: Vec<S::C>) {
        spawn_local(async move {
            clock::sleep(15_000).await;
            if self.turn.try_get_value() == Some(mine) && self.busy.get_value() && self.sent.with_value(|s| *s == batch)
            {
                self.notes.update(|v| {
                    v.iter_mut()
                        .filter(|n| n.how == How::Saving && batch.contains(&n.want))
                        .for_each(|n| n.how = How::Slow);
                });
            }
        });
    }
}
