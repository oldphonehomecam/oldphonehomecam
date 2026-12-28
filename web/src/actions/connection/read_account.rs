//! Reads the account again.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::connection::start_stop::Connection;
use crate::adapters::cache;
use crate::adapters::me::me;
use crate::locales::w;
use crate::models::account_info::AccountInfo;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The account as it is now, not as it was when the connection opened.
pub(crate) fn read_account(conn: Connection) {
    let ctx = conn.ctx;
    if !ctx.connected.get_untracked() {
        return;
    }
    spawn_local(async move {
        let Ok(me) = me().await else { return };
        if me["lan"].as_bool() != Some(true) && me["owner"].as_bool() != Some(true) {
            return conn.signed_out(Some(w().settings_page.your_login_has_ended_log));
        }
        cache::put("me", &me);
        ctx.account.set(AccountInfo::from_me(&me));
    });
}
