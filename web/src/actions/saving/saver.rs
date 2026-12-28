//! Choices that save themselves: shown at once, and sent.

use crate::actions::saving::change::{Change, Of, Store};
use crate::actions::saving::progress::{ChoiceKind, ChoiceNote, How};
use leptos::prelude::*;

/// The choices about one thing (a camera, a home, the account): shown at once, sent one request at a
/// time and built on the newest settings read, "Saved" only once the list read afterwards has them.
pub(crate) struct Saver<S: Store> {
    pub(crate) store: StoredValue<S>,
    pub(crate) stored: Memo<Of<S>>,
    /// chosen, not known to be kept yet: one for each field
    pub(crate) chosen: RwSignal<Vec<S::C>>,
    pub(crate) notes: RwSignal<Vec<ChoiceNote<S::C>>>,
    /// what is on its way
    pub(crate) sent: StoredValue<Vec<S::C>>,
    pub(crate) busy: StoredValue<bool>,
    /// the newest request: an older one's answer doesn't count any more
    pub(crate) turn: StoredValue<u32>,
    /// the lists read when the connection was lost
    pub(crate) lost_at: StoredValue<u32>,
}

#[allow(
    clippy::expl_impl_clone_on_copy,
    reason = "a store itself isn't Copy; what the saver keeps of it is"
)]
impl<S: Store> Clone for Saver<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Store> Copy for Saver<S> {}

impl<S: Store> Saver<S> {
    pub(crate) fn new(store: S) -> Self {
        let ctx = store.ctx();
        let from = store.clone();
        let s = Self {
            store: StoredValue::new(store),
            stored: Memo::new(move |was: Option<&Of<S>>| from.read().or_else(|| was.cloned()).unwrap_or_default()),
            chosen: RwSignal::new(vec![]),
            notes: RwSignal::new(vec![]),
            sent: StoredValue::new(vec![]),
            busy: StoredValue::new(false),
            turn: StoredValue::new(0),
            lost_at: StoredValue::new(0),
        };
        // connected again: the list says what became of it
        Effect::new(move |_| {
            let n = ctx.listed.get();
            if n != s.lost_at.get_value() && s.notes.with_untracked(|v| v.iter().any(|n| n.how == How::Unknown)) {
                s.look_again();
            }
        });
        // left the page: what waits is sent
        on_cleanup(move || s.leave());
        s
    }

    /// As it is, with what was just chosen.
    pub(crate) fn now(self) -> Of<S> {
        let mut v = self.stored.get();
        self.chosen.with(|c| c.iter().for_each(|c| c.put(&mut v)));
        v
    }

    pub(crate) fn get<T: Send + Sync + PartialEq + 'static>(
        self,
        f: impl Fn(&Of<S>) -> T + Send + Sync + 'static,
    ) -> Signal<T> {
        Memo::new(move |_| f(&self.now())).into()
    }

    pub(crate) fn choose(self, c: S::C) {
        self.pick(c, ChoiceKind::Choice);
    }

    /// After a question ([`Question`]).
    pub(crate) fn choose_asked(self, c: S::C) {
        self.pick(c, ChoiceKind::Asked);
    }

    pub(crate) fn pick(self, c: S::C, kind: ChoiceKind) {
        let was = c.now(&untrack(|| self.now()));
        if was == c {
            return;
        }
        let field = c.field().0;
        self.notes.update(|v| {
            // tapped quickly: Undo goes back to before the first
            let open = v
                .iter()
                .find(|n| n.want.field().0 == field && matches!(n.how, How::Saving | How::Slow | How::Unknown));
            let undo = open.and_then(|n| n.undo.clone()).unwrap_or(was);
            // the last thing done is the one to undo
            v.retain(|n| n.want.field().0 != field && !matches!(n.how, How::Saved(_)));
            v.push(ChoiceNote {
                undo: (kind == ChoiceKind::Choice && undo != c).then_some(undo),
                want: c.clone(),
                how: How::Saving,
                kind,
            });
        });
        self.chosen.update(|v| {
            v.retain(|x| x.field().0 != field);
            v.push(c);
        });
        self.go();
    }
}
