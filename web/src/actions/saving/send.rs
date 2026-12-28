//! Sends what was chosen, one request at a time.

use crate::actions::saving::change::{Change, Store};
use crate::actions::saving::kept::{lost, not_kept, still_missing};
use crate::actions::saving::progress::How;
use crate::actions::saving::saver::Saver;
use crate::actions::wording::setting_errors::{cut_off, why};
use crate::adapters::clock;
use crate::locales::{fill, w};
use crate::models::res::Res;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// What follows an answer: what was chosen meanwhile, nothing for now, or nothing at all, as a newer
/// request took over.
pub(crate) enum Next {
    Batch,
    Stop,
    GivenUp,
}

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
                            lost(&store, &batch, cut_off(&e));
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

    /// The answer to a batch: how each choice of it went.
    pub(crate) async fn answered(self, store: &S, batch: &[S::C], mine: u32, r: Res<()>) -> Next {
        let ctx = store.ctx();
        match r {
            Ok(()) => {
                let left = still_missing(store, batch).await;
                if self.turn.try_get_value() != Some(mine) {
                    return Next::GivenUp;
                }
                let Some(left) = left else {
                    self.unknown(batch);
                    return Next::Stop;
                };
                self.settle(batch);
                for c in batch {
                    let how = if left.contains(c) {
                        How::Failed(not_kept(store))
                    } else {
                        How::Saved(untrack(|| store.later(c)))
                    };
                    self.mark(std::slice::from_ref(c), &how);
                }
                ctx.frame.say(
                    if left.is_empty() {
                        w().settings.saved.into()
                    } else {
                        not_kept(store)
                    },
                    !left.is_empty(),
                );
            }
            Err(e) if cut_off(&e) => {
                self.unknown(batch);
                return Next::Stop;
            }
            Err(e) => {
                self.settle(batch);
                self.mark(batch, &How::Failed(why(&e)));
                ctx.frame
                    .say(fill(w().settings.that_wasnt_saved, &[("value", &why(&e))]), true);
            }
        }
        Next::Batch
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
