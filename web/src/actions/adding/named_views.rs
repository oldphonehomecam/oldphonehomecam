//! Adds what a Wi-Fi camera sees, by the names the owner gave.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::adding::ask_wifi::ask_wifi;
use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::reasons::reason;
use crate::adapters::page::focus_soon;
use crate::locales::{fill, w};
use crate::models::wifi_step::WifiStep;
use domain::{WifiLogin, WifiView};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::WifiAct;

/// One thing a Wi-Fi camera sees: whether to record it, its name, and itself.
pub(crate) type NamedView = (RwSignal<bool>, RwSignal<String>, StoredValue<WifiView>);

/// What a Wi-Fi camera (or a recorder of several) sees, being named.
#[derive(Clone, Copy)]
pub(crate) struct NamedViews {
    pub(crate) ctx: Ctx,
    pub(crate) rows: StoredValue<Vec<NamedView>>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) error: RwSignal<String>,
    pub(crate) login: StoredValue<WifiLogin>,
    pub(crate) go: Callback<WifiStep>,
}

impl NamedViews {
    pub(crate) fn new(ctx: Ctx, views: Vec<WifiView>, login: WifiLogin, go: Callback<WifiStep>) -> Self {
        let rows: Vec<_> = views
            .into_iter()
            .map(|v| (RwSignal::new(true), RwSignal::new(v.name.clone()), StoredValue::new(v)))
            .collect();
        Self {
            ctx,
            rows: StoredValue::new(rows),
            busy: RwSignal::new(false),
            error: RwSignal::new(String::new()),
            login: StoredValue::new(login),
            go,
        }
    }

    pub(crate) fn picked(self) -> usize {
        self.rows.with_value(|r| r.iter().filter(|(on, ..)| on.get()).count())
    }

    pub(crate) fn add(self) {
        let Self {
            ctx,
            rows,
            busy,
            error,
            go,
            ..
        } = self;
        if busy.get_untracked() {
            return;
        }
        let chosen: Vec<_> = rows.with_value(|r| {
            r.iter()
                .enumerate()
                .filter(|(_, (on, ..))| on.get_untracked())
                .map(|(i, (_, name, v))| (i, name.with_untracked(|n| n.trim().to_string()), v.get_value()))
                .collect()
        });
        if let Some((i, ..)) = chosen.iter().find(|c| c.1.is_empty()) {
            error.set(w().wifi.give_the_camera_a_name.into());
            return focus_soon(format!("#wifi-name-{i}"));
        }
        busy.set(true);
        error.set(String::new());
        let login = self.login.get_value();
        spawn_local(async move {
            let (mut first, mut names) = (None, vec![]);
            for (i, name, v) in chosen {
                match ask_wifi::<String>(
                    ctx,
                    WifiAct::Add {
                        view: v.view,
                        small: v.small,
                        size: v.size,
                        login: login.clone(),
                        name: name.clone(),
                        camera: None,
                    },
                )
                .await
                {
                    Ok(id) => {
                        first.get_or_insert(id);
                        names.push(name);
                        // done: not added again by another try
                        rows.with_value(|r| r[i].0.try_set(false));
                    }
                    Err(e) => {
                        error.try_set(fill(w().wifi.couldnt_add, &[("name", &name), ("value", &reason(&e))]));
                        busy.try_set(false);
                        return;
                    }
                }
            }
            ctx.refresh();
            if let Some(id) = first {
                go.run(WifiStep::Done { id, names });
            }
        });
    }
}
