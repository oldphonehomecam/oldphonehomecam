//! Reads the homes and their cameras, and what this browser kept of them.

use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::times::use_clock;
use crate::adapters::{cache, clock, http};
use crate::models::account_info::AccountInfo;
use crate::models::home_meta::home_metas;
use domain::HomeInfo;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::{HashMap, HashSet};

impl Ctx {
    /// Read the homes and cameras again, and Cloud's word on each home, at the same time; false
    /// if that failed.
    pub(crate) async fn reload(self) -> bool {
        let Some(c) = self.client.get_untracked() else {
            return false;
        };
        let lan = self.lan.get_untracked();
        let metas = async {
            if lan {
                None
            } else {
                http::ask("GET", "/api/homes", None).await.ok()
            }
        };
        let (list, metas) = futures::future::join(c.homes(), metas).await;
        // the one the account had first comes first
        let Ok(list) = list else { return false };
        cache::put("homes", &list);
        if let Some(rows) = metas.and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
            cache::put("home_rows", &rows);
            self.home_meta.try_set(home_metas(rows));
        }
        use_clock(list.first().is_some_and(|s| s.hour12));
        let now = clock::now_ms();
        self.there.try_update_value(|t| {
            let on: HashSet<&String> = list
                .iter()
                .flat_map(|s| &s.cameras)
                .filter(|c| c.online)
                .map(|c| &c.id)
                .collect();
            t.retain(|id, _| on.contains(id));
            for id in on {
                t.entry(id.clone()).or_insert(now);
            }
        });
        self.homes.try_set(list);
        self.listed_at.try_set(clock::now_ms());
        self.listed.try_update(|n| *n += 1);
        self.loaded.try_set(true);
        self.fresh.try_set(true);
        true
    }

    /// What this browser saw last time, until the server answers.
    pub(crate) fn restore(self) {
        let (Some((_, me)), Some((at, homes))) = (
            cache::get::<serde_json::Value>("me"),
            cache::get::<Vec<HomeInfo>>("homes"),
        ) else {
            return;
        };
        if homes.is_empty() {
            return;
        }
        let lan = me["lan"].as_bool().unwrap_or(false);
        self.lan.set(lan);
        self.owner.set(!lan);
        self.account.set(AccountInfo::from_me(&me));
        if let Some((_, rows)) = cache::get("home_rows") {
            self.home_meta.set(home_metas(rows));
        }
        use_clock(homes.first().is_some_and(|s| s.hour12));
        self.homes.set(homes);
        self.listed_at.set(at);
        self.loaded.set(true);
    }

    /// Logged out: nothing of the homes stays, here or kept for next time.
    pub(crate) fn forget(self) {
        cache::clear();
        self.loaded.try_set(false);
        self.fresh.try_set(false);
        self.homes.try_set(vec![]);
        self.home_meta.try_set(HashMap::new());
        self.pics.revoke_all();
    }

    pub(crate) fn refresh(self) {
        spawn_local(async move {
            self.reload().await;
        });
    }
}
