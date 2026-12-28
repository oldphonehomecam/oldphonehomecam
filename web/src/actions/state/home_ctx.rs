//! One home as its parts see it: its listing and its health, kept current.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::state::ctx::Ctx;
use crate::adapters::interval::Interval;
use crate::adapters::other_computers::keep_others;
use crate::adapters::page::visible;
use domain::{Health, HomeInfo};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Query;

/// One home as its parts see it: its listing (kept current) and its health.
#[derive(Clone, Copy)]
pub(crate) struct HomeCtx {
    pub info: Memo<HomeInfo>,
    pub health: RwSignal<Option<Health>>,
    /// a health reload is on its way
    pub checking: RwSignal<bool>,
    /// the last health reload failed
    pub check_failed: RwSignal<bool>,
}

impl HomeCtx {
    /// The home `id` of the list, its health read on each connect, on coming back to the page,
    /// then every minute while the page is in view.
    pub(crate) fn follow(ctx: Ctx, id: String) -> Self {
        let first = ctx
            .homes
            .with_untracked(|v| v.iter().find(|s| s.id == id).cloned())
            .unwrap_or_else(|| HomeInfo {
                id: id.clone(),
                name: String::new(),
                tz: String::new(),
                cameras: vec![],
                codecs: vec![],
                retention: domain::Retention::default(),
                cloud: false,
                hour12: false,
            });
        let info = Memo::new(move |prev: Option<&HomeInfo>| {
            ctx.homes
                .with(|v| v.iter().find(|s| s.id == id).cloned())
                .or_else(|| prev.cloned())
                .unwrap_or_else(|| first.clone())
        });
        let home = Self {
            info,
            health: RwSignal::new(None),
            checking: RwSignal::new(false),
            check_failed: RwSignal::new(false),
        };
        // a camera that came or went shows on its card: the bell says the same
        let online = Memo::new(move |_| {
            info.with(|s| {
                s.cameras
                    .iter()
                    .filter(|c| c.online)
                    .map(|c| c.id.clone())
                    .collect::<Vec<_>>()
            })
        });
        Effect::new(move |_| {
            ctx.connects.track();
            // read, not only tracked: a memo nobody read doesn't wake its followers
            online.with(|_| ());
            home.load_health(ctx);
        });
        Effect::new(move |_| {
            let ticks = ctx.vis_tick.get();
            if ticks > 0 && visible() {
                home.load_health(ctx);
            }
        });
        let timer = Interval::new(60_000, move || {
            if visible() {
                home.load_health(ctx);
            }
        });
        let timer = StoredValue::new_local(Some(timer));
        on_cleanup(move || timer.set_value(None));
        home
    }

    pub(crate) fn load_health(self, ctx: Ctx) {
        let Some(c) = ctx.client.get_untracked() else { return };
        if !ctx.connected.get_untracked() {
            return;
        }
        let home_id = self.info.with_untracked(|s| s.id.clone());
        self.checking.set(true);
        spawn_local(async move {
            match c.query::<Health>(Query::Health { home_id }).await {
                Ok(h) => {
                    if ctx.lan.get_untracked() {
                        keep_others(h.computers.iter().flat_map(|c| &c.urls));
                    }
                    self.health.try_set(Some(h));
                    self.check_failed.try_set(false);
                }
                Err(_) => {
                    self.check_failed.try_set(true);
                }
            }
            self.checking.try_set(false);
        });
    }
}
