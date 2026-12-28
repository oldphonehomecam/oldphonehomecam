//! How a choice ended: kept, not known, or left behind with its page.

use crate::actions::saving::change::{Change, Store};
use crate::actions::saving::kept::lost;
use crate::actions::saving::progress::How;
use crate::actions::saving::saver::Saver;
use crate::actions::wording::setting_errors::cut_off;
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl<S: Store> Saver<S> {
    pub(crate) fn mark(self, of: &[S::C], how: &How) {
        self.notes.try_update(|v| {
            v.iter_mut()
                .filter(|n| of.contains(&n.want))
                .for_each(|n| n.how = how.clone());
        });
    }

    /// These are settled, one way or the other: the list alone says how they are.
    pub(crate) fn settle(self, of: &[S::C]) {
        self.chosen.try_update(|v| v.retain(|c| !of.contains(c)));
    }

    pub(crate) fn unknown(self, batch: &[S::C]) {
        self.mark(batch, &How::Unknown);
        let n = self.store.with_value(|s| s.ctx().listed.get_untracked());
        self.lost_at.set_value(n);
    }

    pub(crate) fn look_again(self) {
        let store = self.store.get_value();
        spawn_local(async move {
            if !store.again().await {
                return;
            }
            let Some(open) = self.notes.try_get_untracked() else {
                return;
            };
            let open: Vec<S::C> = open
                .into_iter()
                .filter(|n| n.how == How::Unknown)
                .map(|n| n.want)
                .collect();
            let Some(v) = untrack(|| store.read()) else { return };
            self.settle(&open);
            for c in open {
                let how = if c.now(&v) == c {
                    How::Saved(untrack(|| store.later(&c)))
                } else {
                    How::Failed(w().settings.this_wasnt_saved_the_connection.into())
                };
                self.mark(&[c], &how);
            }
        });
    }

    pub(crate) fn leave(self) {
        let (waits, sent) = (self.chosen.get_untracked(), self.sent.get_value());
        if waits.is_empty() || waits == sent {
            return;
        }
        let store = self.store.get_value();
        let Some(mut v) = untrack(|| store.read()) else { return };
        for c in &waits {
            c.put(&mut v);
        }
        spawn_local(async move {
            if let Err(e) = store.send(v).await {
                lost(&store, &waits, cut_off(&e));
            }
        });
    }
}

impl<S: Store> Saver<S> {
    pub(crate) fn try_again(self, field: u8) {
        let Some(note) = self
            .notes
            .with_untracked(|v| v.iter().find(|n| n.want.field().0 == field).cloned())
        else {
            return;
        };
        if note.how == How::Slow {
            // the one that got no answer is given up
            self.busy.set_value(false);
            self.go();
        } else {
            self.pick(note.want, note.kind);
        }
    }
}
