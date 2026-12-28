//! What the page says of its connection, and what it closes when there is none.

use crate::actions::connection::start_stop::Connection;
use crate::actions::frame::{Banner, Tone};
use crate::adapters::clock;
use crate::locales::w;
use crate::models::account_info::AccountInfo;
use crate::models::failure::Failure;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl Connection {
    /// The banner once connected: the owner's login `ended`, or the connection is back.
    pub(crate) fn say_connected(self, ended: bool, lost: bool) {
        let ctx = self.ctx;
        if ended {
            let mut b = Banner::new(Tone::Info, w().watch.your_owner_login_has_ended_2, "");
            let ok = Callback::new(move |()| ctx.frame.banner.set(None));
            if let Some(open) = self.open_panel.get_value() {
                b.actions.push((w().shared.log_in, open));
            }
            b.actions.push((w().shared.ok, ok));
            self.banner(Some(b));
        } else if lost {
            self.banner(Some(Banner::new(Tone::Ok, w().watch.connected_again, "")));
            spawn_local(async move {
                clock::sleep(3_000).await;
                ctx.frame.banner.try_update(|b| {
                    if b.as_ref().is_some_and(|b| b.tone == Tone::Ok) {
                        *b = None;
                    }
                });
            });
        } else if ctx
            .frame
            .banner
            .with_untracked(|b| b.as_ref().is_some_and(|b| b.tone != Tone::Info))
        {
            self.banner(None);
        }
    }

    pub(crate) fn keeps_nothing(self, account: AccountInfo) {
        let ctx = self.ctx;
        self.banner(None);
        ctx.lan.set(false);
        ctx.owner.set(true);
        ctx.account.set(account);
        ctx.starting.set(false);
        ctx.forget();
        self.need_login.set(false);
        self.free_gate.set(true);
    }

    pub(crate) fn ask_login(self, lost: bool) {
        let ctx = self.ctx;
        self.banner(None);
        if lost {
            let why = w().watch.your_login_has_ended_log;
            self.why.set(Some(why));
            ctx.frame.say(why, false);
        }
        // what showed is closed until the login (the address keeps the place)
        ctx.starting.set(false);
        ctx.forget();
        self.free_gate.set(false);
        self.need_login.set(true);
    }

    /// It didn't work: the banner says so. Whether the home computer serves this page.
    pub(crate) fn say_failed(self, lan: Option<bool>, failure: &Failure, lost: bool) -> bool {
        self.ctx.starting.set(false);
        self.need_login.set(false);
        self.free_gate.set(false);
        let lan = lan.or_else(|| self.lan_page.get_value()).unwrap_or(false);
        self.banner(Some(if lan {
            let more = if lost {
                w().watch.check_that_its_on_this
            } else {
                w().watch.check_that_its_on_and
            };
            Banner::new(Tone::Danger, w().watch.the_home_computer_isnt_answering, more)
        } else {
            leptos::logging::log!("connect: {failure:?}");
            Banner::new(
                Tone::Warn,
                w().watch.cant_reach_the_server_right,
                w().watch.check_your_internet_this_page,
            )
        }));
        lan
    }
}
