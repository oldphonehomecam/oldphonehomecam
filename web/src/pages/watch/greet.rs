//! What a login does to the first page, and the owner's control over it.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::connection::start_stop::Connection;
use crate::actions::frame::{OwnerCtl, Tone};
use crate::actions::layer::Layer;
use crate::actions::recap::recaps::day_address;
use crate::actions::state::ctx::Ctx;
use crate::adapters::address::address;
use crate::adapters::page::{focus, focus_soon};
use crate::adapters::{clock, page};
use crate::locales::w;
use crate::pages::watch::screen::Screen;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// What the owner's login at home does: the panel closes, and focus goes back to the page.
pub(crate) fn greet_owner(ctx: Ctx, panel: Layer, screen: Screen) -> Callback<()> {
    let frame = ctx.frame;
    Callback::new(move |()| {
        ctx.owner.set(true);
        panel.close();
        frame.banner.update(|b| {
            if b.as_ref().is_some_and(|b| b.tone == Tone::Info) {
                *b = None;
            }
        });
        frame.say(w().watch.logged_in_as_the_owner, false);
        focus_soon(if screen.open.with_untracked(Option::is_some) {
            "#camera-title"
        } else {
            "#page-title"
        });
    })
}

/// What a login from outside does: connect, and once the page is there, say so and put focus on
/// its title.
pub(crate) fn greet_after_login(ctx: Ctx, conn: &Connection) -> Callback<()> {
    let conn = *conn;
    let greet = StoredValue::new(false);
    Effect::new(move |_| {
        if (ctx.loaded.get() || conn.free_gate.get()) && greet.get_value() {
            greet.set_value(false);
            ctx.frame.say(w().shared.logged_in, false);
            spawn_local(async move {
                // the camera the address names opens a moment after the homes
                for _ in 0..30 {
                    if focus(if address().is_some() {
                        "#camera-title"
                    } else if day_address().is_some() {
                        "#day-title"
                    } else {
                        "#page-title"
                    }) {
                        return;
                    }
                    clock::sleep(100).await;
                }
            });
        }
    });
    Callback::new(move |()| {
        conn.why.set(None);
        conn.free_gate.set(false);
        greet.set_value(true);
        conn.start();
    })
}

/// The top bar's owner control: "Owner log in" opens the log-in panel (its state is returned); the
/// owner's is "Settings".
pub(crate) fn owner_control(ctx: Ctx, conn: &Connection) -> Layer {
    let conn = *conn;
    let (frame, need_login, free_gate) = (ctx.frame, conn.need_login, conn.free_gate);
    let panel = Layer::new().on_close(|| focus_soon("#owner-btn"));
    Effect::new(move |_| {
        let ready = ctx.loaded.get() || free_gate.get();
        let ctl = if need_login.get() || !ready {
            OwnerCtl::None
        } else if ctx.owner.get() {
            OwnerCtl::Owner
        } else if ctx.lan.get() {
            OwnerCtl::LogIn { open: panel.is_open() }
        } else {
            OwnerCtl::None
        };
        frame.owner.set(ctl);
        frame.lan.set(ctx.lan.get());
        if ready || need_login.get() {
            frame
                .cloud_signed_in
                .set(!ctx.lan.get() && ctx.owner.get() && !need_login.get());
        }
    });
    frame.owner_click.set(Some(Callback::new(move |()| {
        page::window().scroll_to_with_x_and_y(0.0, 0.0);
        panel.open();
    })));
    // "Your owner login has ended": its Log in opens the panel
    conn.open_panel.set_value(Some(Callback::new(move |()| {
        frame.banner.set(None);
        panel.open();
    })));
    on_cleanup(move || {
        frame.owner.set(OwnerCtl::None);
        frame.owner_click.set(None);
    });
    panel
}
