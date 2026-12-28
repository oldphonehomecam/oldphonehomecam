//! "Use for all 5 cameras": the same choice for the home's other cameras, and back again.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::saving::change::{Change, Store};
use crate::actions::saving::kept::still_missing;
use crate::actions::saving::progress::ChoiceKind;
use crate::actions::settings::camera_set::CameraSet;
use crate::actions::settings::camera_store::CameraStore;
use crate::adapters::clock;
use crate::locales::w;
use crate::pages::camera_settings::layout::CameraForm;
use futures::future::{Either, join_all, select};
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::pin::pin;

/// "Use for all 5 cameras": the same choice for the home's other cameras, and back again.
#[derive(Clone, PartialEq)]
pub(crate) enum All {
    Idle,
    Doing,
    /// how many have it, and who didn't answer
    Done(usize, Vec<String>),
    Undone,
}

#[derive(Clone, Copy)]
pub(crate) struct ForAll {
    pub(crate) f: CameraForm,
    pub(crate) how: RwSignal<All>,
    /// what each had: its id, and the choice
    pub(crate) before: StoredValue<Vec<(String, CameraSet)>>,
}

impl ForAll {
    pub(crate) fn new(f: CameraForm) -> Self {
        Self {
            f,
            how: RwSignal::new(All::Idle),
            before: StoredValue::new(vec![]),
        }
    }

    /// The home's cameras in use that can have `c`, this one too: (id, name, has it already).
    pub(crate) fn cameras(self, c: &CameraSet) -> Vec<(String, String, bool)> {
        let CameraForm { ctx, home, .. } = self.f;
        home.info.with(|s| {
            s.cameras
                .iter()
                .filter(|x| !x.pending && !x.settings.retired && !home.camera_fixed_from_here(ctx, &x.id))
                .filter(|x| *c != CameraSet::Look(true) || x.recognises || x.settings.recognise)
                .map(|x| (x.id.clone(), x.name.clone(), c.now(&(x.name.clone(), x.settings)) == *c))
                .collect()
        })
    }

    pub(crate) fn store(self, id: &str) -> CameraStore {
        let CameraForm { ctx, home, .. } = self.f;
        CameraStore {
            ctx,
            home,
            home_id: home.info.with_untracked(|s| s.id.clone()),
            id: id.to_string(),
        }
    }

    /// Each its own change; who didn't get it. All at once: they are different cameras.
    pub(crate) async fn send(stores: Vec<(CameraStore, CameraSet)>) -> Vec<String> {
        let one = async |(s, c): (CameraStore, CameraSet)| {
            let mut v = untrack(|| s.read())?;
            let name = v.0.clone();
            c.put(&mut v);
            let done = match select(pin!(s.send(v)), pin!(clock::sleep(15_000))).await {
                Either::Left((r, _)) => r.is_ok(),
                Either::Right(_) => false,
            };
            (!done || still_missing(&s, &[c]).await.is_none_or(|m| !m.is_empty())).then_some(name)
        };
        join_all(stores.into_iter().map(one))
            .await
            .into_iter()
            .flatten()
            .collect()
    }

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
