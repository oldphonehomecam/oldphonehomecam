//! What the answer to a batch of choices says of each.

use crate::actions::saving::change::Store;
use crate::actions::saving::kept::{not_kept, still_missing};
use crate::actions::saving::progress::How;
use crate::actions::saving::saver::Saver;
use crate::actions::wording::setting_errors::why;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::models::res::Res;
use leptos::prelude::*;

/// What follows an answer: what was chosen meanwhile, nothing for now, or nothing at all, as a newer
/// request took over.
pub(crate) enum Next {
    Batch,
    Stop,
    GivenUp,
}

impl<S: Store> Saver<S> {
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
            Err(Failure::Unreachable) => {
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
}
