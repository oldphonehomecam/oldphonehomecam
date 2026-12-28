//! A home with several computers: the owner's word on one, and how each is.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::wording::camera_states::ago_or_never;
use crate::actions::wording::lengths::gb;
use crate::actions::wording::reasons::reason;
use crate::adapters::clock;
use crate::locales::{fill, w};
use domain::ComputerHealth;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::{Action, ComputerAct};

/// The owner's word on one: busy meanwhile, and what went wrong.
#[derive(Clone, Copy)]
pub(crate) struct ComputerSay {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) err: RwSignal<String>,
}

impl ComputerSay {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx) -> Self {
        Self {
            ctx,
            home,
            busy: RwSignal::new(false),
            err: RwSignal::new(String::new()),
        }
    }

    pub(crate) fn act(self, id: String, what: ComputerAct, done: String) {
        let Some(c) = self.ctx.client.get_untracked() else {
            return self.err.set(w().computers.not_connected_try_again_in.into());
        };
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.err.set(String::new());
        let home_id = self.home.info.with_untracked(|s| s.id.clone());
        spawn_local(async move {
            match c
                .act(Action::Computer {
                    home_id,
                    computer: id,
                    what,
                })
                .await
            {
                Ok(()) => {
                    self.ctx.frame.say(done, false);
                    // its report says the new state a moment later
                    clock::sleep(700).await;
                    self.home.load_health(self.ctx);
                }
                Err(e) => {
                    self.err
                        .try_set(fill(w().computers.that_didnt_work, &[("value", &reason(&e))]));
                }
            }
            self.busy.try_set(false);
        });
    }
}

pub(crate) fn computers_of(home: HomeCtx) -> Memo<Vec<ComputerHealth>> {
    Memo::new(move |_| home.health.with(|h| h.as_ref().map_or_default(|h| h.computers.clone())))
}

/// How one is, in a line.
pub(crate) fn computer_line(ctx: Ctx, c: &ComputerHealth, tz: &str) -> String {
    let what = match (c.main, c.in_charge) {
        (true, true) => w().computers.main_computer,
        (true, false) => w().computers.main_computer_not_in_charge,
        (false, true) => w().computers.in_charge_while_the_main,
        (false, false) => w().computers.spare,
    };
    if !c.online {
        return fill(
            w().computers.offline,
            &[("what", &what), ("value", &ago_or_never(ctx, c.seen, tz))],
        );
    }
    let copy = match (c.in_charge, c.behind) {
        (true, _) => String::new(),
        (false, 0) => w().computers.copy_up_to_date.into(),
        (false, n) => fill(w().computers.copying_to_go, &[("n", &n)]),
    };
    let space = if c.disk.total > 0 {
        fill(w().computers.free, &[("size", &gb(c.disk.free))])
    } else {
        String::new()
    };
    fill(
        w().computers.status,
        &[("role", &what), ("copy", &copy), ("space", &space)],
    )
}
