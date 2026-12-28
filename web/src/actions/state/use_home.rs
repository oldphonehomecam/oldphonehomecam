//! Which home a page is about.

use crate::actions::frame::Frame;
use crate::adapters::address::param;
use crate::adapters::discover::discover;
use crate::adapters::me::me;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::{Found, Me};

/// Which home a page is about.
#[derive(Clone, Copy)]
pub(crate) struct Homes {
    /// `?home_id=` (a link or QR), else the only one found, or the only one on this Wi-Fi
    pub(crate) chosen: ReadSignal<Option<Found>>,
    /// the homes found (local LAN home computer, or the signed-in account's homes on the cloud server)
    pub(crate) found: ReadSignal<Vec<Found>>,
    /// the search is over
    pub(crate) searched: ReadSignal<bool>,
    /// true when served by a home's LAN home computer (guest mode, no account needed)
    pub(crate) lan: ReadSignal<bool>,
    /// true when signed into the cloud server account
    pub(crate) signed_in: ReadSignal<bool>,
    /// re-check `/api/me` and `/api/discover` (e.g. right after logging in on `/camera`)
    pub(crate) reload: Callback<()>,
}

pub(crate) fn use_home() -> Homes {
    let (chosen, set_chosen) = signal(param("home_id").map(|id| Found {
        name: id.clone(),
        id,
        secure: None,
        secure_ip: None,
        here: false,
    }));
    let (found, set_found) = signal(Vec::<Found>::new());
    let (searched, set_searched) = signal(false);
    let (lan, set_lan) = signal(false);
    let (signed_in, set_signed_in) = signal(false);
    let load = Callback::new(move |()| {
        set_searched.set(false);
        spawn_local(async move {
            let me = me().await;
            let is_lan = me.as_ref().is_ok_and(Me::at_home);
            let is_signed_in = me.as_ref().is_ok_and(Me::logged_in);
            set_lan.set(is_lan);
            set_signed_in.set(is_signed_in);
            if let Some(frame) = use_context::<Frame>() {
                frame.lan.set(is_lan);
                frame.cloud_signed_in.set(is_signed_in);
            }
            let list = if me.as_ref().is_ok_and(Me::must_change_password) {
                vec![]
            } else {
                discover().await.unwrap_or_default()
            };
            if let Some(s) = chosen.get_untracked() {
                if let Some(f) = list.iter().find(|f| f.id == s.id) {
                    set_chosen.set(Some(f.clone()));
                }
            } else {
                let mut here = list.iter().filter(|f| f.here || list.len() == 1);
                set_chosen.set(here.next().filter(|_| here.next().is_none()).cloned());
            }
            set_found.set(list);
            set_searched.set(true);
        });
    });
    load.run(());
    Homes {
        chosen,
        found,
        searched,
        lan,
        signed_in,
        reload: load,
    }
}
