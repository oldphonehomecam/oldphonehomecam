//! The things to check, and the sheet that lists them.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::checks::problems::problems;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::layer::Layer;
use crate::models::problem::Problem;
use leptos::prelude::*;

/// What needs a look now (nothing is kept once it's solved), and the sheet that lists it.
#[derive(Clone, Copy)]
pub(crate) struct Checks {
    pub(crate) home: HomeCtx,
    pub list: Memo<Vec<Problem>>,
    pub(crate) sheet: Layer,
}

impl Checks {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx) -> Self {
        let list = Memo::new(move |_| {
            if ctx.connected.get() {
                home.health
                    .with(|h| h.as_ref().map_or_default(|h| problems(ctx, home, h, &home.tz())))
            } else {
                vec![]
            }
        });
        Self {
            home,
            list,
            sheet: Layer::new(),
        }
    }

    pub(crate) fn show(self, ctx: Ctx) {
        self.sheet.open();
        self.home.load_health(ctx);
    }
}
