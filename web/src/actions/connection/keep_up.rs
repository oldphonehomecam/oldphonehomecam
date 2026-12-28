//! Keeps the connection up: connect, follow the cameras, reconnect.

use crate::actions::connection::connect::{ConnectErr, Connected, connect, try_others};
use crate::actions::connection::owner_login::is_owner;
use crate::actions::connection::start_stop::Connection;
use crate::actions::frame::{Banner, Tone};
use crate::adapters::clock;
use crate::adapters::page::visible;
use crate::adapters::store::client::Client;
use crate::locales::w;
use leptos::prelude::*;
use std::rc::Rc;

impl Connection {
    pub(crate) fn is_current(self, mine: u32) -> bool {
        self.generation.try_get_value() == Some(mine)
    }

    pub(crate) async fn run(self, mine: u32) {
        let ctx = self.ctx;
        let (mut backoff, mut had_lan, mut lost) = (2_000, false, false);
        while self.is_current(mine) {
            match connect(ctx.loaded.get_untracked()).await {
                Ok(found) => {
                    if !self.is_current(mine) {
                        found.client.close();
                        return;
                    }
                    backoff = 2_000;
                    had_lan |= found.lan;
                    let c = self.begin(found, lost).await;
                    self.follow(&c, mine).await;
                    if self.is_current(mine) {
                        lost = true;
                        ctx.connected.set(false);
                        ctx.fresh.set(false);
                        self.banner(Some(Banner::new(
                            Tone::Warn,
                            w().watch.connection_lost_reconnecting,
                            "",
                        )));
                    }
                }
                Err(ConnectErr::FreePlan(account)) => return self.keeps_nothing(account),
                Err(ConnectErr::NeedLogin) if !had_lan => return self.ask_login(lost),
                Err(ConnectErr::NeedLogin) => {
                    // previously on LAN, wait and retry
                    clock::sleep(backoff).await;
                    backoff = (backoff * 2).min(10_000);
                }
                Err(ConnectErr::Other { lan, failure }) => {
                    let lan = self.say_failed(lan, &failure, lost);
                    clock::sleep(backoff).await;
                    if lan && lost {
                        try_others().await;
                    }
                    backoff = (backoff * 2).min(if lan { 10_000 } else { 30_000 });
                }
            }
        }
    }

    /// Connected: the page's state follows, and the lists are read again. `lost`: it was connected
    /// before.
    pub(crate) async fn begin(self, found: Connected, lost: bool) -> Rc<Client> {
        let ctx = self.ctx;
        let Connected {
            client: c,
            lan,
            account,
            no_owner,
        } = found;
        self.lan_page.set_value(Some(lan));
        let (owner, ended) = is_owner(&c).await;
        ctx.lan.set(lan);
        ctx.owner.set(owner);
        ctx.account.set(account);
        ctx.no_owner.set(no_owner);
        self.need_login.set(false);
        self.free_gate.set(false);
        ctx.client.set(Some(c.clone()));
        ctx.connected.set(true);
        ctx.starting.set(false);
        self.say_connected(ended, lost);
        // homes already shown reload their health; new ones load it as they come
        ctx.connects.update(|n| *n += 1);
        ctx.reload().await;
        c
    }

    /// Cameras come and go: the list follows, pausing while the tab is hidden, until the connection
    /// ends.
    pub(crate) async fn follow(self, c: &Client, mine: u32) {
        let mut visible_secs = 0u32;
        while self.is_current(mine) && !c.closed.get() {
            clock::sleep(1_000).await;
            if visible() {
                visible_secs += 1;
                if visible_secs >= 20 {
                    visible_secs = 0;
                    self.ctx.refresh();
                }
            }
        }
    }
}
