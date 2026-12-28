//! The page's connection to its store: started, stopped, logged out.

use crate::actions::connection::owner_login::lan_login_key;
use crate::actions::frame::Banner;
use crate::actions::homes::ctx::Ctx;
use crate::adapters::{http, storage};
use crate::locales::w;
use crate::models::res::Res;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The page's connection to its store, kept up: connect, follow the cameras, reconnect, and say
/// in the banner what goes wrong.
#[derive(Clone, Copy)]
pub(crate) struct Connection {
    pub(crate) ctx: Ctx,
    pub(crate) need_login: RwSignal<bool>,
    pub(crate) free_gate: RwSignal<bool>,
    /// a newer connection loop ends an older one (and leaving the page ends both)
    pub(crate) generation: StoredValue<u32>,
    /// whether the home computer serves this page, once known
    pub(crate) lan_page: StoredValue<Option<bool>>,
    pub(crate) open_panel: StoredValue<Option<Callback<()>>>,
    /// the notice over the login page: why it shows (none on a first visit)
    pub(crate) why: RwSignal<Option<&'static str>>,
    /// a page of the homes shows (`/watch`, Settings): its banner may too
    pub(crate) shown: StoredValue<bool>,
}

impl Connection {
    pub(crate) fn start(self) {
        self.generation.update_value(|g| *g += 1);
        self.ctx.starting.set(!self.ctx.connected.get_untracked());
        spawn_local(self.run(self.generation.get_value()));
    }

    pub(crate) fn stop(self) {
        self.generation.update_value(|g| *g += 1);
        if let Some(c) = self.ctx.client.try_get_untracked().flatten() {
            c.close();
        }
        self.ctx.client.try_set(None);
        self.ctx.connected.try_set(false);
        self.ctx.starting.try_set(false);
        self.ctx.fresh.try_set(false);
    }

    /// The account's login here is over: nothing of it stays, and the login page says `why`.
    pub(crate) fn signed_out(self, why: Option<&'static str>) {
        self.stop();
        self.why.set(why);
        self.ctx.owner.set(false);
        self.free_gate.set(false);
        self.ctx.forget();
        self.need_login.set(true);
        self.ctx.frame.banner.set(None);
    }

    /// Log out: of the account, or of the owner's things on the home's own page.
    pub(crate) async fn log_out(self) -> Res<()> {
        let ctx = self.ctx;
        if ctx.lan.get_untracked() {
            if let Some(c) = ctx.client.get_untracked() {
                storage::local_set(&lan_login_key(&c), "");
            }
            ctx.owner.set(false);
            // a new connection, without the owner's
            self.restart();
        } else {
            http::ask("POST", "/api/logout", Some(serde_json::json!({}))).await?;
            self.signed_out(Some(w().watch.you_logged_out));
        }
        ctx.frame.say(w().watch.logged_out, false);
        Ok(())
    }

    /// A new connection in place of this one, quietly (what shows stays).
    pub(crate) fn restart(self) {
        let old = self.ctx.client.get_untracked();
        self.start();
        if let Some(c) = old {
            c.close();
        }
    }

    pub(crate) fn banner(self, b: Option<Banner>) {
        if self.shown.get_value() {
            self.ctx.frame.banner.try_set(b);
        }
    }
}
