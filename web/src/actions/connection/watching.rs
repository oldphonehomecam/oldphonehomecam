//! The connection for the app's whole life: `/watch` and Settings share it.

use crate::actions::connection::start_stop::Connection;
use crate::actions::frame::Frame;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::pictures::Pics;
use crate::adapters::{cache, clock};
use crate::models::account_info::AccountInfo;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::{HashMap, HashSet};

/// The page's connection and what it brought, for the app's whole life: `/watch` and Settings
/// share it, and going from one to the other finds it as it was.
#[derive(Clone, Copy)]
pub struct Watching {
    pub(crate) ctx: Ctx,
    pub(crate) conn: Connection,
    /// pages that use it now (two for a moment, when one replaces the other), and changes of that
    pub(crate) pages: StoredValue<u32>,
    pub(crate) turns: StoredValue<u32>,
}

/// left this long, the connection closes
pub(crate) const AWAY_MS: i32 = 120_000;

impl Watching {
    pub fn new(frame: Frame) -> Self {
        cache::prune();
        let ctx = Ctx {
            client: RwSignal::new_local(None),
            pics: Pics::new(),
            frame,
            owner: RwSignal::new(false),
            lan: RwSignal::new(false),
            account: RwSignal::new(AccountInfo::default()),
            home_meta: RwSignal::new(HashMap::new()),
            quota_hit: RwSignal::new(false),
            connected: RwSignal::new(false),
            starting: RwSignal::new(false),
            fresh: RwSignal::new(false),
            homes: RwSignal::new(vec![]),
            loaded: RwSignal::new(false),
            listed: RwSignal::new(0),
            listed_at: RwSignal::new(0),
            connects: RwSignal::new(0),
            vis_tick: RwSignal::new(0),
            now: RwSignal::new(clock::now_ms()),
            no_owner: RwSignal::new(false),
            joined: RwSignal::new(HashSet::new()),
            there: StoredValue::new(HashMap::new()),
        };
        let conn = Connection {
            ctx,
            need_login: RwSignal::new(false),
            free_gate: RwSignal::new(false),
            generation: StoredValue::new(0),
            lan_page: StoredValue::new(None),
            open_panel: StoredValue::new(None),
            why: RwSignal::new(None),
            shown: StoredValue::new(false),
        };
        Self {
            ctx,
            conn,
            pages: StoredValue::new(0),
            turns: StoredValue::new(0),
        }
    }

    /// A page opens: with the connection the last one left, or a new one behind what was last seen.
    pub(crate) fn enter(self) {
        self.pages.update_value(|n| *n += 1);
        self.turns.update_value(|n| *n += 1);
        self.conn.shown.set_value(true);
        self.ctx.now.set(clock::now_ms());
        if self.ctx.connected.get_untracked() {
            if clock::now_ms() - self.ctx.listed_at.get_untracked() >= 10_000 {
                self.ctx.refresh();
            }
            return;
        }
        // logged in on another page meanwhile, maybe: the server says
        self.conn.need_login.set(false);
        self.conn.free_gate.set(false);
        if !self.ctx.loaded.get_untracked() {
            self.ctx.restore();
        }
        self.conn.start();
    }

    pub(crate) fn leave(self) {
        self.pages.update_value(|n| *n = n.saturating_sub(1));
        if self.pages.get_value() > 0 {
            return;
        }
        self.turns.update_value(|n| *n += 1);
        self.conn.shown.set_value(false);
        self.conn.why.set(None);
        self.ctx.frame.banner.set(None);
        let mine = self.turns.get_value();
        spawn_local(async move {
            clock::sleep(AWAY_MS).await;
            if self.turns.get_value() == mine {
                self.conn.stop();
            }
        });
    }
}
