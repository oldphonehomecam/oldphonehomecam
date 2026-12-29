//! "Use for all 5 cameras": the same choice for the home's other cameras, and back again.

use crate::actions::saving::change::{Change, Store};
use crate::actions::saving::kept::still_missing;
use crate::actions::settings::camera_set::CameraSet;
use crate::actions::settings::camera_store::CameraStore;
use crate::adapters::clock;
use crate::pages::camera_settings::form::CameraForm;
use futures::future::{Either, join_all, select};
use leptos::prelude::*;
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
}
