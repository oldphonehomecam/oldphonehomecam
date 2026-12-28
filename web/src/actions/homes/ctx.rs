//! What the homes' pages share: the connection, the homes, and what is known of them.

use crate::actions::frame::Frame;
use crate::actions::homes::pictures::{ClientSig, Pics};
use crate::actions::wording::times::ago;
use crate::adapters::clock;
use crate::adapters::store::client::Client;
use crate::models::account_info::AccountInfo;
use crate::models::home_meta::HomeMeta;
use domain::{HomeInfo, Ms};
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// What the whole overview shares: the connection, the homes, and the page's state.
#[derive(Clone, Copy)]
pub(crate) struct Ctx {
    pub client: ClientSig,
    pub pics: Pics,
    pub frame: Frame,
    pub owner: RwSignal<bool>,
    /// watching on the home Wi-Fi (the home computer's own page), not through the server
    pub lan: RwSignal<bool>,
    /// cloud plan limits & grace metadata from `/api/me`
    pub account: RwSignal<AccountInfo>,
    /// topology metadata per home id from `GET /api/homes`
    pub home_meta: RwSignal<HashMap<String, HomeMeta>>,
    /// true once a still fetch failed due to monthly viewing limit
    pub quota_hit: RwSignal<bool>,
    /// the page's connection is up; when it isn't, what shows is the last we saw
    pub connected: RwSignal<bool>,
    /// the page is opening: its first connection is on its way, and what shows is from last time
    pub starting: RwSignal<bool>,
    /// the list was read on this connection (not kept from before)
    pub fresh: RwSignal<bool>,
    pub homes: RwSignal<Vec<HomeInfo>>,
    /// the list was read at least once
    pub loaded: RwSignal<bool>,
    /// list reads so far (cards fetch newer pictures on each)
    pub listed: RwSignal<u32>,
    /// when the list was last read
    pub listed_at: RwSignal<Ms>,
    /// connections made so far (a reconnect reloads each home's health)
    pub connects: RwSignal<u32>,
    /// bumped whenever tab returns to visible
    pub vis_tick: RwSignal<u32>,
    /// ticks every 30 s: relative times follow it
    pub now: RwSignal<Ms>,
    /// a home without an owner password (its own page says): any device on the Wi-Fi may join
    pub no_owner: RwSignal<bool>,
    /// cameras let in a moment ago: they come back on their next try
    pub joined: RwSignal<HashSet<String>>,
    /// the cameras this page has seen connected without a break, and since when
    pub there: StoredValue<HashMap<String, Ms>>,
}

impl Ctx {
    pub(crate) fn is_read_only(self) -> bool {
        !self.lan.get() && self.account.with(AccountInfo::is_read_only)
    }

    /// The connection, waiting for it while the page opens.
    pub(crate) async fn client_soon(self) -> Option<Rc<Client>> {
        loop {
            if let Some(c) = self.client.try_get_untracked().flatten() {
                return Some(c);
            }
            if self.starting.try_get_untracked() != Some(true) {
                return None;
            }
            clock::sleep(50).await;
        }
    }

    /// [`ago`], kept current.
    pub(crate) fn ago(self, ms: Ms, tz: &str) -> String {
        self.now.track();
        ago(ms, tz)
    }
}
