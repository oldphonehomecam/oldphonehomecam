//! Giving the same choice to the home's other cameras, and taking it back.

use crate::actions::saving::change::{Change, Store};
use crate::actions::saving::progress::ChoiceKind;
use crate::actions::settings::camera_set::CameraSet;
use crate::locales::w;
use crate::pages::camera_settings::for_all::{All, ForAll};
use leptos::prelude::*;
use leptos::task::spawn_local;

impl ForAll {
    /// Give `c` to the cameras that don't have it yet; what each had is kept, to take it back.
    pub(crate) fn give(self, c: &CameraSet) {
        let cameras = untrack(|| self.cameras(c));
        let others: Vec<_> = cameras
            .iter()
            .filter(|x| !x.2)
            .map(|x| (self.store(&x.0), c.clone()))
            .collect();
        // tried again: what they had at first stays
        self.before.update_value(|b| {
            for (s, c) in &others {
                if let Some(v) = untrack(|| s.read()).filter(|_| !b.iter().any(|x| x.0 == s.id)) {
                    b.push((s.id.clone(), c.now(&v)));
                }
            }
        });
        self.how.set(All::Doing);
        spawn_local(async move {
            let missing = Self::send(others).await;
            self.f.ctx.frame.say(
                if missing.is_empty() {
                    w().settings.saved_for_all
                } else {
                    w().settings.not_saved_for_all
                },
                !missing.is_empty(),
            );
            self.how.try_set(All::Done(cameras.len() - missing.len(), missing));
        });
    }

    /// Give each back what it had; `own`: this camera's own choice, back too.
    pub(crate) fn undo(self, own: Option<CameraSet>) {
        let back = self.before.try_update_value(std::mem::take).unwrap_or_default();
        let back = back.into_iter().map(|(id, c)| (self.store(&id), c)).collect();
        if let Some(c) = own {
            self.f.s.pick(c, ChoiceKind::Undo);
        }
        self.how.set(All::Doing);
        spawn_local(async move {
            let missing = Self::send(back).await;
            self.how.try_set(if missing.is_empty() {
                All::Undone
            } else {
                All::Done(0, missing)
            });
        });
    }
}
